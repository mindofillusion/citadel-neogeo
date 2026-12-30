import numpy as np,sys,ast
from pathlib import Path
from dial_check import decode
def mat(root):
    pal,tiles=decode(root)
    assert (pal[:,1:7]==pal[:1,1:7]).all()
    z=np.zeros((5,9,32,32,4),dtype='u1')
    def paint(dest,x,y,color,tile):
        p=tiles[tile]
        dest[y*8:y*8+8,x*8:x*8+8,:3]=pal[0,color,p]
        dest[y*8:y*8+8,x*8:x*8+8,3]=p!=0
    for m,c in enumerate([1,2,3,4,6]):
        for d in range(9):
            b=z[m,d]
            for j in range(4):paint(b,1+j//2,1+j%2,c,4032+m*4+j)
            for i,(x,y,k) in enumerate([(1,0,1),(2,0,1),(3,0,2),(3,1,3),(3,2,3),(3,3,4),(2,3,5),(1,3,5),(0,3,6),(0,2,7),(0,1,7),(0,0,8)]):
                if d==k:paint(b,x,y,4,4052+i)
    return z
def maskcheck(root,folder):
    z=mat(root)
    rows=np.loadtxt(folder/'reticle.csv',skiprows=1,delimiter=';',dtype=int)
    raw=np.memmap(folder/'play.rgb','u1','r').reshape(-1,224,320,3)
    ranges=ast.literal_eval((folder/'clips.txt').read_text())
    indices=np.concatenate([np.arange(a,b) for a,b in ranges])[:len(raw)]
    allowed=(rows[indices,3]==2)&(rows[indices,2]>4)&(indices>3)&(rows[indices-3,3]==2)
    indices=indices[allowed]
    src=raw[:,96:128,144:176][allowed]
    print('FRAMES',len(indices))
    for delay in [1]:
        # Phase 0 entre la présentation et la fin des écritures FIX.
        # Lire la fin du même pas, sans avancer le temps vidéo.
        idx=indices-delay
        next_step=(rows[idx,4]==0)&(rows[idx+1,2]==rows[idx,2])&(rows[idx+1,3]==2)
        idx=idx+next_step
        m,d=rows[idx,14:16].T
        sprites=z[m,d]
        mismatch=np.any(src!=sprites[:,:,:,:3],axis=3)&(sprites[:,:,:,3]==1)
        errors=np.flatnonzero(mismatch.any(axis=(1,2)))
        print(delay,len(errors),indices[errors[:12]],'DIR',np.bincount(d),'MARK',np.bincount(m))
        assert not len(errors),(folder,indices[errors[:12]])
    print('VERIFIED')
if __name__=='__main__':maskcheck(*map(Path,sys.argv[1:3]))
