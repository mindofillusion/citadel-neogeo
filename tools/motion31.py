"""Audit each complete interval between page changes, without a sliding average."""
import csv
from itertools import groupby
from pathlib import Path
import sys
from pair31 import tracks


def intervals(level, poses, rows):
    # At tick k the previous draw (pose k-1) reaches RGB one refresh
    # after the tick changes. Exclude the last tick, truncated by the
    # exit, and use the first as origin without an inter-pose comparison.
    prev = None
    short = long = motion = still_rgb = still_hold = streak = longest = 0
    for tick, items in groupby(rows, key=lambda a: a[2]):
        batch = list(items)
        if prev is None:
            if tick != 1:
                raise ValueError(('first tick', level, tick))
        else:
            k = prev[0][2]
            t = prev[0][1]
            dt = batch[0][1] - t
            if (tick != k + 1 or dt not in (2, 3) or
                    [v[1] for v in prev] != list(range(t, t+dt))):
                raise ValueError(('incomplete interval', level, k, t, dt))
            short += dt == 2
            long += dt == 3
            streak = streak + 1 if dt == 3 else 0
            longest = max(longest, streak)
            if k > 1:
                changes = [v[6] for v in prev]
                if changes not in ([0]*dt, [0, 1]+[0]*(dt-2)):
                    raise ValueError(('presentation phase', level, k, changes))
                if poses[k-1][:3] != poses[k-2][:3]:
                    motion += 1
                    if not changes[1]:
                        raise ValueError(('motion without RGB change', level, k))
                elif changes[1]:
                    still_rgb += 1
                else:
                    still_hold += 1
        prev = batch
    if not prev or short+long < 2 or prev[0][2] not in poses:
        raise ValueError(('missing data', level))
    return dict(level=level, last_partial=prev[0][2], two=short, three=long,
                max_three=longest, motion_rgb=motion, still_rgb=still_rgb,
                still_hold=still_hold)


def verified_frames(frames, hashes):
    # A level begins with a baseline RGB hash. All subsequent hashes must
    # occur at the same refresh and tick as an actual RGB change.
    previous = None
    for line in frames:
        row = tuple(map(int, line.split(';')))
        n, t, k, _, _, _, changed = row
        if changed not in (0,1) or (n != previous and changed):
            raise ValueError(('invalid change flag', n, t))
        if n != previous or changed:
            item = next(hashes, None)
            if item is None or tuple(map(int,item.split(';',3)[:3])) != (t,n,k):
                raise ValueError(('RGB timestamp', n, t, k))
        previous = n
        yield row
    if next(hashes, None) is not None:
        raise ValueError('extra RGB events')


def audit(folder, out):
    with (folder/'display.frames.csv').open() as f, (folder/'sequence.csv').open() as hashes:
        next(hashes)
        header = next(f).strip()
        if header != 'level;refresh;tick;x;y;angle;changed':
            raise ValueError(header)
        events = verified_frames(f, hashes)
        report = []
        for (n, rows), (level, _, states) in zip(groupby(events, key=lambda r:r[0]),
                                                 tracks(folder/'run.csv'), strict=True):
            if n != level or n != len(report)+1:
                raise ValueError(('level', n, level))
            report.append(intervals(n, states, rows))
    with out.open('w') as f:
        writer = csv.DictWriter(f, fieldnames=report[0].keys(), delimiter=';', lineterminator='\n')
        writer.writeheader()
        writer.writerows(report)
    print({k:sum(r[k] for r in report) for k in ('two','three','motion_rgb','still_rgb','still_hold')},
          'max_three',max(r['max_three'] for r in report))


if __name__ == '__main__':
    audit(*map(Path,sys.argv[1:]))
