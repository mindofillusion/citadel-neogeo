"""Contrôle hors ligne sur des captures brutes de la candidate et deux campagnes."""
from pathlib import Path
import argparse, csv
import numpy as np

def changes(a,p,box):
    x,y,r,b=box
    return (a[y:b,x:r]!=p[y:b,x:r]).any(axis=2).mean()

def fit(a,p,box,plane):
    """Grossissement du mur ou coefficient radial de la surface. Aucune retouche."""
    h,w=a.shape[:2]
    x,y,r,b=box
    yy,xx=np.mgrid[y:b,x:r]
    u,v=xx-(w-1)/2,yy-(h-1)/2
    old=p.mean(axis=2)
    new=a[y:b,x:r].mean(axis=2)
    new-=new.mean()
    def corr(q):
        z=1+q*(abs(v) if plane else 1)
        X,Y=u/z+(w-1)/2,v/z+(h-1)/2
        i,j=np.floor(X).astype(int),np.floor(Y).astype(int)
        dx,dy=X-i,Y-j
        m=(old[j,i]*(1-dx)+old[j,i+1]*dx)*(1-dy)+(old[j+1,i]*(1-dx)+old[j+1,i+1]*dx)*dy
        m-=m.mean()
        norm=np.sqrt((m*m).mean()*(new*new).mean())
        return (m*new).mean()/norm if norm else -1
    space=np.arange(0,.00351,.00001) if plane else np.arange(-.01,.22,.001)
    return max((corr(q),q) for q in space)

def walk(path,boxes):
    frames=np.memmap(path,dtype='u1',mode='r').reshape(-1,224,320,4)[..., :3]
    errors=[]
    for n in range(400,min(len(frames),440)):
        a,p=frames[n],frames[n-1]
        if changes(a,p,boxes[2])<.2:continue
        quality,g=fit(a,p,boxes[2],False)
        if quality<.45 or g<=0:raise ValueError(('mur non suivi',n,quality,g))
        y=np.where((a[:,:,2]>175)&(a[:,:,1]>160)&(a[:,:,0]<60))[0]
        if not len(y) or y.min()>=112:raise ValueError('porte hors cadre')
        expected=g/(112-y.min())
        for label,box in zip(('plafond','sol'),boxes):
            score,k=fit(a,p,box,True)
            if score<.35 or k<=0:raise ValueError(('plan immobile ou mal suivi',label,n,k,score))
            err=abs(50/(1+50*k)-50/(1+50*expected))
            print(n,label,'corrélation',round(score,3),'écart px',round(err,3))
            errors.append(err)
        # Dernier rang UV2. Relever séparément les masquages par le HUD.
        for label,box in [('plafond',(48,2,272,14)),('sol',(46,210,108,222))]:
            score,k=fit(a,p,box,True)
            err=abs(104/(1+104*k)-104/(1+104*expected))
            print(n,label,'r=104','corrélation',round(score,3),'écart px',round(err,3),
                  'zone à inspecter' if score<.35 or k<=0 else 'estimation')
        if len(errors)==8:break
    if len(errors)!=8 or np.mean(errors)>=1:raise ValueError(('défilement',errors))

def turn(path):
    frames=np.memmap(path,dtype='u1',mode='r').reshape(-1,224,320,4)[..., :3]
    count=0
    for i in range(600,min(690,len(frames))):
        a,p=frames[i],frames[i-1]
        if changes(a,p,(0,92,320,132))<.5:continue
        count+=1
        for box in [(60,0,130,12),(60,175,84,201)]:
            if changes(a,p,box)<.5:raise ValueError(('retard au virage',i,box))
    if count<25:raise ValueError(('virage incomplet',count))
    print('Virage',count,'transitions synchronisées')

def campaign(path):
    with path.open(encoding='utf-8-sig') as file:
        rows=list(csv.DictReader(file,delimiter=';'))
    if [int(r['level']) for r in rows]!=list(range(1,22)):raise ValueError('21 cartes attendues')
    for r in rows:
        n=int(r['rgb_changes']); span=int(r['refreshes'])
        if span<=0 or not 20*264*span<=15625*n<=25*264*span:
            raise ValueError((path,r['level'],'cadence hors cible'))
    print(path,'21 cartes dans la cible en moyenne par carte')
    with path.with_suffix('.frames.csv').open() as file:
        from collections import deque
        window=deque(maxlen=60)
        prev=None
        slow=total=0
        for row in csv.DictReader(file,delimiter=';'):
            pose=tuple(row[k] for k in ('x','y','angle'))
            if not prev or prev[0]!=row['level']:window.clear()
            else:
                window.append((pose!=prev[1],int(row['changed'])))
                if len(window)==60 and sum(v[0] for v in window)>=20:
                    total+=1
                    slow+=sum(v[1] for v in window)*15625<20*60*264
            prev=row['level'],pose
    print('Fenêtres lentes en mouvement',slow,'sur',total)
    if not total or slow*511987>478*total:raise ValueError('Proportion de fenêtres lentes dégradée')

if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    for name in ['captures','aes','mvs']:parser.add_argument(name,type=Path)
    opt=parser.parse_args()
    if (opt.captures/'b.sha256').read_bytes()!=(opt.captures/'j.sha256').read_bytes():
        raise ValueError('Les deux prises proviennent de ROM différentes')
    walk(opt.captures/'b.bgr0',[(46,4,267,28),(45,176,107,202),(42,80,209,148)])
    turn(opt.captures/'j.bgr0')
    for path in [opt.aes,opt.mvs]:campaign(path)
    print('Seuils partiels satisfaits. Vérifier aussi les joints, le retour et les pas latéraux.')
