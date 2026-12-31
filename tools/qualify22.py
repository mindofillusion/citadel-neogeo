"""Contrôles de campagne Citadel 22. Conserver les répétitions de VBL pour le débit."""
from pathlib import Path
import csv
import hashlib
import struct
import sys
from qualify import metrics, read, reference_result, same_file

BASE = Path(__file__).resolve().parents[1] / 'validation'


def trajectory(path):
    # Le dernier relevé de chaque pas contient la pose après déplacement.
    # Aucune dépendance au nombre d'images dont les pixels changent.
    poses = [{} for _ in range(21)]
    with path.open() as f:
        next(f)
        for line in f:
            r = line.split(';', 11)
            if r[4] != '2':
                continue
            level = int(r[5])
            if not 0 <= level < len(poses):
                raise ValueError(f'bad map {level}')
            poses[level][int(r[10])] = tuple(map(int,r[6:9]))
    rows = []
    for level, samples in enumerate(poses,1):
        if not samples or list(samples) != list(range(len(samples))):
            raise ValueError(f'non-contiguous steps at level {level}')
        sha = hashlib.sha256()
        for tick, (x,y,angle) in samples.items():
            sha.update(struct.pack('>4H',tick,x,y,angle))
        rows.append(dict(level=str(level), steps=str(len(samples)), sha256_pose=sha.hexdigest()))
    return rows


def verify(data):
    for name in ('display.csv','display.frames.csv','windows.csv'):
        if not same_file(data/'fullaes'/name,data/'fullmvs'/name):
            raise ValueError(f'AES / MVS mismatch in {name}')
    baseline = read(BASE/'ir68-21-trajectory.csv')
    previous = read(BASE/'ir68-21-engine.csv')
    for bios in ('aes','mvs'):
        poses = trajectory(data/f'full{bios}/run.csv')
        end = read(data/f'full{bios}.csv')
        for p,q,a,b in zip(baseline,poses,previous,end,strict=True):
            if p != q:
                raise ValueError(f'{bios} camera changed at level {p["level"]}')
            if b['status'] != 'sortie' or any(a[k]!=b[k] for k in ('intervals','hp','kills','parts')):
                raise ValueError(f'{bios} gameplay changed at level {a["level"]}')
        print(bios, sum(int(r['steps']) for r in poses), 'matching camera steps across 21 levels')
    frames = read(data/'fullaes/display.csv')
    windows = read(data/'fullaes/windows.csv')
    candidate = metrics(frames,windows)
    # Une modification d'image doit être explicitement revue avant de mettre
    # à jour les empreintes, même si le scénario et les cadences concordent.
    for name,rows in [('aes',frames),('windows',windows)]:
        if rows != read(BASE/f'ir68-22-{name}.csv'):
            raise ValueError(f'Citadel 22 reference mismatch in {name}')
    for tag,values in [('18',reference_result(BASE,'ir68-18')[1]),
                       ('21',reference_result(BASE,'ir68-21')[1]),('22',candidate)]:
        n,span,k,m = values
        print(f'{tag}   {n}/{span}   {n*15625/(264*span):.6f} fps   {k}/{m} below 20 ({100*k/m:.5f}%)')


if __name__ == '__main__':
    verify(Path(sys.argv[1]))
