"""Contrôle du sélecteur d'armes. Seules les commandes du joueur sont injectées."""
from runner import boot,C
from code_test import encode,walk,alpha
from pathlib import Path
import os,sys,struct,hashlib
import numpy as np

def run(bios,out):
    root=Path(os.environ['SER5DIR'])/'tmp/ir68_fps'
    out=root/out
    out.mkdir(parents=True,exist_ok=False)
    cart=bytearray((root/os.getenv('IR68_GAME','demo.neo')).read_bytes())
    print(bios,hashlib.sha256(cart).hexdigest())
    d=boot(0,cart,{'ngh':'0729'},'standard',0,bios=='aes')
    a=d.workram()
    def w(p): return int.from_bytes(C.string_at(a+p,2),'big')
    def stocks():return struct.unpack('>7H',C.string_at(a+0x358,14))
    for _ in range(900):
        ptr=d.step(0,0)
        if w(0x21e)==0xc17a:break
    else: raise ValueError('boot')
    def press(key=0,wait=20):
        nonlocal ptr
        for n in range(wait+1):
            ptr=d.step(key&255 if n==0 else 0,key>>8 if n==0 else 0)
            assert w(0x21e)==0xc17a and not d.errors25() and not d.overflow25()
    def snap(name):
        img=np.frombuffer(C.string_at(ptr+24*1280,224*1280),'u1').reshape(224,320,4)[:,:,2::-1].copy().tobytes()
        (out/(name+'.rgb')).write_bytes(img)
    def enter(auto,slot,flags,stock):
        assert w(0x300)==0
        if w(0x498)!=auto:press(32)
        assert w(0x498)==auto
        snap('title'+str(auto))
        entry=(225,stock[slot],slot,flags,0,*stock)
        data=encode(0,entry)
        press(64)
        pos=0
        for v in data:
            for k in walk(pos,v):press(k,2)
            pos=v
        press(256,40)
        assert w(0x300)==2 and stocks()==stock and w(0x498)==auto,(w(0x300),stocks(),auto)
        print('CODE',auto,bytes(alpha[v] for v in data).decode(),slot,flags,stock,flush=True)
    def menu():
        press(256,26)
        assert w(0x300)==5
        press(32,34)
        assert w(0x300)==0
    def weapon(gun,ammo):
        assert (w(0x318),w(0x310))==(gun,ammo),(gun,ammo,w(0x318),w(0x310),stocks())
    press(0,36)
    assert w(0x498)==0
    initial=(0,0,9,0,5,0,12)
    flags=2+8+16+64
    for auto in (0,1):
        enter(auto,1,flags,initial)
        press(16,28)
        if not auto:
            weapon(1,0); assert stocks()==initial
        else:
            weapon(4,4); assert stocks()==(0,0,9,0,4,0,12)
        snap('action'+str(auto));menu()
    enter(1,0,flags,initial)
    press(16,28)
    weapon(0,0); assert stocks()==initial
    press(256,26); press(64,27)
    assert w(0x300)==6
    frozen=(w(0x30c),w(0x30e),stocks(),C.string_at(a+0x1000,40000))
    for j,(key,slot) in enumerate([(2,4),(2,6),(2,4),(1,6),(1,4),(4,3),(8,4),(128,6),(128,0),(1,6)]):
        press(key,25)
        assert w(0x300)==6 and frozen==(w(0x30c),w(0x30e),stocks(),C.string_at(a+0x1000,40000))
        weapon(slot,initial[slot])
        snap('arsenal'+str(j))
    press(256,32); weapon(6,12)
    press(16,28); weapon(6,11); menu()
    enter(1,3,flags,(0,0,8,0,0,0,0))
    press(16,25); weapon(3,0)
    press(256,26); press(64,25);press(1,20)
    weapon(3,0);snap('empty')
    press(256,32);menu()
    enter(1,6,flags,(0,1,0,0,0,0,1))
    press(16,35); weapon(6,0)
    press(16,25); weapon(1,0)
    assert stocks()==(0,)*7
    print('VERIFIED')
if __name__=='__main__':run(*sys.argv[1:3])
