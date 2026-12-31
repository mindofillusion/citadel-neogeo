"""Compare AES/MVS campaign captures. Thresholds use integer arithmetic."""
from pathlib import Path
import argparse
import csv
import hashlib
import struct


def read(path):
    with path.open(encoding='utf-8-sig') as src:
        rows = list(csv.DictReader(src,delimiter=';'))
    if [int(s['level']) for s in rows] != list(range(1,22)):
        raise ValueError(f'{path} requires 21 ordered levels')
    return rows


def metrics(frames, windows):
    total = slow = moves = updates = 0
    for f,w in zip(frames,windows,strict=True):
        span, changes = int(f['refreshes']),int(f['rgb_changes'])
        if (f['level'],span,changes) != (w['level'],int(w['span']),int(w['changes'])):
            raise ValueError(f'inconsistent traces at level {f["level"]}')
        n, m = int(w['slow_moving']), int(w['moving'])
        if not 0 <= n <= m <= int(w['windows']) == span-59:
            raise ValueError('bad window counts')
        if not 20*264*span <= changes*15625 <= 25*264*span:
            raise ValueError(f'outside rate target at level {f["level"]}')
        slow += n
        moves += m
        updates += changes
        total += span
    if not moves:
        raise ValueError('no movement')
    return updates, total, slow, moves


def compare(reference, candidate):
    for a,b in zip(reference,candidate,strict=True):
        if any(a[k]!=b[k] for k in ('level','rgb_changes','sha256_bgr')):
            raise ValueError(f'level {a["level"]} has a different visible sequence')


def motion_trace(path):
    """Digest every visible view, with the simulation tick and camera position."""
    previous=None
    items=[]
    def finish():
        items.append(dict(level=str(level),views=str(views),sha256_pose=digest.hexdigest()))
    with path.open(encoding='utf-8-sig') as source:
        for record in csv.DictReader(source,delimiter=';'):
            a,b,t,x,y,angle,c=(int(record[key]) for key in
                               ('level','refresh','tick','x','y','angle','changed'))
            first=previous is None or level!=a
            if first:
                if previous is not None:finish()
                if c!=0 or a!=len(items)+1:
                    raise ValueError('bad level start in motion trace')
                level=a
                views=0
                digest=hashlib.sha256()
            elif b!=previous+1 or c not in (0,1):
                raise ValueError(f'broken motion trace at refresh {b}')
            if first or c:
                digest.update(struct.pack('>4H',t,x,y,angle))
                views+=1
            previous=b
    if previous is None:raise ValueError('empty motion trace')
    finish()
    return items


def verify_motion(reference,actual,frames):
    for before,after,frame in zip(reference,actual,frames,strict=True):
        if before!=after or int(after['views'])!=int(frame['rgb_changes'])+1:
            raise ValueError(f'camera or simulation mismatch at level {frame["level"]}')


def reference_result(base, tag):
    frames=read(base/f'{tag}-aes.csv')
    if frames != read(base/f'{tag}-mvs.csv'):
        raise ValueError(f'{tag} reference differs between systems')
    return frames, metrics(frames,read(base/f'{tag}-windows.csv'))


def pacing_target(current,reference):
    _,span,k,m = current
    _,old_span,old_k,old_m = reference
    return span<=old_span and k*old_m<=old_k*m


def same_file(a,b):
    # Compare large captures in chunks, without decoding or trimming newlines.
    with a.open('rb') as left,b.open('rb') as right:
        while True:
            x,y=left.read(1<<20),right.read(1<<20)
            if x!=y:return False
            if not x:return True


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('capture',type=Path,help='directory containing fullaes and fullmvs')
    parser.add_argument('--require-18',action='store_true',help='also enforce the initial 18 motion ratio')
    parser.add_argument('--require-rebuilt-18',action='store_true',help='enforce the stricter rebuilt 18 motion ratio')
    parser.add_argument('--version',choices=('20','21'),default='21')
    args=parser.parse_args()
    base=Path(__file__).resolve().parents[1]/'validation'
    last=int(args.version)-1
    previous,old=reference_result(base,f'ir68-{last}')
    _,rebuilt=reference_result(base,'ir68-18')
    data=args.capture
    for name in ('display.csv','display.frames.csv','windows.csv'):
        if not same_file(data/'fullaes'/name,data/'fullmvs'/name):
            raise ValueError(f'AES / MVS mismatch in {name}')
    now=read(data/'fullaes/display.csv')
    compare(previous,now)
    if args.version=='21':
        verify_motion(read(base/'ir68-20-motion.csv'),motion_trace(data/'fullaes/display.frames.csv'),now)
        print('Matching simulation ticks and camera positions on all visible views')
    n,span,k,m = metrics(now,read(data/'fullaes/windows.csv'))
    print(f'{n} changes in {span} refreshes, {n*15625/(264*span):.6f} fps, {k}/{m} slow motion windows')
    if not pacing_target((n,span,k,m),old):
        raise ValueError(f'regression against Citadel {last}')
    ok = k*511987<=478*m
    print('Initial Citadel 18 regularity target:', 'PASS' if ok else 'FAIL')
    if args.require_18 and not ok:
        raise ValueError('historical motion threshold exceeded')
    strict=k*rebuilt[3]<=rebuilt[2]*m
    print('Rebuilt Citadel 18 regularity target:', 'PASS' if strict else 'FAIL')
    if args.require_rebuilt_18 and not strict:
        raise ValueError('rebuilt 18 motion threshold exceeded')
    print(f'Verified against Citadel {last}')


if __name__=='__main__':
    main()
