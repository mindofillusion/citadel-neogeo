"""Audit indépendant des tuiles C, après génération du dictionnaire de murs."""
from pathlib import Path
import sys
import numpy as np

SMALL = [8,12,16,20,24,28,32,40,48,56,64,80,96,112,128]
LARGE = [144,160,176,192,208,224,256,288,320,352]


def unpack(data):
    # Le quadrant de droite précède celui de gauche dans chaque tuile.
    packed = data.reshape(-1,2,16,4)[:,::-1,:,:]
    colors = np.unpackbits(packed, axis=3, bitorder='little').reshape(-1,2,16,4,8)
    return (colors.transpose(0,2,1,4,3) @ np.array([1,4,2,8],dtype='u1')).reshape(-1,16,16)


def decode(tiles, start, sizes, capacity, square=False):
    pos = start
    for size in sizes:
        nx = (size + (15 if square else 31)) // (16 if square else 32)
        ny = (min(size,224)+15)//16
        end = pos+nx*ny
        assert end <= start+capacity
        image = tiles[pos:end].reshape(nx,ny,16,16).transpose(1,2,0,3).reshape(ny*16,nx*16)
        yield size, image
        pos = end


def check(frames, source):
    for size, image in frames:
        h, w = min(size,224), size//2
        y = (np.arange(h)+(size-h)//2)*64//size
        x = np.arange(w)*64//size
        actual = image[:h,:w]
        assert np.array_equal(actual, source[np.ix_(y,x)]), size
        assert not image[h:].any() and not image[:,w:].any(), size


def main(root, old=None):
    raw = np.memmap(root/'atlas.bin',dtype='u1',mode='r').reshape(-1,128)
    current = unpack(raw[262144:357376])
    if old:
        prev = np.memmap(old/'atlas.bin',dtype='u1',mode='r').reshape(-1,128)
        prior = unpack(prev[262144:357376])
        assert np.array_equal(raw[358912:],prev[358912:])
        for t in range(8):
            assert np.array_equal(raw[358400:358592],prev[357376+192*t:357376+192*(t+1)])
        print('48 projectile sets verified byte for byte')
    for index in range(372):
        small = dict(decode(current,132*index,SMALL,132))
        src = small[64]
        check(small.items(),src)
        if old:
            assert np.array_equal(current[index*132:(index+1)*132],prior[index*132:(index+1)*132])
        theme, kind = divmod(index,44)
        if theme<8 and kind<5:
            ordinal=5*theme+kind
            start=49152+960*ordinal if ordinal<17 else 65536+960*(ordinal-17)
            assert start//65536==(start+953)//65536
            check(decode(current,start,LARGE,960),src)
            if old:
                before=49152+1024*ordinal
                assert np.array_equal(current[start:start+954],prior[before:before+954])
    print('5580 small + 400 close views checked. Previous atlas compared:', bool(old))


if __name__ == '__main__':
    main(*map(Path,sys.argv[1:]))
