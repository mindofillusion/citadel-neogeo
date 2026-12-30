"""Vérification du point de reprise par les prises manette Geo-Lith AES ou MVS."""
from runner import boot,C
import os,sys,struct,hashlib,ast,re
from pathlib import Path
import numpy as np
alpha=b'23456789ABCDEFGHJKLMNPQRSTUVWXYZ'
def encode(level,entry):
    hp,ammo,gun,mask,parts,zero,*stock=entry
    assert len(stock)==6 and not zero and ammo==([zero]+stock)[gun]
    data=[level,*divmod(hp,32),gun+8,parts+8*(mask>>6),(mask>>1)&31]
    for v in stock:data.extend(divmod(v,32))
    return data+[sum(data)%32,sum((18-i)*x for i,x in enumerate(data))%32]

def walk(pos,v):
    x,y=pos%8,pos//8
    dx=(v%8-x+4)%8-4
    dy=(v//8-y+2)%4-2
    return [8 if dx>0 else 4]*abs(dx)+[2 if dy>0 else 1]*abs(dy)+[16]

def test(bios,dest,source,full):
    root=Path(os.environ['SER5DIR'])/'tmp/ir68_fps'
    out=root/dest
    out.mkdir(exist_ok=True,parents=True)
    cart=bytearray((root/os.getenv('IR68_GAME','demo.neo')).read_bytes())
    print(bios,hashlib.sha256(cart).hexdigest())
    d=boot(0,cart,{'ngh':'0729'},'standard',0,bios=='aes')
    a=d.workram()
    def words(p,n=1):return struct.unpack('>'+str(n)+'H',C.string_at(a+p,2*n))
    def mode():return words(0x300)[0]
    def editor():return words(0x456,2)
    for t in range(900):
        d.step(0,0)
        if words(0x21e)[0]==0xc17a:break
    else:raise ValueError("boot")
    def step(k=0,wait=5):
        ptr=d.step(k&255,k>>8)
        for _ in range(wait):ptr=d.step(0,0)
        assert words(0x21e)[0]==0xc17a
        return ptr
    def snap(name):
        buf=C.string_at(step()+24*1280,224*1280)
        rgb=np.frombuffer(buf,'u1').reshape(224,320,4)[:,:,2::-1].copy().tobytes()
        (out/(name+'.rgb')).write_bytes(rgb)
    def enter(data):
        step(64)
        assert mode()==7 and editor()==(0,0),(mode(),editor())
        pos=0
        for i,v in enumerate(data):
            for key in walk(pos,v):step(key,2)
            assert editor()==(i+1,v),(i,v,editor(),mode())
            pos=v
        assert list(C.string_at(a+0x442,20))==data
    step(0,36)
    snap('title')
    origin=(225,0,0,0,0,0,0,0,0,0,0,0)
    entries={0:origin}
    for l,row in re.findall(r'^CARRY (\d+) \d+ (\(.*\))$',(root/source).read_text(),re.M):
        entries[int(l)]=ast.literal_eval(row)
    assert len(entries)==21
    for level in ([19,20,0]+list(range(1,19)) if full else [19]):
        entry=entries[level]
        data=encode(level,entry)
        if level==19:
            # Valeurs délibérément impossibles mais avec des sommes exactes.
            invalid=[encode(21,origin),
                     encode(0,(225,0,0,0,1,0,0,0,0,0,0,0)),
                     encode(0,(501,*origin[1:])),
                     encode(0,(0,*origin[1:])),
                     encode(0,(225,0,6,0,0,0,0,0,0,0,0,0))]
            for i in range(6):
                over=list(origin)
                over[6+i]=1000
                invalid.append(encode(0,over))
            for n,bad in enumerate(invalid):
                enter(bad)
                step(256)
                assert mode()==7 and words(0x302)==(0,),(mode(),words(0x302),n)
                step(64)
                assert mode()==0
            print("REJECTED",len(invalid),"invalid inventories")
            enter(data[:-1]+[data[-1]^1])
            step(256)
            assert mode()==7
            snap('invalid')
            step(32)
            assert editor()==(19,data[-1]^1)
            for key in walk(data[-1]^1,data[-1]):step(key)
            snap('ready')
        else:enter(data)
        step(256,22)
        assert mode()==2,(mode(),editor(),data,words(0x300,18))
        hp,ammo,gun,mask,parts,*stock=entry
        expected=(hp,gun,mask,parts,*stock)
        assert words(0x42c,11)==expected,(words(0x42c,11),expected)
        assert words(0x302)==(level,) and words(0x30e,2)==(hp,ammo)
        assert words(0x358,7)==tuple(stock) and words(0x318)==(gun,)
        assert words(0x366,4)==(0,0,0,0)
        step(256,10)
        assert mode()==5,(mode(),words(0x300,16))
        frozen=words(0x302,15)
        step(128)
        assert mode()==8,(mode(),editor())
        assert list(C.string_at(a+0x442,20))==data
        snap(f'code{level+1:02d}')
        assert words(0x302,15)==frozen
        if level==19:
            step(256,12)
            assert mode()==2 and words(0x30c)[0]>frozen[5]
            step(256,10)
            assert mode()==5
            step(128)
        step(32,14)
        assert mode()==5
        step(32,12)
        assert mode()==0,(mode(),words(0x300,27))
        print('PASS',level+1,bytes(alpha[v] for v in data).decode(),entry,flush=True)
    print("VERIFIED")

if __name__=='__main__':test(*sys.argv[1:4], 'full' in sys.argv)
