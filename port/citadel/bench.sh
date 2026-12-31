#!/bin/bash
# Lancer après build.sh depuis la racine de l'atelier.
set -euo pipefail
source env.sh
[[ ${IR68_JOBS:-1} =~ ^[1-9][0-9]*$ ]] || { echo "IR68_JOBS doit être positif" >&2; exit 2; }
export PATH="$PWD/sysroot/usr/bin:$PATH" PYTHONPATH="$PWD/console:$PWD/port/ir68_codegen:$PYTHONPATH"
export d=tmp/ir68_fps g=port/citadel
export SER5DIR="$PWD"
mkdir -p $d/results/levels
rustc --edition 2021 -O -L $d --extern ir68_fps=$d/libfpspc.rlib --extern ir68_3d=$d/libir68_3dpc.rlib $g/verify.rs -o $d/verify
rustc --edition 2021 -O -L $d --extern ir68_fps=$d/libfpspc.rlib --extern ir68_3d=$d/libir68_3dpc.rlib $g/routes.rs --extern pad68=$d/libpad68pc.rlib -o $d/routes;(cd $d;./routes >routes.log; head -1 routes.log)
cp $d/demo.neo $d/results/cart.neo
export IR68_GAME=results/cart.neo
function replay_citadel {
  local scenario="$4"
  (cd lab/work/audio29; PYTHONPATH=$PWD:$PYTHONPATH python3 "$SER5DIR"/$g/play.py "$@") >"$d/$scenario.log" 2>&1 || { tail -5 "$d/$scenario.log";return 1; }
  grep -E "END|point|play" "$d/$scenario.log"|tail -3
}
export -f replay_citadel
seq 0 25 | xargs -P "${IR68_JOBS:-1}" -I @ bash -c 'replay_citadel aes @ 580 results/levels/a@ trace audit' >$d/results/levels.log
python3 $g/stats.py $d/results/levels >$d/results/levels.csv
$d/verify $d/results/levels/*/verify.bin | tee $d/results/grid.log
replay_citadel aes 0 3200 results/level1 route audit gate
replay_citadel mvs 0 3200 results/mvs1 trace route audit
cmp $d/results/{level1,mvs1}/verify.bin
grep -q 'END .* (3, 0,' $d/results/level1.log
replay_citadel aes 2 5200 results/teleport route audit aim gate
grep -q 'GATE .* 0 3 ' "$d/results/level1.log"
grep -q 'GATE .* 1 3 ' "$d/results/teleport.log"
grep -q 'point 107 ' "$d/results/teleport.log"
replay_citadel aes 10 565 results/map map audit
replay_citadel aes 0 3200 results/next trace route audit chain
$d/verify $d/results/*/verify.bin | tee $d/results/routes.log
$d/verify $d/results/{level1,teleport}/rear.bin | tee $d/results/rear.log
python3 $g/stats.py $d/results >$d/results/details.csv
cat $d/results/details.csv
cmp $d/demo.neo $d/results/cart.neo
python3 $g/pixels.py $d/results/level1 $d/results/teleport >$d/results/pixels.csv
