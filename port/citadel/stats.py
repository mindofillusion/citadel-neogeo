"""Intervalles entre présentations 3D. Ne compte ni le chargement ni les menus."""
import sys,statistics
from pathlib import Path
from collections import Counter
def summarize(path):
    rows=[list(map(int,l.split(';'))) for l in (path/'run.csv').read_text().splitlines()[1:]]
    ticks=[]
    for row in rows:
        if row[4]==2 and row[10] and (not ticks or row[10]!=ticks[-1][10]):
            ticks.append(row)
    assert len(ticks)>10,path
    assert all(r[6]<16384 and r[7]<16384 and r[8]<256 for r in ticks)
    if path.name.startswith('a') and path.name[1:].isdigit():
        assert int(path.name[1:])==ticks[0][5],path
    intervals=[(a,b) for a,b in zip(ticks,ticks[1:]) if b[10]==a[10]+1 and all(r[4]==2 for r in rows[a[0]:b[0]+1])]
    span=[b[0]-a[0] for a,b in intervals]
    dist=[max(abs(a[6]-b[6]),abs(a[7]-b[7])) for a,b in intervals]
    fps=15625/264/statistics.mean(span)
    return (path.name,ticks[0][5],len(span),sum(span),round(fps,3),span.count(2),span.count(3),sum(x>=4 for x in span),max(span),max(dist),len({tuple(r[6:9])for r in ticks}),ticks[-1][11],ticks[-1][13],ticks[-1][16])
if __name__=='__main__':
    root=Path(sys.argv[1])
    print("sample;level;intervals;refreshes;fps;two;three;over3;max;max_delta;poses;hp;kills;weapon")
    for r in sorted([summarize(p.parent) for p in root.glob('*/run.csv')],key=lambda t:t[1]):
        print(*r,sep=';')
