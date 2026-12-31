"""Build a standalone pacing explorer with no external assets."""
from pathlib import Path
import numpy as np
import csv, json,sys
def collect(folder):
    f=np.loadtxt(folder/'display.frames.csv',dtype=np.int32,delimiter=';',skiprows=1)
    groups=np.split(f,np.flatnonzero(np.diff(f[:,0])!=0)+1)
    assert len(groups)==21
    def win(a):
        s=np.r_[0,np.cumsum(a)]
        return s[60:]-s[:-60]
    data=[]
    for i,group in enumerate(groups,1):
        assert group[0,0]==i
        moving=win(np.any(np.diff(group[:,3:6],axis=0)!=0,axis=1))>=20
        changes=win(group[1:,6])
        assert group[0,6]==0 and np.all(np.diff(group[:,1])==1)
        hist=np.bincount(changes[moving],minlength=61)
        data.append([len(group)-1,int(group[:,6].sum()),hist.tolist()])
    return data
data=[collect(Path(p)) for p in sys.argv[1:7]]
assert len(data)==6
for k in range(6):
    print(k,sum(sum(row[2][:21]) for row in data[k]))
template=Path(__file__).with_name('dashboard23.html').read_text()
Path(sys.argv[7]).write_text(template.replace('DATA_HERE',json.dumps(data,separators=(',',':'))))
