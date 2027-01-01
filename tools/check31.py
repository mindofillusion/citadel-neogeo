"""Audit du passage niveau 17 sur sorties VRAM du 68000, indépendant de l'encodeur."""
import ast,sys,csv,math
from pathlib import Path
import numpy as np


def edge_sample(angle, column, edge, depth, profile):
    oblique = ((angle+32)&64!=0)!=(edge%2==0)
    if profile=='angle':
        return oblique
    # Compute the normal component from the native five-pixel strip centre.
    t=math.tau*angle/256
    k=(5*column-157.5)/208
    dx=math.cos(t)+math.sin(t)*k
    dy=math.sin(t)-math.cos(t)*k
    normal=int(256*abs(dx if edge&1 else dy)+0.5)
    return (oblique or profile=='direct') and 256*depth>208*normal


def wall(v,mmap,centers,t,z,u,e,f,j,h,angle,column,profile):
    if z>=4096:
        assert not h
        return 0
    m=((f&62)//2)-1
    assert 0<=m<32 and 0<=u<64
    row=mmap[t,m,u]
    attr=((m+(48 if z>=1050 or e&1 else 16))<<8)|(((0x93>>t)&1)<<4)
    if z>208:
        target=53248//z
        frontal=(abs(((angle-64*(1-(e&1))+64)%128)-64)<32)
        if angle%64==32:frontal=((angle+32)&64!=0)==(e%2==0)
        attr |= (f&1) or int(z<260 and frontal)
        expected=row
        height=((384+target//2)<<7)|16
        step=1
    else:
        step=2 if z>104 else 4
        target=min(255,(53248//step+z//2)//max(1,z))
        height=0xc020
        attr|=int(step==4)
        width=16//step
        expected=np.concatenate([row[8:8+width],row[8-width:8]])
        keys=np.repeat(expected,step)
        packed=centers[expected]
        expected=((packed[:,None]>>np.arange(16-16//step,-1,-16//step)) & ((1<<(16//step))-1)).reshape(-1)
    if step==2:
        sel=(keys>=256)&(keys<1280)&edge_sample(angle,column,e,z,profile)
        expected[sel]=61440+(((0x93>>t)&1)*2048)+2*(keys[sel]-256)+(np.arange(32)[sel]%2)
        attrs=np.full(32,attr)
        attrs[sel]=(attr&0xff00)|112|(f&1)
        attr=attrs
        if sel.any():step=3
    if step==4:
        sel=(keys>=256)&(keys<1280)&edge_sample(angle,column,e,z,profile)
        expected[sel]=22528+(((0x93>>t)&1)*4096)+4*(keys[sel]-256)+(np.arange(32)[sel]%4)
        attrs=np.full(32,attr)
        attrs[sel]=(attr&0xff00)|80|(f&1)
        attr=attrs
        if sel.any():step=5
    assert h==height and v[0x8000+j]==0x400+target-1,(j,z,h,height,v[0x8000+j],target)
    tiles=v[j*64:j*64+2*len(expected)].reshape(-1,2)
    assert (tiles[:,0]==expected).all() and (tiles[:,1]==attr).all(),(j,z,tiles[0],expected[0],attr)
    return step


def verify(root,run,output,profile='angle'):
    if profile not in ('direct','gated','angle'):
        raise ValueError(profile)
    ranges=ast.literal_eval((run/'clips.txt').read_text())
    begin,end=ranges[0]
    length=sum(b-a for a,b in ranges)
    ram=np.memmap(run/'vbl.bin',dtype='u1',mode='r').reshape(length,65536+69632)
    centers=np.fromfile(root/'centers.bin','>u2').astype('i4')
    mmap=np.fromfile(root/'wall_map.bin','>u2').astype('i4').reshape(8,32,64,16)
    counts={0:0,1:0,2:0,3:0,4:0,5:0}
    seen=set()
    peak=0
    extra_count=0
    for block in ram:
        a=block[:65536].view('>u2')
        tick=int(a[390])
        live=block[65536:].view('<u2')[0x8200:0x8200+194]&63
        peak=max(peak,int(np.count_nonzero(live)))
        assert peak<=96 and not (live[192] and live[193])
        extra_count+=int(bool(live[192] or live[193]))
        if a[389]!=3 or tick in seen:
            continue
        seen.add(tick)
        first=21+int(a[0x3da//2])
        page=96-int(a[0xb600//2])
        v=block[65536:].view('<u2')
        for i,hit in enumerate(a[0xb000//2:0xb200//2].reshape(64,4)):
            k=wall(v,mmap,centers,int(a[395]),*map(int,hit),first+page+i,int(a[0xb602//2+first+i]),int(a[388]),i,profile)
            counts[k]+=1
    # All 456 extreme columns of this N17 excerpt map to the centre
    # under the depth test. Pin all six categories, including zero.
    if profile=='angle':
        assert min(counts[k] for k in (1,3,4,5))>0
    else:
        expected=(7894,1508) if profile=='gated' else (7527,1875)
        assert tuple(counts[i] for i in range(6))==(723,32811,*expected,456,0), counts
    print(len(ram),'refreshes, peak',peak,'active sprites, foreground used',extra_count)
    print(len(seen),'complete back pages',counts)
    rows=[]
    tr=np.loadtxt(run/'display.frames.csv',dtype=int,skiprows=1,delimiter=';')
    for tick in range(12254,12302):
        pos=tr[(tr[:,2]==tick)&(tr[:,6]==1)][0,1]
        assert begin <= pos < end
        data=ram[pos-begin]
        a=data[:65536].view('>u2')
        v=data[65536:].view('<u2')
        b=int(a[0xb600//2])
        live=np.flatnonzero(v[0x8200:0x8200+194]&63)
        assert len(live)<=96 and (193-b//96) not in live
        extra=192+b//96
        if 12262<=tick<=12266:
            height=[192,208,224,224,224][tick-12262]
            strips=(height+31)//32
            for i,j in enumerate(range(b+95,b+95-strips,-1) if tick==12262 else [extra,*range(b+95,b+96-strips,-1)]):
                assert j in live and (int(v[0x8200+j])&63)==height//16,(tick,i,j,height,int(v[0x8200+j])&63)
                assert v[0x8400+j]>>7==160-height//4+16*i and v[0x8000+j]==0xfff,(tick,i,v[0x8400+j]>>7)
                tiles=v[j*64:j*64+height//8].reshape(-1,2)
                assert np.all(tiles[:,1]>>8==84)
                assert np.all(np.diff(tiles[:,0])==1)
        bands=[]
        for slot in range(b+95,b+84,-1):
            id=int(v[slot*64+1])//256-80
            if int(v[0x8200+slot])&63 and 54<=id<64:
                zoom=int(v[0x8000+slot])
                x=int(v[0x8400+slot])>>7
                height=(zoom&255)+1
                if height==256:
                    # SCB2 0xfff = tuiles non réduites. Retrouver la taille
                    # logique à partir de la table des petits sprites.
                    base=262144+(44*int(a[395])+id-20)*132
                    tile=int(v[slot*64])+((int(v[slot*64+1])&0xf0)<<12)
                    for h in (8,12,16,20,24,28,32,40,48,56,64,80,96,112,128):
                        after=base+((h+31)//32)*((h+15)//16)
                        if base<=tile<after:
                            height=h
                            break
                        base=after
                    assert height!=256
                else:
                    theme=int(a[395])
                    tile=int(v[slot*64])+((int(v[slot*64+1])&0xf0)<<12)
                    if tick==12265:
                        key=(root/'trim.bin').read_bytes()[theme*4+id-52]
                        assert key and id==54
                        n,base=5,358912+80*(key-1)
                    elif id in (54,55) and height<=192:
                        n=4 if height<=128 else 5 if height<=160 else 6
                        base=131072+(theme*4+id-52)*240+{4:0,5:64,6:144}[n]
                    else:
                        n=8
                        base=(theme//4)*65536+55296+((theme%4)*20+id-44)*128
                    assert base<=tile<base+16*n and (tile-base)%16==0,(tick,tile,base)
                    assert np.array_equal(v[slot*64:slot*64+32:2],np.arange(tile%65536,tile%65536+16))
                bands.append((id,x if x<320 else x-512,(zoom>>8)+1,height))
        if 12263<=tick<=12266:
            size=[136,152,170,192][tick-12263]
            assert bands and all(b[3]==size for b in bands), (tick,bands)
            assert all(x+w==q[1] for (_,x,w,h),q in zip(bands,bands[1:]))
            center=[262,269,279,291][tick-12263]
            assert bands[0][1]==center-size//4+(5 if tick==12265 else 0)
            assert min(320,bands[-1][1]+bands[-1][2])==min(320,center+size//4+size//2%2-(3 if tick==12265 else 0))
        if 12270<=tick<=12273:
            assert not bands, (tick,bands)
        if 12276<=tick<=12289:
            assert bands, tick
            assert len({(n,h) for n,x,w,h in bands})==1
            assert all(x+w==q[1] for (_,x,w,h),q in zip(bands,bands[1:]))
            if tick>=12286:assert bands[0][0]==[56,57,58,58][tick-12286]
        rows.append((tick,pos,int(a[393]),len(bands),len(live),int(extra in live),*(bands[0] if bands else ('',)*4)))
    with output.open('w',newline='') as f:
        writer=csv.writer(f,delimiter=';',lineterminator='\n')
        writer.writerow(['pas','vbl','victimes','bandes','actifs','avant_plan','pose','x_debut','largeur_bande','hauteur'])
        writer.writerows(rows)
    print('48 views, continuous actor and impact checked')


if __name__=='__main__':
    if len(sys.argv) not in (4,5):raise SystemExit('root run output [angle|gated|direct]')
    verify(*map(Path,sys.argv[1:4]),*sys.argv[4:])
