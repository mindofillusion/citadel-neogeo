"""Intervalles et progression d'une partie à plusieurs niveaux, sans interpoler les vues."""
from collections import Counter, deque
from pathlib import Path
import sys

def summarize(path):
    current=None
    previous=None
    interval=Counter()
    window=deque()
    origin=None
    slowest=None
    result=None
    count=0
    def totals():
        if not interval:return None
        span=sum(k*v for k,v in interval.items())
        views=sum(interval.values())
        return (current+1,result,views,span,round(15625*views/(264*span),3),
                interval[2],interval[3],sum(v for k,v in interval.items() if k>=4),
                max(interval),slowest if slowest is not None else '-',hp,kills,parts)
    with path.open() as f:
        next(f)
        for line in f:
            a=line.split(';')
            mode=int(a[4])
            if mode==1 and current is not None and interval and result=="partiel":
                result="reprise"
            if mode not in (2,3,4):
                previous=None
                window.clear()
                origin=None
                continue
            t=int(a[0])
            level=int(a[5])
            tick=int(a[10])
            if level!=current or mode==2 and result in ('sortie','defaite','reprise'):
                if current is not None and interval:yield totals()
                current=level
                result="partiel"
                previous=None
                interval.clear()
                window.clear()
                origin=None
                slowest=None
                count+=1
            hp=int(a[11])
            kills=int(a[13])
            parts=int(a[43])
            if mode in (3,4):
                result="sortie" if mode==3 else "defaite"
                previous=None
                window.clear()
                origin=None
                continue
            if tick==0:continue
            if origin is None:origin=t
            if previous is None or previous[1]!=tick:window.append(t)
            while window and t-window[0]>=60:window.popleft()
            if t-origin>=59 and (slowest is None or len(window)<slowest):
                slowest=len(window)
            if previous and previous[1]==tick:continue
            if previous is not None:
                assert tick==previous[1]+1,(level,t,tick,previous)
                span=t-previous[0]
                assert span>0
                interval[span]+=1
            previous=t,tick
    if current is not None and interval:yield totals()
    assert count>0

if __name__=="__main__":
    print('level;status;intervals;refreshes;fps;two;three;over3;max;min_views_60_refresh;hp;kills;parts')
    for row in summarize(Path(sys.argv[1])/'run.csv'):print(*row,sep=';')
