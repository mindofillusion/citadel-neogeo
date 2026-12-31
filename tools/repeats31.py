"""Cross-check overlapping motion windows against completed poses and RGB events."""
from collections import defaultdict
from pathlib import Path
import csv
import sys
from watch31 import records


def verify(pages,run,episodes,output):
    poses=defaultdict(list)
    for r in records(pages):
        n=int(r['level'])
        if len(poses[n])!=int(r['tick']):
            raise ValueError(f'gap in level {n}')
        poses[n].append(tuple(int(r[k]) for k in ('x','y','angle')))
    ranges=list(records(episodes))
    wanted={int(r[k])-offset for r in ranges for k,offset in [('first',1),('last',0)]}
    refresh={}
    changes=defaultdict(set)
    for r in records(run/'display.frames.csv'):
        if int(r['changed']):
            changes[int(r['level'])].add(int(r['tick']))
        t=int(r['refresh'])
        if t in wanted:
            refresh[t]=(int(r['level']),int(r['tick']))
    total=0
    for r in ranges:
        n=int(r['level'])
        left,start=refresh[int(r['first'])-1]
        right,end=refresh[int(r['last'])]
        if (left,right)!=(n,n) or start<1 or end>len(poses[n]):
            raise ValueError(f'wrong bounds {r}')
        # Geometry at k is presented before tick becomes k+1. Use the
        # whole level to classify a tick even at the edge of a window.
        repeated=[k for k in range(start+1,end+1) if k not in changes[n]]
        moving=[k for k in repeated if poses[n][k-1]!=poses[n][k-2]]
        r.update(first_tick=start+1,last_tick=end,repeated=len(repeated),changed_pose=len(moving))
        if moving:
            raise ValueError((n,moving))
        total+=len(repeated)
    with output.open('x') as f:
        w=csv.DictWriter(f, fieldnames=ranges[0],delimiter=';',lineterminator='\n')
        w.writeheader()
        w.writerows(ranges)
    print(len(ranges),'episodes,',total,'repeated ticks, all at the same camera pose')


if __name__=='__main__':
    verify(*map(Path,sys.argv[1:]))
