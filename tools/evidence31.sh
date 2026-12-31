#!/usr/bin/env bash
# Optional extended checks. Run after regression.sh ... full on the same build.
set -euo pipefail
tool=$(cd "$(dirname "$0")" && pwd)
build=$(realpath "${1:?31 build with completed TNR}")
old=$(realpath "${2:?Citadel-30-IR68.neo}")
cd "$build"
source env.sh
d="$PWD/tmp/ir68_fps"
v="$tool/../validation"
export PYTHONPATH="$IR68_KIT/lab/work/nas25:$IR68_KIT/lab/work/nas24:$PYTHONPATH" SER5DIR="$build"
export GEOSRC="${GEOSRC:-$IR68_KIT/geolith}" BIOS_DIR="${BIOS_DIR:-$IR68_KIT/bios}"
export RUST_TEST_THREADS=1 OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
export IR68_M68K_INCLUDE="$IR68_KIT/tmp/core/m68k" IR68_M68K_CPU="$IR68_KIT/tmp/cpu.o" IR68_M68K_OPS="$IR68_KIT/tmp/bench63/ops.o"
unset PYTHONOPTIMIZE IR68_FPS_GENERIC IR68_WATCH_DIR
test -e "$d/fullmvs/sequence.csv"
test ! -e "$d/previous.neo" && test ! -e "$d/cpuonly.neo"
cmp Citadel-31-IR68.neo "$d/demo.neo"
bash "$tool/isolate31.sh" "$build" "$old" >"$d/control-build.log"
where=$(sed -n 's/^Control directory: //p' "$d/control-build.log")
cp "$where/tmp/ir68_fps/demo.neo" "$d/cpuonly.neo"
cp "$old" "$d/previous.neo"
for file in wall_pixels.bin trim.bin centers.bin wall_map.bin pal.bin detail27.csv;do
    cmp "$d/$file" "$where/tmp/ir68_fps/$file"
done
python3 "$tool/check_billboards31.py" "$d" "$where/tmp/ir68_fps"
bash port/citadel/campaign.sh mvs previous previous.neo
bash port/citadel/campaign.sh mvs cpuonly cpuonly.neo
bash "$tool/watch31.sh" "$build" "$d/watch"
IR68_WATCH_DIR="$d/watch/monitor" bash port/citadel/campaign.sh aes inspected demo.neo
for file in display.csv display.frames.csv sequence.csv run.csv;do
    cmp "$d/inspected/$file" "$d/fullaes/$file"
done
"$d/pacing" 60 20 20 <"$d/previous/display.frames.csv" >"$d/previous/windows.csv"
"$d/pacing" 60 20 20 "$d/episodes.csv" <"$d/inspected/display.frames.csv" >"$d/inspected/windows.csv"
python3 "$tool/motion31.py" "$d/previous" "$d/oldmotion.csv"
cmp "$d/oldmotion.csv" "$v/ir68-30-motion.csv"
python3 "$tool/pair31.py" "$d/previous" "$d/inspected" "$d/states.csv"
python3 "$tool/pixels31.py" "$d/previous" "$d/cpuonly" "$d/inspected" "$d/pixels.csv"
pages="$d/watch/monitor/pages.csv"
python3 "$tool/watch31.py" "$pages" "$d/inspected" "$d/pages.csv"
python3 "$tool/repeats31.py" "$pages" "$d/inspected" "$d/episodes.csv" "$d/repeats.csv"
rustc -O --edition 2021 -L "$d" --extern ir68_fps="$d/libfpspc.rlib" --extern ir68_3d="$d/libir68_3dpc.rlib" "$tool/uv31.rs" -o "$d/uv31"
(cd "$d";./uv31 inspected "$pages" probes.csv >uv.csv)
for key in pixels states pages episodes repeats uv probes;do
    cmp "$d/$key.csv" "$v/ir68-31-$key.csv"
done
echo 'Extended checks passed'
