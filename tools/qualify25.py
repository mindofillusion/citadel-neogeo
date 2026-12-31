"""Validation AES et MVS sur la référence visuelle propre à la 25."""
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
    compare(read(BASE/'ir68-25-aes.csv'), frames)
    verify_motion(read(BASE/'ir68-25-motion.csv'), motion_trace(data/'fullaes/display.frames.csv'), frames)
    candidate = metrics(frames,windows)
    print(candidate[0] + len(frames), 'matching visible views including level starts')
    # Une modification d'image doit être explicitement revue avant de mettre
    # à jour les empreintes, même si le scénario et les cadences concordent.
    for name,rows in [('aes',frames),('windows',windows)]:
        if rows != read(BASE/f'ir68-25-{name}.csv'):
            raise ValueError(f'Citadel 25 reference mismatch in {name}')
    for tag,values in [('18',reference_result(BASE,'ir68-18')[1]),
                       ('21',reference_result(BASE,'ir68-21')[1]),('22',reference_result(BASE,'ir68-22')[1]),
                       ('23',reference_result(BASE,'ir68-23')[1]),('24',reference_result(BASE,'ir68-24')[1]),('25',candidate)]:
        n,span,k,m = values
        print(f'{tag}   {n}/{span}   {n*15625/(264*span):.6f} fps   {k}/{m} below 20 ({100*k/m:.5f}%)')


if __name__ == '__main__':
    verify(Path(sys.argv[1]))
