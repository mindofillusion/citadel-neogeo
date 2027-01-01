"""Verify whether any transient HP difference straddles the same update."""
import csv
from pathlib import Path
import sys
from pair31 import tracks


def check(old,new,out):
    differences = []
    for left,right in zip(tracks(old/'run.csv'),tracks(new/'run.csv'),strict=True):
        n,x,xd=left
        m,y,yd=right
        if n!=m or xd!=yd:
            raise ValueError(f'completed state mismatch at level {n}')
        for t in x:
            if x[t]==y[t]:
                continue
            if not t or x[t][:3]+x[t][4:]!=y[t][:3]+y[t][4:]:
                raise ValueError(f'phase mismatch at {n} / {t}')
            h1,h2=x[t][3],y[t][3]
            if sorted([h1,h2])!=sorted([xd[t-1][3],xd[t][3]]):
                raise ValueError(f'intermediate HP value at {n} / {t}')
            differences.append([n,t,xd[t-1][3],h1,h2,xd[t][3],yd[t][3]])
    with out.open('w') as f:
        w=csv.writer(f,delimiter=';',lineterminator='\n')
        w.writerow(['level','step','prior_end','raw31','raw32','end31','end32'])
        w.writerows(differences)
    print(len(differences),'phase offsets, all between previous and current HP')


if __name__=='__main__':
    check(*map(Path,sys.argv[1:]))
