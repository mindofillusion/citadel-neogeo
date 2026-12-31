#!/bin/bash
set -euo pipefail
source env.sh
export PATH="$PWD/sysroot/usr/bin:$PATH" PYTHONPATH="$PWD/console:$PWD/port/ir68_codegen:$PYTHONPATH"
export d=tmp/ir68_fps g=port/citadel SER5DIR="$PWD"
# Lancer après bench.sh. Utiliser une seconde racine pour le témoin.
j=tmp/ir68_fps_ref;mkdir -p $j
cp $d/{centers.bin,atlas.bin,plan_uv4.bin,plan_uv5.bin,voices.bin,plan_slots.bin,wall_map.bin,pal.bin,plan_uv4.sha,levels.bin,s1.bin,v1.bin,m1.bin,libir68_3d.rlib,libir68_3dpc.rlib,libpad68.rlib,as68} $j/
sed 's|tmp/ir68_fps|tmp/ir68_fps_ref|g' $g/build.sh >$j/build.sh
IR68_FPS_GENERIC=1 bash $j/build.sh quick >$j/build.log 2>&1 || { tail $j/build.log;exit 1; }
cp $j/demo.neo $d/ref.neo

python3 "$g/pair_core.py" "$d/paircore"
for m in orig optimized;do
 r=ref.neo; if test $m = optimized;then r=results/cart.neo;fi
(cd lab/work/audio29; PYTHONPATH=$SER5DIR/$d/paircore:$PWD:$PYTHONPATH IR68_PAIR_PATH="$SER5DIR/$d/$m/geometry.bin" IR68_GAME=$r python3 "$SER5DIR"/$g/play.py aes 0 4300 $m route fire audit pair-complete) >$d/$m.log 2>&1 || { tail $d/$m.log;exit 1; }
tail -3 $d/$m.log
done

$d/verify $d/orig/verify.bin $d/optimized/verify.bin $d/orig/geometry.bin $d/optimized/geometry.bin
python3 $g/pixels.py $d/orig $d/optimized >$d/results/pair.csv
python3 $g/compare.py $d/orig $d/optimized >$d/results/same.csv
cat $d/results/pair.csv
wc -l $d/results/same.csv
