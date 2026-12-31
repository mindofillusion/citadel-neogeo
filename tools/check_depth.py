"""TNR visuel du niveau 17 sur sorties brutes Geo-Lith, avant encodage vidéo."""
import ast
import csv
from pathlib import Path
import sys
import numpy as np


def probe(path):
    spans = ast.literal_eval((path/'clips.txt').read_text())
    start,end = spans[1]
    offset = spans[0][1] - spans[0][0]
    rgb = np.memmap(path/'play.rgb',dtype='u1',mode='r').reshape(-1,224,320,3)
    result = {}
    with (path/'display.frames.csv').open() as f:
        for row in csv.DictReader(f, delimiter=';'):
            refresh, tick = int(row['refresh']), int(row['tick'])
            if not (start <= refresh < end and row['changed']=='1'):
                continue
            # Région de mesure fixe sous le réticule et au-dessus du radar.
            r,g,b = rgb[offset+refresh-start,115:170,128:192].transpose(2,0,1)
            mask = (r>190) & (g<180) & (b<70)
            pose = tuple(int(row[k]) for k in ('x','y','angle'))
            result[tick] = pose, mask.any(axis=0).sum(), mask.sum(), mask.tobytes()
    return result


def compare(root):
    a,b = (probe(root/f'clip{v}') for v in (22,23))
    print('tick;x;y;angle;columns22;columns23;pixels22;pixels23')
    for start in (12194,12210,12226):
        steps = range(start,start+9)
        for t in steps:
            assert a[t][0] == b[t][0] and b[t][0][2]==192
            print(t,*a[t][0],a[t][1],b[t][1],a[t][2],b[t][2],sep=';')
        assert all(a[t][3]==b[t][3] for t in steps)
        assert len({b[t][3] for t in steps})>=7
        widths = [b[t][1] for t in steps]
        assert widths == sorted(widths) and widths[-1] > 1.5*widths[0]
        assert b[start+9][1] < widths[-1]


if __name__ == '__main__':
    compare(Path(sys.argv[1]))
