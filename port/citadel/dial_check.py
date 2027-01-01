"""Comparer le bandeau FIX rendu à ses tuiles et le reste de chaque bilan au témoin."""
from pathlib import Path
import numpy as np
import sys, hashlib

def decode(root):
    p=np.fromfile(root/'pal.bin',dtype='>u2').reshape(8,160,16)[:,:16].astype(int)
    # Réponse normale du réseau de résistances de Geo-Lith, sans ombre.
    weights=1/np.array([3900,2200,1000,470,220],dtype=float)
    raw=((np.arange(32)[:,None]>>np.arange(5))&1)@weights/weights.sum()
    dac=raw.copy()
    dac[1:-1]=(raw[:-2]*1.6+raw[1:-1]+raw[2:]*1.6)/4.2
    dac=(dac*255+0.5).astype('u1')
    rgb=np.stack([dac[((p>>s)&15)*2+((p>>k)&1)] for s,k in [(8,14),(4,13),(0,12)]],axis=-1)
    data=np.fromfile(root/'s1.bin',dtype='u1').reshape(-1,32)
    tiles=np.stack([(data[:,j:j+8]>>h)&15 for j in [16,24,0,8] for h in (0,4)],axis=2)
    return rgb,tiles

def panel(lut,t,angle,gun):
    pal,tiles=lut
    def band(bank,i,width):
        pixels=tiles[i:i+4*width].reshape(width,4,8,8).transpose(1,2,0,3).reshape(32,width*8)
        assert np.all(pixels>0)
        return pal[t,bank,pixels]
    key=256+16*(((angle+2)//4)%64)
    return np.concatenate([band(8,1280,1),band(8,key,4),band(8,1284,1),
                           band(9+gun,2560+t*112+gun*16,4),band(8,1288,1)],axis=1)

def check(root,folder,ref,uv4=False):
    if uv4:
        # Independent historical overlay check plus a separate full UV4 snapshot.
        # La géométrie des colonnes reste visible sous le cadre transparent.
        # Sélection explicite de la référence de la ROM, jamais selon le
        # résultat observé. Conserver le contrôle UV4 des versions 19 à 21.
        import os
        rom = root / os.environ.get('IR68_GAME','demo.neo')
        with rom.open('rb') as src:
            cart = hashlib.sha256(src.read()).hexdigest()
        projected = cart == 'c2f87077b0ae617808e8ae23668549d1966e31632190963837b15977ae317155' or cart == '0594ee6fe753ba70adaafea076f08f218a06073550994c99c555631902a71679'
        reference = 'projected-ends.sha256' if projected else 'uv4-ends.sha256'
        if cart == '6df99c1cf276705ceeafd2fe4dce7251c4661c35941e561cd2989b6fa1b1af55':
            reference = 'centered-ends.sha256'
        if cart == '7248f618de484dc7978929bb00309f379a47bfa3ab33287b2a124e6d81f9a65c':
            reference = 'adaptive-ends.sha256'
        # La cartouche témoin conserve les banques graphiques de la 30.
        if cart in ('7dc39d810a2604d63cbd2aa21b3b8c8a23c5e5fc6b0e918dae45d9a1c1d40e04',
                    '9da68b2f41c5586444c46ce231867f94afc1b7ab1949662d32ff3d08b0d346c8'):
            reference = 'paired30-ends.sha256'
        if cart in ('1e6880066f5b2ec4c65c9a6406baa6fe5b1725be49a0d3a78eafa9adb9e58af3',
                    '06ffeca101cc7f01b912cf9dc1efdb066c10f656c50bcdb3aea400d029c95255'):
            reference = 'paired31-ends.sha256'
        if cart == 'bc83e76a05bb00d522f7424d49bc1f456cc92ad41355ba356df78be92b87e1d6':
            reference = 'paired32-ends.sha256'
        records=Path(__file__).with_name(reference).read_text().splitlines()
        hashes={line.split()[1]:line.split()[0] for line in records}
        assert len(hashes)==21
    lut=decode(root)
    ends={}
    with (folder/'run.csv').open() as f:
        next(f)
        for line in f:
            a=line.split(';',17)
            if a[4]=='3':
                ends.setdefault(int(a[5])+1,tuple(map(int,(a[15],a[8],a[16]))))
    assert ends
    for level,(theme,angle,gun) in ends.items():
        name=f'end{level:02d}.rgb'
        result=np.fromfile(folder/name,dtype='u1').reshape(224,320,3)
        expected=np.fromfile(ref/name,dtype='u1').reshape(224,320,3)
        expected[176:208,112:200]=panel(lut,theme,angle,gun)
        diff=np.any(expected!=result,axis=2)
        if uv4:
            # Transparent pixels in the frame and behind HUD glyphs show the
            # new 3D surface. Compare the opaque panel and decoded instrument
            # to the old reference. hud_check.py independently reads the digits.
            if diff[50:134,50:270].any() or diff[176:208,112:200].any():
                raise ValueError((name,'panel or instrument changed'))
            if hashlib.sha256(result.tobytes()).hexdigest()!=hashes[name]:
                raise ValueError((name,reference,'full frame mismatch'))
            continue
        if diff.any():
            y,x=np.argwhere(diff)[0]
            raise ValueError((name,diff.sum(),x,y,expected[y,x],result[y,x]))
    print(len(ends),reference if uv4 else 'historical', 'bilans, instruments et empreintes conformes')
if __name__=='__main__':check(*map(Path,sys.argv[1:4]),uv4=sys.argv[4:]==['--uv4'])
