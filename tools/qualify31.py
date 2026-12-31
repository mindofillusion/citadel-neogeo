"""Validation AES et MVS sur la simulation et la cadence de la 31."""
from qualify import compare, motion_trace, verify_motion, metrics, read, reference_result, same_file
from qualify23 import trajectory, BASE
from pathlib import Path
import sys


def verify(data):
    for name in ('display.csv','display.frames.csv','windows.csv','sequence.csv'):
        if not same_file(data/'fullaes'/name,data/'fullmvs'/name):
            raise ValueError(f'AES / MVS mismatch in {name}')
    baseline = read(BASE/'ir68-22-endpoints.csv')
    previous = read(BASE/'ir68-22-engine.csv')
    for bios in ('aes','mvs'):
        intervals = []
        poses = trajectory(data/f'full{bios}/run.csv',intervals=intervals)
        end = read(data/f'full{bios}.csv')
        for p,q,a,b,n in zip(baseline,poses,previous,end,intervals,strict=True):
            if p != q:
                raise ValueError(f'{bios} camera changed at level {p["level"]}')
            if n != int(b["intervals"]):
                raise ValueError("unexpected number of observed intervals")
            if b['status'] != 'sortie' or any(a[k]!=b[k] for k in ('hp','kills','parts')):
                raise ValueError(f'{bios} gameplay changed at level {a["level"]}')
        print(bios, sum(int(r['steps']) for r in poses), 'matching camera steps across 21 levels')
    frames = read(data/'fullaes/display.csv')
    windows = read(data/'fullaes/windows.csv')
    if len(frames)!=21 or len(windows)!=21:
        raise ValueError('incomplete campaign')
    baseline=read(BASE/'ir68-25-windows.csv')
    for f,w,old in zip(frames,windows,baseline,strict=True):
        if not (w['level']==old['level']==f['level'] and float(f['rgb_fps'])>=20):
            raise ValueError(f'level or pacing mismatch {w}')
    if windows!=read(BASE/'ir68-31-windows.csv'):
        raise ValueError('unexpected changes in display cadence')
    if any(int(row['slow_ticks']) for row in windows):
        raise ValueError('simulated rate below 20')
    from pair31 import compare as compare_states
    out=data/'pair31.csv'
    compare_states(data/'fullaes',data/'fullmvs',out)
    expected=read(BASE/'ir68-31-states.csv')
    for row,ref in zip(read(out),expected,strict=True):
        if any(row[k]!=ref[k] for k in ('level','steps','sha256_state')):
            raise ValueError('state mismatch '+row['level'])
    from pixels31 import load
    import hashlib
    images=load(data/"fullaes")
    for n,ref in enumerate(read(BASE/'ir68-31-pixels.csv'),1):
        if int(ref['level'])!=n or int(ref['samples'])!=len(images[n]) or ref['sha256_final']!=hashlib.sha256(b''.join(b for t,b in images[n])).hexdigest():
            raise ValueError('frame mismatch '+str(n))
    if n!=21:
        raise ValueError('missing levels')
    from motion31 import audit
    audit(data/'fullaes', data/'motion31.csv')
    if not same_file(data/'motion31.csv', BASE/'ir68-31-motion.csv'):
        raise ValueError('changed presentation intervals')
    print('Citadel 31 verified on both BIOSes')

if __name__ == '__main__':
    verify(Path(sys.argv[1]))
