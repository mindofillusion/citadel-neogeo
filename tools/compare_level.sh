#!/usr/bin/env bash
# Test de la cartouche, même parcours commandé par pas de jeu.
set -euo pipefail
export SER5DIR=$(realpath "$1")
cd "$SER5DIR"
source env.sh
d=tmp/ir68_fps
export PYTHONPATH="$IR68_KIT/lab/work/nas25:$IR68_KIT/lab/work/nas24"
test -e "$d/ref.neo"
export IR68_CHAIN_REPLAY=work07/campaign IR68_CHAIN_UNTIL=17 IR68_CONTINUE=JCYC6R3W22DF3F2C29K4
unset IR68_REPLAY IR68_TRIALS PYTHONOPTIMIZE
pids=()
for game in ref demo;do
    test ! -e "$d/proof-$game"
    (cd lab/work/audio29
     PYTHONPATH="$PWD:$PYTHONPATH" IR68_GAME="$game.neo" python3 "$SER5DIR/port/citadel/play.py" aes 16 108000 "proof-$game" route campaign trace fingerprint lite stop-on-exit) > "$d/proof-$game.log" 2>&1 &
    pids+=("$!")
done
for pid in "${pids[@]}";do wait "$pid";done
python3 - "$d" <<'PY'
from pathlib import Path
import csv, sys
root=Path(sys.argv[1])
def read(s):
    path=root/('proof-'+s)
    with (path/'run.csv').open() as f:
        last=list(f)[-1].split(';')
        assert last[4]=='3' and last[5]=='16',last[:11]
    with (path/'sequence.csv').open() as f:
        rows=list(csv.DictReader(f,delimiter=';'))
    assert len(rows)==25675 and all(r['level']=='17' for r in rows)
    return rows
a,b=read('ref'),read('demo')
print('views;generic_first;generic_last;optimized_first;optimized_last')
for i,(l,r) in enumerate(zip(a,b,strict=True)):
    assert l['sha256_rgb']==r['sha256_rgb'], (i,l,r)
print(len(a),a[0]['refresh'],a[-1]['refresh'],b[0]['refresh'],b[-1]['refresh'],sep=';')
PY
