"""Acquisition de deux prises sur le banc Geo-Lith de l'atelier. Sortie neuve."""
import argparse,hashlib,struct
from pathlib import Path
from runner import boot,C

def record(rom,dest,tag):
    cart=bytearray(rom)
    core=boot(0,cart,{'ngh':'0729'},'standard',0,True)
    ram=core.workram()
    marker=lambda: C.string_at(ram+0x21e,2)==bytes.fromhex('c17a')
    for _ in range(900):
        pixels=core.step(0,0)
        if marker():break
    else: raise RuntimeError('Démarrage')
    with (dest/(tag+'.bgr0')).open('xb') as data,(dest/(tag+'.csv')).open('x') as log:
        print('frame,key,mode,level,x,y,angle,phase,tick,hp,ammo,kills,exit,theme,gun,cards,fire,hurt',file=log)
        for t in range(720):
            key=16 if t==238 else 0
            if 400<=t<(540 if tag=='j' else 720):key=1
            if tag=='j' and 600<=t<680:key=4
            if t:pixels=core.step(key,0)
            if core.errors25() or core.overflow25() or not marker():raise RuntimeError(t)
            state=struct.unpack('>16H',C.string_at(ram+0x300,32))
            if t>=400 and state[:2]!=(2,0):raise RuntimeError(('niveau inattendu',t))
            print(t,key,*state,sep=',',file=log)
            data.write(C.string_at(pixels+24*1280,224*1280))

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('rom',type=Path)
    p.add_argument('destination',type=Path)
    p.add_argument('prise',choices=['b','j'])
    args=p.parse_args()
    rom=args.rom.read_bytes()
    args.destination.mkdir(parents=True,exist_ok=True)
    (args.destination/(args.prise+'.sha256')).open('x').write(hashlib.sha256(rom).hexdigest()+'\n')
    record(rom,args.destination,args.prise)
