"""Audit RGB 320x224, avant encodage vidéo. Coordonnées à droite et en bas exclues."""
from compare24 import take,first
from pathlib import Path
import sys,csv
import numpy as np

def check_centers(root,takes):
    # La page affichée fait foi, même si le pas suivant prépare déjà une porte.
    indices=[{tuple(row[2:6]):i for i,row in enumerate(tr) if row[6]} for tr,_ in takes]
    keys=sorted(set.intersection(*(set(d) for d in indices)))
    memory=np.memmap(root/'clip25/vbl.bin',dtype='u1',mode='r').reshape(len(takes[2][0]),65536+69632)
    assert len(keys)>=500
    centers=wide=changes=0
    for key in keys:
        b=memory[indices[2][key]]
        page=int(b[:65536].view('>u2')[0xb600//2])
        assert page in (0,96)
        v=b[65536:].view('<u2')
        mask=np.arange(320)%5==2
        for slot in range(page+21,page+32):
            if v[0x8200+slot]&63 and v[0x8000+slot]>>8==14:
                x=int(v[0x8400+slot]>>7)
                assert 0<=x<320 and x%5==0
                mask[x:x+15]=False
                if x+7<320:mask[x+7]=True
                wide+=1
        left,right=[p[d[key]] for d,(_,p) in zip(indices[1:],takes[1:])]
        diff=(left!=right).any(axis=-1)
        assert not diff[:,mask].any(),key
        centers+=224*int(mask.sum())
        changes+=int(diff.sum())
    print(len(keys),'matching cameras,',centers,'unchanged RGB center samples,',wide,'wide strips,',changes,'modified pixels')
    assert wide>0 and changes>0

def measure(root,out):
    takes=[take(root/f'clip{i}') for i in (23,24,25)]
    check_centers(root,takes)
    report=[]
    for tick in range(12296,12307):
        pos=[first(t,tick) for t,_ in takes]
        poses=[t[i,2:6] for (t,_),i in zip(takes,pos)]
        assert all(np.array_equal(p,poses[0]) for p in poses)
        frames=[p[i].astype('i2') for (_,p),i in zip(takes,pos)]
        for label,x0,x1 in [('ensemble',0,96),('centre',35,90),('proche',0,35)]:
            v=[a[45:173,x0:x1] for a in frames]
            a,b=[np.abs(x-v[0]) for x in v[1:]]
            if label=='proche':
                assert np.array_equal(v[1],v[2]),tick
            elif label=='centre':
                assert b.sum()*4<a.sum(),tick
            else:
                assert b.sum()<a.sum(),tick
            report.append([tick,label,x0,x1,45,173,*[float(x.mean()) for x in (a,b)],
                           *[float((x==0).all(axis=2).mean()) for x in (a,b)]])
    with out.open('w') as f:
        writer=csv.writer(f,delimiter=';',lineterminator='\n')
        writer.writerow(['pas','zone','x0','x1','y0','y1','mae24','mae25','identiques24','identiques25'])
        writer.writerows(report)
    for name in ['ensemble','centre','proche']:
        a,b,i,j=np.mean([r[6:] for r in report if r[1]==name],axis=0)
        print(f'{name} MAE {a:.4f} -> {b:.4f}, reduction {100*(1-b/a):.2f}%, exact RGB {100*i:.2f} -> {100*j:.2f}%')

if __name__=='__main__':
    measure(*map(Path,sys.argv[1:]))
