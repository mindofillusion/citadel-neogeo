"""Contrôles de campagne Citadel 23. Conserver les répétitions de VBL pour le débit."""
from pathlib import Path
from qualify import compare, motion_trace, verify_motion
import sys
from qualify import metrics, read, reference_result, same_file

BASE = Path(__file__).resolve().parents[1] / 'validation'


def trajectory(path, count=21, intervals=None):
    """Retenir la dernière pose de chaque pas, bilan inclus, à cadence indépendante."""
    import hashlib
    import struct
    samples = [{} for _ in range(count)]
    observed = [0]*count
    ended = set()
    with path.open() as f:
        next(f)
        for line in f:
            a = line.split(';', 15)
            if a[4] not in ('2', '3'):
                continue
            n = int(a[5])
            if not 0 <= n < count:
                raise ValueError(f'bad map {n}')
            step = int(a[10])
            pose = tuple(map(int, a[6:9]))
            track = samples[n]
            if n in ended:
                if a[4] != '3' or step != len(track)-1 or pose != track[step]:
                    raise ValueError(f'changed result at level {n+1}')
                continue
            if step not in (len(track)-1, len(track)) or step < 0:
                raise ValueError(f'broken sequence at level {n+1}')
            if a[4] == '3':
                # Le VBL peut tomber entre l’incrément du compteur et le bilan.
                # Accepter les deux lectures du même pas si la pose est identique.
                if step < 1:
                    raise ValueError('invalid result step')
                if step in track and track[step] != pose:
                    raise ValueError('changed pose at exit')
                if track[step-1] != pose:
                    raise ValueError('result moved the camera')
                observed[n] = len(track)-2
                ended.add(n)
            track[step] = pose
    if len(ended) != count:
        raise ValueError('missing final result')
    if intervals is not None:
        intervals.extend(observed)
    rows = []
    for n,track in enumerate(samples,1):
        sha = hashlib.sha256()
        for step,pose in track.items():
            sha.update(struct.pack('>4H',step,*pose))
        rows.append(dict(level=str(n),steps=str(len(track)),sha256_pose=sha.hexdigest()))
    return rows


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
    compare(read(BASE/'ir68-22-aes.csv'), frames)
    verify_motion(read(BASE/'ir68-22-motion.csv'), motion_trace(data/'fullaes/display.frames.csv'), frames)
    candidate = metrics(frames,windows)
    print(candidate[0] + len(frames), 'matching visible views including level starts')
    # Une modification d'image doit être explicitement revue avant de mettre
    # à jour les empreintes, même si le scénario et les cadences concordent.
    for name,rows in [('aes',frames),('windows',windows)]:
        if rows != read(BASE/f'ir68-23-{name}.csv'):
            raise ValueError(f'Citadel 23 reference mismatch in {name}')
    for tag,values in [('18',reference_result(BASE,'ir68-18')[1]),
                       ('21',reference_result(BASE,'ir68-21')[1]),('22',reference_result(BASE,'ir68-22')[1]),
                       ('23',candidate)]:
        n,span,k,m = values
        print(f'{tag}   {n}/{span}   {n*15625/(264*span):.6f} fps   {k}/{m} below 20 ({100*k/m:.5f}%)')


if __name__ == '__main__':
    verify(Path(sys.argv[1]))
