"""Audit des compteurs écrits par la cartouche. Lecture seule côté PC."""
import sys,csv
from collections import Counter
import numpy as np
from pathlib import Path

def check(root,folder):
    with (root/'effects.csv').open() as meta:
        route={int(r['cue']):int(r['voice']) for r in csv.DictReader(meta,delimiter=';')}
    assert sorted(route)==list(range(1,32))
    with (root/'distance.csv').open() as meta:
        for r in csv.DictReader(meta,delimiter=';'):
            assert int(r['voice'])==route[int(r['base'])]
            route[int(r['cue'])]=int(r['voice'])
    assert sorted(route)==list(range(1,87))
    histogram=Counter()
    unsteady=[]
    prev=counts=peak=0
    levels={}
    with (folder/'voices.csv').open() as f:
        next(f)
        for t,line in enumerate(f):
            values=line.strip().split(';')
            i,level,tick,total,replaced,sent,used,depth,last=map(int,values[:9])
            assert t==i and depth<=6 and used<=6 and 0<=last<=86,(i,values)
            assert ((sent-prev)&65535)<=1,(i,prev,sent)
            if sent!=prev:
                assert last in route
                histogram[last]+=1
                counts+=1
                levels.setdefault(level,Counter())[route[last]]+=1
            prev=sent
            peak=max(peak,depth)
            queue=bytes.fromhex(values[9])
            assert len(queue)==6
            assert all(not cue or route[cue]==channel for channel,cue in enumerate(queue))
            if (total-replaced-sent-used)&65535 or sum(bool(cue) for cue in queue)!=used:
                # Un rafraîchissement peut couper une écriture du 68000.
                assert not unsteady or unsteady[-1]!=t-1,(t,values)
                unsteady.append(t)
    assert total==replaced+sent and used==0 and counts==sent and prev==sent
    print('level;player;impact;item;door;creature;enemy')
    for level,h in sorted(levels.items()):print(level,*(h[i] for i in range(6)),sep=';')
    print("CUES",sorted(histogram.items()))
    print("QUEUE",total,replaced,sent,used,peak,"TRANSIENT",len(unsteady))
    raw=np.fromfile(folder/'play.pcm',dtype='<i2').astype(float)
    if len(raw):
        assert np.any(raw)
        print('PCM',len(raw)//2,int(abs(raw).max()),int((abs(raw)>=32767).sum()),round(float(np.std(raw)),3))
    print("VERIFIED")
if __name__=='__main__':check(Path(sys.argv[1]),Path(sys.argv[2]))
