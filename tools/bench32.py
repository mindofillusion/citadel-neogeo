"""Compare four linked MC68000 wall programs. Use a staged C32 environment.
Arguments are the four tmp/ir68_fps directories (31, strict, unrestricted,
gated), a campaign containing verify.bin and run.csv, the page log and the
output CSV. This forces full wall emission. No claim about cached frames.
"""
import ast, csv, ctypes as C, math, struct, sys
from pathlib import Path
from verify68 import core,run
from object51 import Object

previous,strict,direct,gated,run_dir,pages,outpath=map(Path,sys.argv[1:])
d=gated
memory=bytearray(0x110000)

def put(offset,data):
    if offset + len(data)>len(memory):
        raise ValueError('bench memory')
    memory[offset:offset+len(data)]=data

name='.text.ir68_fps_wall64'
for i,root in enumerate([previous,strict,direct,gated]):
    obj=Object((root/'ir68demo.o').read_bytes())
    data=obj.contents(obj.names.index(name))
    if len(data)>4096:raise ValueError('kernel length')
    put(0x1000*(1+i),data)
    for filename in ['wall_map.bin','centers.bin','atlas.bin']:
        if (d/filename).read_bytes()!=(root/filename).read_bytes():
            raise ValueError(('atlas differs',filename))
    if i==2:presumed=data
    if i==3 and data!=presumed:raise ValueError('different gate kernels')

def table(name):
    for line in (d/'tables.rs').read_text().splitlines():
        if line.startswith('static '+name+':'):
            return ast.literal_eval(line.split('=',1)[1].strip().rstrip(';'))
    raise ValueError(name)

