"""Compare complete replays, level by level. Keep the two VBlank phases distinct."""
import csv
import hashlib
import itertools
from pathlib import Path
import struct
import sys


def tracks(path):
    def events(f):
        next(f)
        for row in f:
            a = row.split(';',18)
            if a[4] in ('2','3'):
                yield int(a[5])+1, int(a[10]), int(a[9]), tuple(map(int,a[6:9]+a[11:14]))
    with path.open() as f:
        for level,group in itertools.groupby(events(f),key=lambda t:t[0]):
            raw,done = {},{}
            for _,step,phase,value in group:
                raw[step] = done[step] = value
                if phase==0 and step>0:
                    done[step-1]=value
            if sorted(raw)!=list(range(len(raw))) or len(raw)<2:
                raise ValueError(f'broken trace {path}, level {level}')
            yield level,raw,done


def read(folder):
    with (folder/'windows.csv').open() as f:
        return {int(row['level']):row for row in csv.DictReader(f,delimiter=';')}


def compare(old,new,dest):
    a,b=read(old),read(new)
    report=[]
    for left,right in zip(tracks(old/'run.csv'),tracks(new/'run.csv'),strict=True):
        n,raw,states=left
        m,raw2,states2=right
        if n!=m or states.keys()!=states2.keys():
            raise ValueError((n,m,len(states),len(states2)))
        changes=0
        digest=hashlib.sha256()
        for tick,value in states.items():
            other=states2[tick]
            if value!=other:
                raise ValueError(('completed step',n,tick,value,other))
            if raw[tick]!=raw2[tick]:
                u,v=raw[tick],raw2[tick]
                if u[:3]+u[4:]!=v[:3]+v[4:]:
                    raise ValueError(('phase',n,tick,u,v))
                changes+=1
            digest.update(struct.pack('>6H',*value))
        row=dict(level=n,steps=len(states),phase_hp=changes,sha256_state=digest.hexdigest())
        for field in ('span','changes','rgb_fps','moving','slow_moving','min_moving','max_gap'):
            row[field+'_old']=a[n][field]
            row[field+'_new']=b[n][field]
        report.append(row)
    if [v['level'] for v in report]!=list(range(1,22)) or set(a)!=set(b) or len(a)!=21:
        raise ValueError('incomplete campaign')
    with dest.open('w') as f:
        out=csv.DictWriter(f,fieldnames=list(report[0]),delimiter=';',lineterminator='\n')
        out.writeheader()
        out.writerows(report)
    print(sum(r['steps'] for r in report),'matched steps,',sum(r['phase_hp'] for r in report),'phase-boundary HP differences')
    for runs in (a,b):
        total=lambda key:sum(int(r[key]) for r in runs.values())
        print(total('span'),total('changes'),round(total('changes')*15625/(264*total('span')),5),
              total('slow_moving'),total('moving'))
    for n in a:
        if float(b[n]['rgb_fps'])<float(a[n]['rgb_fps']) or int(b[n]['slow_moving'])>int(a[n]['slow_moving']):
            print('review',n,a[n]['rgb_fps'],b[n]['rgb_fps'],a[n]['slow_moving'],b[n]['slow_moving'])


if __name__=='__main__':
    compare(*map(Path,sys.argv[1:]))
