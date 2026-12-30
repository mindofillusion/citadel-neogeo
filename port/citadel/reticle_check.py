"""Audit indépendant de la sélection du réticule et des secteurs d'impact."""
import math,sys
from collections import Counter
from pathlib import Path
TRIG=[round(4096*math.sin(math.tau*i/256)) for i in range(320)]

def bearing(x,y,a):
    c,s=TRIG[a+64],TRIG[a]
    depth=x*c//4096+y*s//4096
    side=x*s//4096-y*c//4096
    if not (depth or side):return 0
    # Décision sur le même seuil rationnel que la cible, avec un quotient réel.
    slope=abs(side/depth) if depth else math.inf
    if slope<106/256:return 1 if depth>0 else 5
    if slope>256/106:return 3 if side>0 else 7
    return (2 if side>0 else 8) if depth>0 else (4 if side>0 else 6)

def predict(r):
    _,_,_,_,_,angle,gun,ammo,fire,hurt,bruise,kill,x,y,*_=r
    mark=(3 if kill else 2) if bruise else 1 if fire>1 else 4 if gun and not ammo else 0
    return mark,bearing(x,y,angle) if hurt else 0

def check(folder):
    hist,arrows,shots=Counter(),Counter(),Counter()
    observed=late=0
    pending=None
    with (folder/'reticle.csv').open() as f:
        next(f)
        for t,line in enumerate(f):
            v=list(map(int,line.split(';')))
            frame,level,tick,mode,phase=v[:5]
            assert t==frame and len(v)==16
            if mode!=2:
                pending=None
                continue
            assert 0<=v[14]<=4 and 0<=v[15]<=8,(t,v)
            # Une phase 3 inclut le tir ennemi éventuel pendant draw.
            # Le mot de cache est observé après la présentation, dès que
            # la préparation de la vue suivante a commencé.
            if pending and tick==pending[2]+1 and phase!=0:
                expected=predict(pending)
                if pending[4]==2 and pending[9]==0 and v[9]==5:
                    # Le tireur a atteint le joueur après le relevé de phase 2.
                    # L'angle utilisé par le HUD reste celui du pas précédent.
                    expected=(expected[0],bearing(v[12],v[13],pending[5]))
                    late+=1
                assert expected==tuple(v[14:]),(t,pending,expected,v)
                observed+=1
                hist[v[14]]+=1
                arrows[v[15]]+=1
                if v[15]:shots[level]+=1
                pending=None
            if phase in (2,3):pending=v
    assert observed and sum(hist.values())==sum(arrows.values())
    print('OBSERVED',observed,'MARK',sorted(hist.items()),'ARROW',sorted(arrows.items()))
    print('LATE',late,'LEVELS',sorted(shots.items()))
    print('VERIFIED')
if __name__=='__main__':check(Path(sys.argv[1]))