def unfold(a,i):
    # Independent reference, direct ray through column centre.
    t=a*math.tau/256
    k=(i*5-157.5)/208
    dx=math.cos(t)+math.sin(t)*k
    dy=math.sin(t)-math.cos(t)*k
    return [min(208,int(abs(v)*256+0.5)*208//256) for v in (dy,dx)]

def view(a):
    angle=a&63
    reverse=angle>32
    mask=(1 if reverse else 126)^((a>>6)&1)
    return 0x40000+128*min(angle,64-angle),mask

limits=table('WALL_LIMITS')
assert len(limits)==33 and all(len(row)==128 for row in limits)
put(0x40000,bytes(x for row in limits for x in row))
full=[]
for a in range(256):
    ptr,mask=view(a)
    for i in range(64):
        for axis,v in enumerate(unfold(a,i)):
            if memory[ptr+(mask^(126-2*i+axis))]!=v:raise ValueError((a,i,axis))
            full.append(v)
address=(d/'wall_map.bin').read_bytes()
centers=(d/'centers.bin').read_bytes()
zoom=bytes(table('WALL_ZOOM'))
assert len(zoom)==4097
put(0xc000,zoom)
put(0x20000,centers)
put(0x50000,address)
lookup=struct.unpack('>262144H',address)
center=struct.unpack('>55296H',centers)
assert min(lookup)>=256 and max(lookup)<len(center)
lib=core()
lib.ir68_trace.argtypes=[C.POINTER(C.c_uint32),C.c_uint]
lib.ir68_trace.restype=C.c_uint
lo,sp=0x100100,0x10fe80
regs=[0x15701900+i for i in range(15)]+[sp]
trace=(C.c_uint32*(67*64))()
themes={}
with (run_dir/'run.csv').open() as f:
    next(f)
    for row in f:
        v=row.split(';',16)
        if v[4]=='2':themes[int(v[5])+1]=int(v[15])
assert len(themes)==21
def compare(n,k,x,y,o,hits):
    first=21
    theme=themes[n]
    b=(0x93>>theme)&1
    flags=(2 if (o+32)&64 else 4)|40|(b<<4)
    put(0xb000,hits)
    expected=[[] for _ in range(4)]
    heights=bytearray()
    has2=has4=delta2=delta4=0
    for i,(z,u,e,f) in enumerate(struct.iter_unpack('>4H',hits)):
        h=zoom[z]
        heights+=struct.pack('>H',(0xc020 if z<=208 else (384+h//2)*128+16) if h else 0)
        if not h:continue
        material=((f&62)>>1)-1
        factor=4 if z<=104 else 2 if z<=208 else 1
        pal=(48 if (z>=1050 or e&1) else 16)+material
        front=bool(flags & (2<<(e&1)))
        flip=int(factor==4) if factor>1 else (f&1)|int(front and z<260)
        attr=pal*256+16*b+flip
        slot=i+first
        old=not front
        new=z>full[o*128+2*i+(e&1)]
        if factor==2:
            has2+=1
            delta2+=old!=new
        if factor==4:
            has4+=1
            delta4+=old!=new
        before=[32768+slot,0x10000+1023+h,slot*64]
        alternate=before.copy()
        base=theme*32768+1024*material+16*u
        if factor==1:
            for number in lookup[base:base+16]:before.extend([65536+number,65536+attr])
            for seq in expected:seq.extend(before)
        else:
            for j in range(32):
                ofs=(j//factor+16//factor)%(32//factor)+8-16//factor
                key=lookup[base+ofs]
                part=j%factor
                bits=16//factor
                solid=(center[key]>>(16-bits*(1+part)))&((1<<bits)-1)
                before.extend([65536+solid,65536+attr])
                if 256<=key<1280:
                    start,bank=(61440,112) if factor==2 else (22528,80)
                    alternate.extend([65536+start+factor*(b*1024+key-256)+part,65536+pal*256+bank+(f&1)])
                else:alternate.extend([65536+solid,65536+attr])
            for choice,seq in zip((old,old,new,old and new),expected):
                seq.extend(alternate if choice else before)
    cycles=[]
    for j in range(4):
        put(lo,b'\xa5'*128)
        put(sp-512,bytes(512))
        ptr,mask=view(o)
        control=mask|(((flags&6)<<8) if j==3 else 0)
        struct.pack_into('>10I',memory,sp,0x600,0xb000,lo,0xc000,
                         flags<<16|first,208<<16|1050,0x50000+65536*theme,
                         0x20000,ptr,control)
        lib.ir68_trace(trace,len(trace))
        try:
            out=run(memory,regs,0x1000*(j+1),0x600,lo,lo+128,sp-512)
        finally:
            count=lib.ir68_trace(None,0)
        assert out[2:8]+out[10:15]==regs[2:8]+regs[10:15] and out[15]==sp+4
        assert memory[lo:lo+128]==heights,(n,k,j)
        if trace[:count]!=expected[j]:
            raise ValueError((n,k,j,count,len(expected[j]),[(i,u,v) for i,(u,v) in enumerate(zip(trace[:count],expected[j])) if u!=v][:4]))
        cycles.append(out[16])
    if expected[0]!=expected[1]:raise ValueError('strict divergence')
    return [n,k,x,y,o,has2,has4,delta2,delta4,count,*cycles]

with (run_dir/'verify.bin').open('rb') as f, pages.open() as p, outpath.open('x') as stream:
    next(p)
    w=csv.writer(stream,delimiter=';',lineterminator='\n')
    w.writerow(['level','tick','x','y','angle','cols2','cols4','flags2','flags4','words','c31','strict','direct','gated'])
    i=0
    while True:
        block=f.read(33288)
        if not block:break
        x,y,o,k=struct.unpack_from('>4H',block)
        while True:
            n,t,x0,y0,angle=map(int,next(p).split(';',5)[:5])
            if (t,x0,y0,angle)==(k,x,y,o):break
        w.writerow(compare(n,k,x,y,o,block[8:520]))
        i+=1
    if i!=25728:raise ValueError(('missing samples',i))
    print('Verified',i,'views')
