"""Relecture des 21 campagnes partielles de la ROM générique depuis les codes de reprise."""
import sys
import csv
import hashlib
from pathlib import Path
from qualify import read


def compare(capture, output):
    root = Path(__file__).resolve().parents[1]
    ref = read(root/'validation/ir68-22-aes.csv')
    end = root/'port/citadel/projected-ends.sha256'
    hashes = {name: sha for sha,name in (r.split() for r in end.read_text().splitlines())}
    assert len(hashes)==21
    results = []
    for n,expected in enumerate(ref,1):
        folder = capture/f'generic-end{n}'
        with (folder/'display.csv').open() as f:
            row, = csv.DictReader(f, delimiter=';')
        name = f'end{n:02d}.rgb'
        final = (folder/name).read_bytes()
        if len(final)!=320*224*3 or hashlib.sha256(final).hexdigest()!=hashes[name]:
            raise ValueError(f'background or HUD mismatch at level {n}')
        if any(row[k]!=expected[k] for k in ('level','rgb_changes','sha256_bgr')):
            raise ValueError(f'display sequence mismatch at level {n}')
        results.append([n,int(row['rgb_changes'])+1,row['refreshes'],expected['refreshes'],
                        row['rgb_fps'],expected['rgb_fps'],row['sha256_bgr'],hashes[name]])
    with output.open('w') as f:
        writer=csv.writer(f, delimiter=';',lineterminator='\n')
        writer.writerow(['level','views','generic_span','optimized_span','generic_fps','optimized_fps','sha256_bgr','sha256_end_rgb'])
        writer.writerows(results)
    print(sum(r[1] for r in results),'views with repeats removed and 21 result screens verified')


if __name__ == '__main__':
    compare(*map(Path,sys.argv[1:]))
