"""Audit indépendant. Comparer les vraies images consécutives du cœur, avant H.264."""
import sys
import numpy as np
from pathlib import Path
from stats import summarize
print("case;start;end;fps_engine;fps_changed;changes;min_refreshes;adjacent;audio_peak")
for arg in sys.argv[1:]:
 p=Path(arg)
 t=[list(map(int,l.split(';'))) for l in (p/'run.csv').read_text().splitlines()[1:]]
 start=next(row[0] for row in t if row[4]==2 and row[10]==1)
 end=max(row[0] for row in t if row[4]==2)
 pixels=np.memmap(p/'play.rgb','u1','r').reshape(-1,224,320,3)
 pcm=np.memmap(p/'play.pcm','<i2','r')
 assert len(t)==len(pixels) and len(pcm)>0
 changes=[i for i in range(start+1,end+1) if not np.array_equal(pixels[i],pixels[i-1])]
 ds=np.diff(changes)
 assert len(ds)>0
 print(p.name,start,end,summarize(p)[4],round(len(changes)*15625/264/(end-start),3),len(changes),min(ds),sum(ds==1),int(max(int(pcm.max()),-int(pcm.min()))),sep=';')
