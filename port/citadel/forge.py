"""Compilation UV4 de la banque C et des tables P, sans exécuter le jeu."""
from pathlib import Path
import numpy as np
import struct
import math
def blocks(src):

    for t in range(8):
        for row,(views,zones) in enumerate([(4,1),(8,1),(12,1),(16,1),(8,3),(16,2),(16,4)]):
            n=16 if row==6 else 8
            i=np.arange(256)
            p=np.arange(n*n)[:,None]
            for z in range(zones):
                u=(z+.5)*320/zones-160
                v=8.+16*row
                for a in range(views):
                    theta=math.tau*a/views
                    c,s=math.cos(theta),math.sin(theta)
                    def field(x,y):
                        scale=32/y
                        return (c*208+s*x)*scale,(s*208-c*x)*scale
                    ox,oy=field(u,v)
                    x,y=field(u+i%16-7.5,v+i//16-7.5)
                    dx=(np.floor(x-ox).astype(int)+(p//n)*(64//n))%64
                    dy=(np.floor(y-oy).astype(int)+(p%n)*(64//n))%64
                    k=dx+64*dy
                    yield np.stack([src[t,0,k[:,i^240]],src[t,1,k]],axis=1).reshape(-1,256)
def encode(pix):
    p=pix.reshape(-1,16,2,8)[:,:,::-1,:]
    return np.packbits((p[...,None,:]>>np.array([0,2,1,3])[:,None])&1,axis=-1,bitorder="little").transpose(0,2,1,3,4).copy().reshape(-1,128)

def build(raw,src,out,pal=None):
    if len(raw)!=67108864:raise ValueError("taille C")
    atlas=bytearray(len(raw))
    atlas[262144*128:360448*128]=raw[262144*128:360448*128]
    banks=[]
    for i,cap in enumerate((65536,65536,8192)):
        page=Path(f'wall{i}.bin').read_bytes()
        if len(page)%128 or len(page)>cap*128:raise ValueError(('banque murs',i))
        k=i*65536*128
        atlas[k:k+len(page)]=page
        banks.append(len(page)//128)
    enemies=Path('actor_zoom.bin').read_bytes()
    assert len(enemies)==20480*128
    for b in range(2):
        k=(b*65536+55296)*128
        assert banks[b]<=55296
        atlas[k:k+10240*128]=enemies[b*10240*128:(b+1)*10240*128]
    ids=Path('wall_map.bin').read_bytes()
    if len(ids)!=524288:raise ValueError("taille des indices")
    # Les deux surfaces du dernier thème sont inversées pour placer le plafond périodique en fin de liste.
    slots=[0,1,2,3,4,5,4,6,7,5,8,9,10,5,12,11]
    near=[139264+16384*i for i in range(3)]+[196608+16384*i for i in range(4)]+[360448,376832,458752,475136,491520,454656]
    far=[188416]+[393216+6144*i for i in range(10)]+[507904,514048]
    colors=bytearray(pal) if pal is not None else None
    original={}
    lut=np.zeros((8,2,16),dtype='u1')
    report=[]
    descriptors=bytearray()
    for i,tex in enumerate(src.reshape(16,4096)):
        slot=slots[i]
        t,side=divmod(i,2)
        origin=original.setdefault(slot,tex)
        mapping={}
        for pixel,ref in zip(tex,origin):
            if mapping.setdefault(int(pixel),int(ref))!=ref:raise ValueError(('motif différent',i))
        if len(set(mapping.values()))!=len(mapping) or 0 in mapping or 0 in mapping.values():raise ValueError('palette non bijective')
        if slot==12:
            im=tex.reshape(64,64)
            if np.any(im!=np.tile(im[:32,:32],(2,2))):raise ValueError('période plafond 8')
        for pixel,ref in mapping.items():
            lut[t,side,pixel]=ref
            if colors is not None:
                a=(t*2560+150*16+pixel)*2
                b=(t*2560+(151+side)*16+ref)*2
                colors[b:b+2]=pal[a:a+2]
        report.append(f"{t+1};{side};{slot};{near[slot]};{far[slot]};{mapping}")
    for t in range(8):
        for starts in (near,far):
            for side in range(2):
                at=starts[slots[2*t+side]]
                descriptors+=struct.pack('>HH',at&65535,((151+side)<<8)|((at>>16)<<4))
    it=blocks(src)
    for t in range(8):
        for first,count,step in [(far,96,64),(near,64,256)]:
            for j in range(count):
                pixels=next(it)
                for side in range(2):
                    slot=slots[2*t+side]
                    if slots.index(slot)!=2*t+side:continue
                    p=lut[t,side,pixels[side::2]]
                    if slot==12 and step==256:
                        p=p.reshape(16,16,256)[:8,:8,:].reshape(64,256)
                    k=(first[slot]+j*len(p))*128
                    atlas[k:k+len(p)*128]=encode(p).tobytes()
    extreme=Path("extreme.bin").read_bytes()
    assert len(extreme)==5120*128 and not any(atlas[352256*128:357376*128])
    atlas[352256*128:357376*128]=extreme
    close=Path('wall_zoom.bin').read_bytes()
    assert len(close)==4096*128 and not any(atlas[520192*128:])
    atlas[520192*128:]=close
    out.mkdir(exist_ok=True)
    (out/'atlas.bin').write_bytes(atlas)
    (out/'plan_slots.bin').write_bytes(descriptors)
    (out/'plans.csv').write_text('theme;surface;motif;proche;loin;couleurs\n'+'\n'.join(report)+'\n')
    if colors is not None:(out/'pal.bin').write_bytes(colors)
    print('Murs',banks,'C',len(atlas),'indices',len(ids),'plans',len(descriptors))
if __name__=='__main__':
    build(Path('raw_c.bin').read_bytes(),np.fromfile('raw_planes.bin',dtype='u1').reshape(8,2,4096),Path('.'),Path('raw_pal.bin').read_bytes())
