"""Comparaison des images brutes en ordre de présentation, sans interpolation."""
from pathlib import Path
import hashlib,sys
def sequence(path):
    rows=[list(map(int,l.split(';'))) for l in (path/'run.csv').read_text().splitlines()[1:]]
    active=[r[0] for r in rows if r[4]==2 and r[10]>0]
    with (path/'play.rgb').open('rb') as f:
        f.seek(active[0]*320*224*3)
        previous=None
        for t in range(active[0],active[-1]+1):
            frame=f.read(320*224*3)
            assert len(frame)==320*224*3
            if previous!=frame:
                yield t,hashlib.sha256(frame).hexdigest()
            previous=frame
before,after=map(Path,sys.argv[1:])
# Une lecture par retour vertical. Une phase de calcul qui ne traverse pas
# l'interruption vidéo n'est pas observable dans le journal intermédiaire.
# La séquence RVB complète est comparée séparément, sans sous-échantillonnage.
def states(p):
    data=(p/'geometry.bin').read_bytes()
    size=8+512+32768
    assert len(data)%size==0
    states = {}
    for i in range(0,len(data),size):
        tick=int.from_bytes(data[i+6:i+8],'big')
        assert tick==len(states), (p,tick,len(states))
        states[tick]=data[i:i+size]
    with (p/'run.csv').open() as f:
        last=f.readlines()[-1].split(';')
    assert last[4]=='3' and len(states)==int(last[10]), (p,len(states),last[10])
    sampled=(p/'verify.bin').read_bytes()
    for i in range(0,len(sampled),size):
        tick=int.from_bytes(sampled[i+6:i+8],'big')
        assert states[tick]==sampled[i:i+size],(p,tick)
    return states
ref=states(before)
out=states(after)
assert ref and set(ref)==set(out)
for key in ref:assert ref[key]==out[key],key
print(len(ref),"poses communes, cartes et rayons identiques",file=sys.stderr)
a=list(sequence(before));b=list(sequence(after))
assert len(a)==len(b)>0
print("index;generic;optimized;sha256_rgb")
for i,((t,x),(u,y)) in enumerate(zip(a,b)):
    assert x==y,(i,t,u,x,y)
    print(i,t,u,x,sep=';')
