"""Validation AES et MVS sur la simulation et la cadence de la 27."""
from qualify import compare, motion_trace, verify_motion, metrics, read, reference_result, same_file
from qualify23 import trajectory, BASE
from pathlib import Path
import sys


def verify(data):
    for name in ('display.csv','display.frames.csv','windows.csv'):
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
    for row in read(BASE/'ir68-27-pacing.csv'):
        if row['version']!='27': continue
        w=windows[int(row['level'])-1]
        for field in ('changes','span','slow_moving'):
            if row[field]!=w[field]:
                raise ValueError(f'{field} mismatch in level {row["level"]}')
    print('27 gameplay and timing compared. Other visual hashes require review.')

if __name__ == '__main__':
    verify(Path(sys.argv[1]))
