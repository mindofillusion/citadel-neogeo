#!/bin/bash
# À lancer après build.sh et bench.sh dans une racine d'essai.
set -euo pipefail
source env.sh
[[ ${IR68_JOBS:-1} =~ ^[1-9][0-9]*$ ]] || { echo "IR68_JOBS doit être positif" >&2; exit 2; }
export PATH="$PWD/sysroot/usr/bin:$PATH" PYTHONPATH="$PWD/console:$PWD/port/ir68_codegen:$PYTHONPATH" SER5DIR="$PWD"
d=tmp/ir68_fps
g=port/citadel
name=${1:-practice}
[[ "$name" =~ ^[a-zA-Z0-9_-]+$ && ! -e "$d/$name" ]]
mkdir "$d/$name"
(cd "$d";./routes detours >"$name/route.csv")
export IR68_GAME=demo.neo IR68_TRIAL_FROM=19 IR68_TRIALS=47 IR68_PRIORITY_FROM=19 IR68_SWITCH_FROM=16
export IR68_REELS=1020-1375 IR68_ADVISOR="$name/pilot.so"
unset IR68_CONTINUE IR68_CHAIN_REPLAY IR68_REPLAY IR68_TRIALS_22 IR68_TRIALS_23 IR68_TRIALS_24 IR68_TRIALS_25 IR68_TRIALS_26
rustc --edition 2021 --crate-type cdylib -O -L "$d" --extern ir68_fps="$d/libfpspc.rlib" --extern ir68_3d="$d/libir68_3dpc.rlib" "$g/pilot.rs" -o "$d/$IR68_ADVISOR"
export d g name
function trainer {
 local n=$1 k path
 for k in aes mvs;do
   path=$d/$name/$k$n
   (cd lab/work/audio29; PYTHONPATH=$PWD:$PYTHONPATH python3 "$SER5DIR"/$g/play.py "$k" "$n" 65000 "$name/$k$n" route aim audit gate lite detour bypass guard rescue reacquire diagonal patient brake settle autoarm snap) >"$path.log" 2>&1 || return 1
   grep -Eq "^END [0-9]+ \\(3, $n," "$path.log" || return 1
   "$d/verify" "$path/verify.bin" "$path/rear.bin" >"$path.grid" || return 1
   python3 "$g/timeline.py" "$path" >"$path.csv" || return 1
   tail -1 "$path.csv"
 done
 for f in verify.bin rear.bin play.rgb;do cmp "$d/$name/aes$n/$f" "$d/$name/mvs$n/$f" || return 1;done
 cmp "$d/$name/aes$n.csv" "$d/$name/mvs$n.csv" || return 1
}
export -f trainer
seq 21 25|xargs -P "${IR68_JOBS:-1}" -n1 bash -c 'trainer "$1"' run
echo VERIFIED
