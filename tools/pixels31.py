"""Audit RGB for each level. Keep the order of frames, including repeated ticks."""
import csv
import hashlib
from pathlib import Path
import sys


def load(path):
    tracks = {i: [] for i in range(1, 22)}
    last = -1
    with (path / 'sequence.csv').open() as f:
        for record in csv.DictReader(f, delimiter=';'):
            n, tick, vbl = map(int, (record['level'], record['tick'], record['refresh']))
            image = bytes.fromhex(record['sha256_rgb'])
            if len(image) != 32 or vbl <= last:
                raise ValueError(f'bad fingerprint at {vbl}')
            tracks[n].append((tick, image))
            last = vbl
    with (path / 'display.csv').open() as f:
        rows = list(csv.DictReader(f, delimiter=';'))
    if len(rows) != len(tracks):
        raise ValueError('incomplete campaign')
    for n, row in enumerate(rows, 1):
        if int(row['level']) != n or len(tracks[n]) != int(row['rgb_changes']) + 1:
            raise ValueError((n, len(tracks[n]), row))
    return tracks


def audit(old, control, new, output):
    a, b, c = map(load, (old, control, new))
    rows = []
    for n in a:
        x, y, z = (s[n] for s in (a, b, c))
        def images(track):
            return [item[1] for item in track]
        def digest(track):
            return hashlib.sha256(b''.join(images(track))).hexdigest()
        if images(x) != images(y):
            raise ValueError(('CPU changed pixels', n, len(x), len(y),
                              [i for i,(l,r) in enumerate(zip(x,y)) if l[1]!=r[1]][:10]))
        changed = sum(l[1] != r[1] for l,r in zip(x,z,strict=True))
        rows.append(dict(level=n, samples=len(x), cpu_changes=0, atlas_changes=changed,
                         cpu_tick_offsets=sum(l[0]!=r[0] for l,r in zip(x,y)),
                         final_tick_offsets=sum(l[0]!=r[0] for l,r in zip(x,z)),
                         sha256_old=digest(x), sha256_cpu=digest(y), sha256_final=digest(z)))
    with output.open('w') as f:
        w=csv.DictWriter(f, fieldnames=rows[0], delimiter=';', lineterminator='\n')
        w.writeheader()
        w.writerows(rows)
    print({k:sum(r[k] for r in rows) for k in ('samples','cpu_changes','atlas_changes','cpu_tick_offsets','final_tick_offsets')})


if __name__ == '__main__':
    audit(*map(Path,sys.argv[1:]))
