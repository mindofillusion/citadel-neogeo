"""Measure changes in the displayed frame separately from simulation steps."""
import csv, subprocess, sys
from pathlib import Path

def trajectory(path,level):
    out={}
    raw={}
    with path.open() as f:
        next(f)
        for row in f:
            a=row.split(';',20)
            if int(a[5])+1==level and a[4] in ('2','3'):
                # End-of-tick pose, HP, ammo and kills, independent of presentation.
                raw[int(a[10])]=out[int(a[10])]=tuple(map(int,a[6:9]+a[11:14]))
                # phase 0 holds the completed view after tick advances. A VBlank
                # can land directly here without sampling phase 2 or 3.
                if a[9]=="0" and int(a[10])>0:
                    out[int(a[10])-1]=tuple(map(int,a[6:9]+a[11:14]))
    assert len(out)>100 and sorted(out)==list(range(len(out)))
    return raw,out

def validate(root,reference,report):
    def measure(folder,level):
        with (folder/'display.frames.csv').open() as f:
            data=subprocess.check_output([root/'pacing','60','20','20'],stdin=f,text=True)
        return next(v for v in csv.DictReader(data.splitlines(),delimiter=';') if int(v['level'])==level)
    rows=[]
    for level in [9,17]:
        old=reference/'level9-28' if level==9 else reference/'clip28'
        new=root/'level9-29' if level==9 else root/'clip29'
        raw_a,a=trajectory(old/'run.csv',level)
        raw_b,b=trajectory(new/'run.csv',level)
        # Keep the raw signal. Accept a different HP sample only if a
        # completed view at the same tick confirms the identical result.
        assert raw_a.keys()==raw_b.keys()==a.keys()==b.keys()
        for k,r in raw_a.items():
            q=raw_b[k]
            if r!=q:
                assert r[:3]+r[4:]==q[:3]+q[4:] and a[k]==b[k],(level,k,r,q)
                print("phase boundary",level,k,r[3],q[3],"complete",a[k][3])
        if a!=b:
            raise ValueError((level,len(a),len(b),[(k,a.get(k),b.get(k)) for k in sorted(a.keys()|b.keys()) if a.get(k)!=b.get(k)][:3]))
        for version,folder in [(28,old),(29,new)]:
            v=measure(folder,level)
            rows.append(dict(version=version,poses=len(a),**v))
        assert rows[-1]['changes']==rows[-2]['changes']
        assert int(rows[-1]['slow_moving'])<=int(rows[-2]['slow_moving'])
        assert float(rows[-1]['rgb_fps'])>=float(rows[-2]['rgb_fps'])
    with report.open('w') as f:
        w=csv.DictWriter(f,fieldnames=rows[0].keys(),delimiter=';',lineterminator='\n')
        w.writeheader()
        w.writerows(rows)
    print(report.read_text())

if __name__=='__main__': validate(*map(Path,sys.argv[1:]))
