"""Recompute release metrics from per-level files with only the Python standard library."""
from pathlib import Path
from qualify import compare, metrics
import csv
root = Path(__file__).resolve().parents[1] / 'validation'

def read(name):
    with (root/name).open(encoding='utf-8-sig') as file:
        data = list(csv.DictReader(file,delimiter=';'))
    assert [int(r['level']) for r in data] == list(range(1,22)), name
    return data

def total(rows, field):
    return sum(int(r[field]) for r in rows)

def rate(row):
    return int(row['rgb_changes'])*15625/(264*int(row['refreshes']))

for label in ['original18','ir68-18','ir68-19','ir68-20','ir68-21']:
    data = read(label+'-aes.csv')
    assert data == read(label+'-mvs.csv')
    windows = read(label+'-windows.csv')
    assert all(r['rgb_changes'] == w['changes'] for r,w in zip(data,windows))
    if label == 'original18':
        original = data
    elif label == 'ir68-18':
        assert all((a['rgb_changes'],a['sha256_bgr'])==(b['rgb_changes'],b['sha256_bgr'])
                   for a,b in zip(original,data))
    if label == 'ir68-19':
        previous = data
    elif label == 'ir68-20':
        compare(previous, data)
        print('Matching 19 and 20 BGR sequences for all levels.')
        previous = data
    elif label == 'ir68-21':
        compare(previous, data)
        print('Matching 20 and 21 BGR sequences for all levels.')
    metrics(data, windows)
    changes = total(data,'rgb_changes')
    refresh = total(data,'refreshes')
    slow = total(windows,'slow_moving')
    motion = total(windows,'moving')
    print(label, changes, refresh, round(changes*15625/(264*refresh),5),
          round(min(map(rate,data)),3), round(max(map(rate,data)),3),
          slow, motion, f'{100*slow/motion:.4f}%', 'within historical ratio',slow*511987<=478*motion)
    assert all(20 <= rate(row) <= 25 for row in data)
for label in ['ir68-18','ir68-19']:
    rows = read(label+'-states.csv')
    print(label, {key:total(rows,key) for key in ('states','missing_before','missing_after','hp_shifts','grid_pairs')})
    assert rows[-1]['parts'] == '6'
print('Verified summaries only. See docs/Compilation.md for live tests.')
