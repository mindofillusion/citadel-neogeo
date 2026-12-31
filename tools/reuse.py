"""Count UV5 tiles reusable on the same hidden page for a measured route.
Only compare poses observed after the scan. Count each pair once, never
bridge unobserved frames. Tiles behind walls count too.
"""
from pathlib import Path
import numpy as np
import sys
import csv

def table_ids(pose, table):
    x,y,a = pose.astype('i4').T
    uv = table[a]
    u,v = (uv[:,:,0] + x[:,None]) & 255, (uv[:,:,1] + y[:,None]) & 255
    ids = uv[:,:,2] + ((u // 32)*8 + v // 32)
    ids[:,::7] = uv[:,::7,2] + (u[:,::7]//16)*16 + v[:,::7]//16
    return ids

def measure(samples,table):
    ticks = np.asarray(list(samples))
    poses = np.asarray(list(samples.values()))
    total=skip=partial=tiles=columns=0
    for start in range(0,len(ticks),1024):
        ids = ticks[start:start+1024]
        ix = np.searchsorted(ticks,ids-2)
        both = ticks[ix] == ids-2
        old = poses[ix[both]]
        new = poses[start:start+1024][both]
        total += len(old)
        moving = ((old%256)!=(new%256)).any(axis=1)
        skip += np.count_nonzero(~moving)
        eq = table_ids(old[moving],table)==table_ids(new[moving],table)
        partial += np.count_nonzero(eq.any(axis=1))
        tiles += np.count_nonzero(eq)
        columns += np.count_nonzero(eq.reshape(len(eq),20,7).all(axis=2))
    return total,skip,partial,tiles,columns

def main(folder):
    table = np.fromfile(folder/'plan_uv4.bin','>u2').reshape(256,140,2).astype('i4')
    table = np.stack((table[:,:,0]>>8, table[:,:,0]&255,table[:,:,1]),axis=2)
    samples={}
    with (folder/'fullaes/run.csv').open() as f:
        next(f)
        for line in f:
            r=line.split(';',11)
            if r[4]=='2' and r[9] in ('2','3'):
                samples.setdefault(int(r[5])+1,{})[int(r[10])]=tuple(map(int,r[6:9]))
    assert len(samples)==21
    writer=csv.writer(sys.stdout,delimiter=';',lineterminator='\n')
    writer.writerow(['level','observed_pairs','whole_page_reused','partial_candidates','unchanged_pairs_of_tiles','unchanged_columns'])
    for i,poses in samples.items():
        writer.writerow([i,*measure(poses,table)])

if __name__=='__main__':
    main(Path(sys.argv[1]))
