"""Align by simulation step. Preserve the baseline image before the first change."""
import csv
import hashlib
from pathlib import Path
import sys
from pixels31 import load


def audit(old, cpu, new, output):
    a,b,c = map(load, (old,cpu,new))
    rows = []
    def digest(track):
        return hashlib.sha256(b''.join(rgb for tick,rgb in track)).hexdigest()
    def keyed(track):
        if not track or track[0][0]!=1:
            raise ValueError('missing initial frame')
        by_tick = {0:track[0][1], **dict(track[1:])}
        if len(by_tick)!=len(track):
            raise ValueError('multiple changes in one step')
        return by_tick
    for n in a:
        if a[n]!=b[n]:
            raise ValueError(('CPU control changed a step or an image',n))
        x,y = keyed(a[n]),keyed(c[n])
        rows.append(dict(level=n, samples_old=len(x), samples=len(y), cpu_changes=0,
                         common=len(x.keys() & y.keys()), old_only=len(x.keys()-y.keys()),
                         new_only=len(y.keys()-x.keys()),
                         coverage_changes=sum(x[k]!=y[k] for k in x.keys()&y.keys()),
                         sha256_old=digest(a[n]), sha256_cpu=digest(b[n]), sha256_final=digest(c[n])))
    with output.open('w') as f:
        w=csv.DictWriter(f, fieldnames=rows[0], delimiter=';', lineterminator='\n')
        w.writeheader()
        w.writerows(rows)
    print({k:sum(r[k] for r in rows) for k in list(rows[0])[1:-3]})


if __name__ == '__main__':
    audit(*map(Path,sys.argv[1:]))
