"""Plan de la ROM, contrôle du pointeur à la manette et par pixels FIX."""
from runner import boot,C
from dial_check import decode
import os,sys,struct,hashlib
from pathlib import Path
import numpy as np

def inspect(bios,out,level,record=False,links=False):
    root=Path(os.environ['SER5DIR'])/'tmp/ir68_fps'
    out=root/out
    out.mkdir(exist_ok=False,parents=True)
    cart=bytearray((root/os.getenv('IR68_GAME','demo.neo')).read_bytes())
    print(bios,level+1,hashlib.sha256(cart).hexdigest(),flush=True)
    d=boot(0,cart,{'ngh':'0729'},'standard',0,bios=='aes')
    a=d.workram()
    def words(p,n=1):return struct.unpack('>'+str(n)+'H',C.string_at(a+p,2*n))
    def mode():return words(0x300)[0]
    def cursor():return words(0x476,6)
    def rgb():return np.frombuffer(C.string_at(ptr+24*1280,224*1280),'u1').reshape(224,320,4)[:,:,2::-1].copy()
    pal,tiles=decode(root)
    for t in range(900):
        d.step(0,0)
        if words(0x21e)[0]==0xc17a:break
    else:raise ValueError("boot")
    ptr=None
    log=(out/'control.csv').open('w')
    print('key;mode;tick;cx;cy;west;south',file=log)
    video=(out/'play.rgb').open('wb') if record else None
    def step(k=0,n=1):
        nonlocal ptr
        for i in range(n):
            ptr=d.step(k&255,k>>8)
            assert words(0x21e)[0]==0xc17a and not d.errors25() and not d.overflow25()
            if video:video.write(rgb().tobytes())
            cx,cy,_,_,w,s=cursor()
            print(k,mode(),words(0x30c)[0],cx,cy,w,s,sep=';',file=log)
    def tap(k,wait=12):
        step(k)
        step(0,wait)
    step(0,36)
    for i in range(level):tap(8,4)
    tap(16,54)
    assert mode()==2 and words(0x302)[0]==level
    tap(256,22)
    assert mode()==5
    x,y,angle=words(0x304,3)
    exit,theme=words(0x314,2)
    assert (x//256,y//256)==cursor()[:2]
    def frozen():
        return (C.string_at(a+0x302,28),C.string_at(a+0x358,22),C.string_at(a+0x1000,40000))
    state=frozen()
    grid=np.frombuffer(state[2][:32768],'u1').reshape(64,64,8)
    walls=grid[:,:,:4]&62
    flags=((~np.isin(walls,[0,32,38,54]))*np.array([1,2,4,8])).sum(axis=2)
    colors=np.full((64,64),6)
    for side in range(4):
        colors[np.isin(walls[:,:,side],[30,36])]=3
        colors[np.isin(walls[:,:,side],[44,46])]=2
    for hit,mark,color in [(grid[:,:,5]&31==4,32,3),(grid[:,:,6]&31!=0,16,5),(grid[:,:,7]!=0,16,4)]:
        flags[hit]|=mark
        colors[hit]=color
    flags[exit//64,exit%64]|=32
    colors[exit//64,exit%64]=2
    colors[y//256,x//256]=1
    stops=[]
    def check(name,title=None,target=None,link=None):
        assert mode()==(9 if link else 5) and frozen()==state,(level,name,mode(),link,cursor())
        cx,cy,_,_,w,s=cursor()
        assert 0<=w<=29 and 0<=s<=43 and w<=cx<w+35 and s<=cy<s+21
        ids=flags+2496
        ids[cy,cx]=1292+flags[cy,cx]
        ids[y//256,x//256]=1356+((angle+16)//32)%8
        window=np.s_[s:s+21,w:w+35]
        expected=pal[theme,colors[window][::-1,:,None,None],tiles[ids[window][::-1]]]
        expected=expected.transpose(0,2,1,3,4).reshape(168,280,3)
        picture=rgb()
        if not links or record:(out/(name+'.rgb')).write_bytes(picture.tobytes())
        changed=np.any(picture[24:192,16:296]!=expected,axis=2)
        if changed.any():
            j,i=np.argwhere(changed)[0]
            raise ValueError((name,cursor(),changed.sum(),i,j))
        def text(col,row,color,string):
            pix=pal[theme,color,tiles[list(string.encode())]].transpose(1,0,2,3).reshape(8,-1,3)
            assert np.array_equal(pix,picture[8*row:8*row+8,8*col:8*col+pix.shape[1]]),(level,name,string,cursor())
        text(7,1,3,f'{cx:02d}')
        text(11,1,3,f'{cy:02d}')
        if title:text(2,2,3,title)
        if target is not None:
            text(31,2,2,f'{target%64:02d}')
            text(35,2,2,f'{target//64:02d}')
        if link:
            pos,i,n,code,val,addr=link
            assert (cx,cy)==(addr//8%64,addr//512),(level,pos,i,addr,cursor())
            text(2,25,6,'LINK')
            text(7,25,2,f'{i+1:02d}')
            text(10,25,1,f'{n:02d}')
            text(14,25,3,('OPEN','CLOSE','LOCK','UNLOCK','WALL','ITEM','COLUMN','WARP')[code])
            if code in (0,1,4):text(21,25,1,'NESW'[addr%4])
            if code in (4,5,6):text(23,25,2,f'{val:03d}')
            text(31,25,2,f'{cx:02d}')
            text(35,25,2,f'{cy:02d}')
            text(8,26,1,f'{pos%64:02d}')
            text(12,26,1,f'{pos//64:02d}')
            print('PIXELS',name,hashlib.sha256(picture.tobytes()).hexdigest())
        print(name,cx,cy,w,s,title,target,flush=True)
        stops.append(name)
        if record:step(0,53)
    def move(to):
        for _ in range(150):
            cx,cy=cursor()[:2]
            tx,ty=to
            if (cx,cy)==to:return
            key=(8 if tx>cx else 4 if tx<cx else 0)|(1 if ty>cy else 2 if ty<cy else 0)
            tap(key,3)
            if words(0x47e,2)!=last[0]:
                step(0,12)
                last[0]=words(0x47e,2)
            assert cursor()[:2]==(cx+(tx>cx)-(tx<cx),cy+(ty>cy)-(ty<cy)),(cursor(),cx,cy,key)
        raise ValueError(to)
    check('origin')
    last=[words(0x47e,2)]
    if links:
        # Relire les mots bruts en RAM, sans consulter l'index ou le CSV du générateur.
        data=state[2]
        words16=struct.unpack('>1548H',data[36904:])
        records={}
        for i,k in enumerate(words16[1:],1):
            if words16[i-1]!=65535 or k>=32768 or k in records:continue
            end=words16.index(65535,i+1)
            records[k]=words16[i+1:end]
        def effects(pos):
            b=pos*8
            if data[b+5]&31==4 and records.get(b+4):return [(7,0,records[b+4][0])]
            for side in range(4):
                wall=data[b+side]&62
                if data[b+4]>>(6-2*side)&3==1:
                    block=records.get(b+5,())[1:]
                elif wall in (44,46):
                    block=records.get(b+side,())
                    if wall==46:
                        if 65534 not in block:return []
                        block=block[block.index(65534)+1:]
                else:continue
                actions=[]
                for flag,to in zip(block[::2],block[1::2]):
                    if flag&128:break
                    actions.append((flag&255,flag>>8,to))
                return actions
            return []
        pool={i:effects(i) for i in range(4096) if effects(i)}
        if record:
            picks={2:[(7,3),(9,9),(11,16)],3:[(52,23)],10:[(10,55)]}[level]
            order=[tx+ty*64 for tx,ty in picks]
        else:
            order=[]
            standing=cursor()[:2]
            pending=set(pool)
            while pending:
                pos=min(pending,key=lambda i:(max(abs(i%64-standing[0]),abs(i//64-standing[1])),i))
                order.append(pos)
                standing=(pos%64,pos//64)
                pending.remove(pos)
        emitted=0
        # Une case vide ne doit provoquer ni reprise ni retour à l'accueil.
        vacant=next(i for i in range(4096) if i not in pool and abs(i%64-x//256)+abs(i//64-y//256)==1)
        move((vacant%64,vacant//64))
        tap(16,12);assert mode()==5 and state==frozen()
        tap(32,26);assert mode()==5 and cursor()[:2]==(x//256,y//256)
        last[0]=words(0x47e,2)
        for pos in order:
            b=pool[pos]
            if cursor()[:2]==(pos%64,pos//64):
                move(((pos%64)^1,pos//64))
            move((pos%64,pos//64))
            step(0,8)
            home=cursor()
            image=rgb()
            if record:step(0,55)
            tap(16,25)
            for i,(op,val,addr) in enumerate(b):
                if i:tap(8 if i&1 else 16,24)
                check('link%d-%02d'%(pos,i),link=(pos,i,len(b),op,val,addr))
                emitted+=1
            if len(b)>1:
                tap(8,24)
                check('wrap%d'%pos,link=(pos,0,len(b),*b[0]))
                tap(4,24)
                check('prev%d'%pos,link=(pos,len(b)-1,len(b),*b[-1]))
            tap(32,24)
            assert mode()==5 and frozen()==state and cursor()[:2]==home[:2] and cursor()[4:]==home[4:]
            assert np.array_equal(image,rgb()),('back',pos)
            last[0]=words(0x47e,2)
        if order:
            tap(16,24);assert mode()==9
        tap(256,45);assert mode()==2 and words(0x30c)[0]>int.from_bytes(state[0][10:12],'big')
        print("LINKS",level+1,len(order),emitted,len(stops)-1)
        print("VERIFIED",level+1,len(stops),len(stops)*735)
        return
    if level==2:
        for i,(tx,ty,title,target) in enumerate([(7,3,'READER',1593//8),(9,9,'TELEPORT',28217//8),(11,16,'SWITCH',7233//8)]):
            move((tx,ty));step(0,4)
            check(f'inspect{i}',title,target)
    step(9,390);step(0,15)
    assert cursor()[:2]==(63,63),cursor()
    check('northeast')
    step(6,390);step(0,15)
    assert cursor()[:2]==(0,0),cursor()
    check('southwest')
    move((exit%64,exit//64));step(0,4)
    check('exit','EXIT')
    tap(64,18)
    assert mode()==6
    tap(64,22)
    check('arsenal','EXIT')
    if level<21:
        tap(128,18)
        assert mode()==8
        tap(32,22)
        check('resume','EXIT')
    tap(256,45)
    assert mode()==2 and words(0x30c)[0]>int.from_bytes(state[0][10:12],'big')
    print("VERIFIED",level+1,len(stops),len(stops)*735)
if __name__=='__main__':inspect(sys.argv[1],sys.argv[2],int(sys.argv[3]),'record' in sys.argv,'links' in sys.argv)
