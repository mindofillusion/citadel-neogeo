from pathlib import Path
import math,csv
from statistics import mean
with open('cycles.csv') as f:
    data=[{k:int(v) for k,v in row.items()} for row in csv.DictReader(f,delimiter=';')]
assert len(data)==25728
print(len(data),sum(r['words'] for r in data),sum(r['flags2'] for r in data),sum(r['flags4'] for r in data))
print('Totals',[(k,sum(r[k] for r in data)) for k in ('c31','strict','direct','gated')])
variants=[k for k in data[0] if k not in ('level','tick','x','y','angle','cols2','cols4','flags2','flags4','words','c31')]
groups=[('all',data),('no_zoom',[r for r in data if not r['cols2']+r['cols4']]),('with_zoom',[r for r in data if r['cols2']+r['cols4']]),('with_4x',[r for r in data if r['cols4']]),('2x_full',[r for r in data if r['cols2']==64]),('4x_full',[r for r in data if r['cols4']==64])]
groups.extend((str(n),[r for r in data if r['level']==n]) for n in range(1,22))
with Path('summary.csv').open('w') as stream:
    writer=csv.writer(stream,delimiter=';',lineterminator='\n')
    writer.writerow(['group','candidate','views','mean31','mean','delta','percent','min','p50','p95','p99','max','faster','ties','slower','worst_level','worst_tick','best_level','best_tick'])
    for name,rows in groups:
        if not rows:continue
        ref=mean(r['c31'] for r in rows)
        for k in variants:
            delta=lambda r:r[k]-r['c31']
            v=sorted(map(delta,rows))
            worst=max(rows,key=delta)
            best=min(rows,key=delta)
            line=[name,k,len(rows),round(ref,2),round(ref+mean(v),2),round(mean(v),2),round(mean(v)/ref*100,3),v[0],*[v[math.ceil(q*len(v))-1] for q in [.5,.95,.99]],v[-1],sum(i<0 for i in v),v.count(0),sum(i>0 for i in v),worst['level'],worst['tick'],best['level'],best['tick']]
            writer.writerow(line)
            if name in ('all','with_zoom','with_4x','2x_full','4x_full'): print(*line)
