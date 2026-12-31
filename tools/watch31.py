"""Require one completed back page per step and audit the RGB repetitions."""
import csv
from collections import defaultdict
from pathlib import Path
import sys
from pair31 import tracks


def records(path):
    with path.open() as f:
        yield from csv.DictReader(f, delimiter=';')


def qualify(pages, run, output):
    counts = ('miss','normal','flat2','detail2','flat4','detail4')
    order = defaultdict(list)
    totals = defaultdict(lambda:dict.fromkeys(counts, 0))
    for row in records(pages):
        n = int(row['level'])
        tick = int(row['tick'])
        if tick != len(order[n]) or sum(int(row[k]) for k in counts)!=64:
            raise ValueError(f'page discontinuity {n} / {tick}')
        order[n].append(tuple(int(row[k]) for k in ('x','y','angle')))
        for k in counts:
            totals[n][k] += int(row[k])
    if list(order)!=list(range(1,22)):
        raise ValueError('incomplete page trace')
    output_rows=[]
    for n,raw,states in tracks(run/'run.csv'):
        poses=order[n]
        if len(poses)!=len(states)-1:
            raise ValueError((n,len(poses),len(states)))
        for tick,pose in enumerate(poses):
            if pose!=states[tick][:3]:
                raise ValueError(('pose',n,tick,pose,states[tick]))
        output_rows.append(dict(level=n,pages=len(poses),rays=64*len(poses),**totals[n]))
    if len(output_rows)!=21:
        raise ValueError('incomplete timeline')
    with output.open('x') as f:
        w=csv.DictWriter(f, fieldnames=output_rows[0].keys(),delimiter=';',lineterminator='\n')
        w.writeheader()
        w.writerows(output_rows)
    print({k:sum(r[k] for r in output_rows) for k in output_rows[0] if k!='level'})


if __name__=='__main__':
    qualify(*map(Path,sys.argv[1:]))
