"""Read the actual C planes, including both horizontal zoom views."""
from pathlib import Path
import sys
import numpy as np
from check_billboards import unpack, decode, SMALL


def verify(root):
    atlas = np.memmap(root/'atlas.bin', 'u1', 'r').reshape(-1,128)
    words = np.fromfile(root/'wall_map.bin','>u2').astype('i4').reshape(8,32768)
    samples = np.fromfile(root/'wall_pixels.bin','u1').reshape(8,32768,4)
    for t, page in enumerate(words):
        assert np.all((page % 5 == 0) & (page+4 < 55296))
        bank = 65536*((0x93 >> t) & 1)
        for start in range(0,len(page),2048):
            idx = bank+page[start:start+2048]
            p = samples[t,start:start+2048]
            regular = p.repeat(4,axis=1)
            regular[15::16,15] = 0
            tiles = unpack(atlas[idx])
            assert (tiles == regular[:,:,None]).all(), (t,start)
            for k in range(4):
                tile = unpack(atlas[idx+k+1])
                half = p[:,(k%2)*2:(k%2)*2+2].repeat(8,axis=1)
                assert (tile[:,:,[2,4,8,12,14]] == half[:,:,None]).all(), (t,start,k)
                assert (tile[:,:,[13,11,7,3,1]] == p[:,k,None,None]).all(), (t,start,k)
        for kind in range(20):
            pos = (t//4)*65536+55296+((t%4)*20+kind)*128
            image = unpack(atlas[pos:pos+128]).reshape(8,16,16,16).transpose(1,2,0,3).reshape(256,128)
            # Original 32 x 64 pose already decoded independently by the standard renderer.
            pos = 262144+132*(44*t+24+kind)
            src = dict(decode(unpack(atlas[pos:pos+132]),0,SMALL,132))[64]
            expected = src.repeat(4,axis=0).repeat(4,axis=1)
            expected[-1] = 0
            assert np.array_equal(image,expected), (t,kind)
    print('262144 groups including both zoom views and 160 scaled actor frames verified')


if __name__ == '__main__':
    verify(Path(sys.argv[1]))
