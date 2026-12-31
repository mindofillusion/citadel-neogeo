"""Compare AES/MVS campaign captures. Thresholds use integer arithmetic."""
from pathlib import Path
import argparse
import csv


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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('capture',type=Path,help='directory containing fullaes and fullmvs')
    parser.add_argument('--require-18',action='store_true',help='also enforce the initial 18 motion ratio')
    args=parser.parse_args()
    base=Path(__file__).resolve().parents[1]/'validation'
    previous=read(base/'ir68-19-aes.csv')
    old=metrics(previous,read(base/'ir68-19-windows.csv'))
    data=args.capture
    for name in ('display.csv','display.frames.csv','windows.csv'):
        if (data/'fullaes'/name).read_bytes() != (data/'fullmvs'/name).read_bytes():
            raise ValueError(f'AES / MVS mismatch in {name}')
    now=read(data/'fullaes/display.csv')
    compare(previous,now)
    n,span,k,m = metrics(now,read(data/'fullaes/windows.csv'))
    print(f'{n} changes in {span} refreshes, {n*15625/(264*span):.6f} fps, {k}/{m} slow motion windows')
    if k*old[3]>old[2]*m or span>old[1]:
        raise ValueError('regression against Citadel 19')
    ok = k*511987<=478*m
    print('Initial Citadel 18 regularity target:', 'PASS' if ok else 'FAIL')
    if args.require_18 and not ok:
        raise ValueError('historical motion threshold exceeded')
    print('Verified against Citadel 19')


if __name__=='__main__':
    main()
