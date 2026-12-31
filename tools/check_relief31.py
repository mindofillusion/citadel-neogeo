from pathlib import Path
import sys
import numpy as np
from check_billboards import unpack, decode, SMALL

def verify(root):
    atlas = np.memmap(root/'atlas.bin', 'u1', 'r').reshape(-1,128)
    words = np.fromfile(root/'wall_map.bin','>u2').astype('i4').reshape(8,32768)
    samples = np.fromfile(root/'wall_pixels.bin','u1').reshape(8,32768,4)
    lut = np.fromfile(root/'centers.bin','>u2')
    assert len(lut)==55296
    total=restored=symmetric=0
    for t, page in enumerate(words):
        assert np.all((page>=256)&(page<55296))
        bank = 65536*((0x93 >> t) & 1)
        zoom = unpack(atlas[bank:bank+256])
        taps=[2,4,8,12,14]
        mirror=[13,11,7,3,1]
        for start in range(0,len(page),2048):
            idx = np.arange(start,start+2048)
            u = (idx//16)%64
            p = samples[t,idx]
            left = samples[t,idx-16*(u>0)]
            right = samples[t,idx+16*(u<63)]
            base = p.repeat(4,axis=1)
            exact = np.stack([left,left,p,right,right],axis=2).repeat(4,axis=1)
            base[15::16,15] = 0
            exact[15::16,15,:] = 0
            tiles = unpack(atlas[bank+page[idx]])
            assert (tiles[:,:,[0,3,5,6,7,8,9,10,11,15]] == base[:,:,None]).all()
            rich = (tiles[:,:,taps]==exact).all(axis=(1,2))
            flat = (tiles[:,:,taps]==base[:,:,None]).all(axis=(1,2))
            assert (rich|flat).all(), (t,start)
            # A flip can mean reversed U or a direct, front-facing wall.
            # Only symmetric shoulders are valid under either interpretation.
            active=((page[idx]<1280)&rich)[:,None]
            outer=np.where(active&(exact[:,:,0]==exact[:,:,4]),exact[:,:,0],base)
            assert np.array_equal(tiles[:,:,1],outer)
            assert np.array_equal(tiles[:,:,13],outer)
            symmetric+=int((outer[:,::4]!=base[:,::4]).sum())
            total+=int((~(rich&flat)).sum())
            restored+=int((rich&~flat).sum())
            center = lut[page[idx]]
            for j in range(2):
                half = (center>>(8-8*j))&255
                expected = p[:,2*j:2*j+2].repeat(8,axis=1)
                assert (zoom[half][:,:,taps]==expected[:,:,None]).all()
            for j in range(4):
                quarter = (center>>(12-4*j))&15
                assert (zoom[quarter][:,:,mirror]==p[:,j,None,None]).all()
        for kind in range(20):
            pos = (t//4)*65536+55296+((t%4)*20+kind)*128
            image = unpack(atlas[pos:pos+128]).reshape(8,16,16,16).transpose(1,2,0,3).reshape(256,128)
            pos = 262144+132*(44*t+24+kind)
            src = dict(decode(unpack(atlas[pos:pos+132]),0,SMALL,132))[64]
            expected = src.repeat(4,axis=0).repeat(4,axis=1)
            expected[-1] = 0
            assert np.array_equal(image,expected), (t,kind)
            if kind in (0,1,10,11):
                pose=t*4+2*(kind//10)+kind%10
                for n,offset in [(4,0),(5,64),(6,144)]:
                    k=131072+pose*240+offset
                    frame=unpack(atlas[k:k+n*16]).reshape(n,16,16,16).transpose(1,2,0,3).reshape(256,16*n)
                    want=src.repeat(4,axis=0)[:,(2*np.arange(16*n)+1)//n]
                    want[-1]=0
                    assert np.array_equal(frame,want),(t,kind,n)
    for b in range(2):
        src=unpack(atlas[65536*b+256:65536*b+1280])
        base=520192+b*2048
        actual=unpack(atlas[base:base+2048]).reshape(1024,32,16)
        ref=src[:,::4,:][:,:,[2,8,8,8,14]].repeat(8,axis=1)
        assert np.array_equal(actual[:,:,taps],ref)
        assert np.array_equal(actual[:,:,mirror],ref[:,:,::-1])
        start=350208+4096*b
        zoom=unpack(atlas[start:start+4096]).reshape(1024,64,16)
        ref=src[:1024,::4,:][:,:,[2,8,8,8,14]].repeat(16,axis=1)
        assert np.array_equal(zoom[:,:,taps],ref)
        assert np.array_equal(zoom[:,:,mirror],ref[:,:,::-1])
        for probes in (taps,mirror):
            # One source row covers 8 lines at 2x and 16 at 4x.
            assert np.array_equal(actual[:,::8,probes],zoom[:,::16,probes])
    trim=(root/'trim.bin').read_bytes()
    assert len(trim)==32 and sorted(filter(bool,trim))==list(range(1,20))
    for pose,key in enumerate(trim):
        if not key: continue
        t,j=divmod(pose,4)
        b=262144+132*(44*t+24+10*(j//2)+j%2)
        src=dict(decode(unpack(atlas[b:b+132]),0,SMALL,132))[64]
        assert not src[:,[0,1,31]].any()
        b=358912+80*(key-1)
        pic=unpack(atlas[b:b+80]).reshape(5,16,16,16).transpose(1,2,0,3).reshape(256,80)
        ref=src.repeat(4,axis=0)[:,2+(2*np.arange(80)+1)*29//160]
        ref[-1]=0
        assert np.array_equal(pic,ref),pose
    print(symmetric,"symmetric mirror samples restored at 1x")
    print("19 trimmed poses, 8192 extreme tiles and both orientations verified")
    print("extreme references in central half",int((words.reshape(-1,16)[:,4:12]<1280).sum()))
    print("4096 contact tiles verified in both directions",int((words<1280).sum()),"references")
    assert np.array_equal(atlas,np.memmap(root/'demo.neo','u1','r',offset=(root/'demo.neo').stat().st_size-atlas.size).reshape(-1,128))
    print('96 compact walk frames and cartridge C data verified')
    print('262144 groups, two centered modes and 160 scaled actor frames verified')
    print(restored,'of',total,'nonuniform groups retain both original neighbours')
    assert restored*100>=total*75

if __name__=='__main__':
    verify(Path(sys.argv[1]))
