#!/usr/bin/env bash
# Optional extended checks. Run after regression.sh ... full on the same build.
set -euo pipefail
tool=$(cd "$(dirname "$0")" && pwd)
build=$(realpath "${1:?32 build with completed TNR}")
old=$(realpath "${2:?31 build directory}")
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
cmp Citadel-32-IR68.neo "$d/demo.neo"
(cd "$old";grep -F '  Citadel-31-IR68.neo' "$tool/../SHA256SUMS.txt"|sha256sum -c -)
bash "$tool/isolate32.sh" "$build" "$d/controls" >"$d/control-build.log"
cp "$d/controls/strict/tmp/ir68_fps/demo.neo" "$d/cpuonly.neo"
cp "$old/Citadel-31-IR68.neo" "$d/previous.neo"
cmp -i $((4096+1048576)) "$d/previous.neo" "$d/demo.neo"
bash port/citadel/campaign.sh aes previous previous.neo
bash port/citadel/campaign.sh aes cpuonly cpuonly.neo
bash "$tool/watch31.sh" "$build" "$d/watch" gated
IR68_WATCH_DIR="$d/watch/monitor" bash port/citadel/campaign.sh aes inspected demo.neo
for file in display.csv display.frames.csv sequence.csv run.csv;do
    cmp "$d/inspected/$file" "$d/fullaes/$file"
done
"$d/pacing" 60 20 20 <"$d/previous/display.frames.csv" >"$d/previous/windows.csv"
"$d/pacing" 60 20 20 "$d/episodes.csv" <"$d/inspected/display.frames.csv" >"$d/inspected/windows.csv"
python3 "$tool/motion31.py" "$d/previous" "$d/oldmotion.csv"
cmp "$d/oldmotion.csv" "$v/ir68-31-motion.csv"
python3 "$tool/pair31.py" "$d/previous" "$d/inspected" "$d/states.csv"
python3 "$tool/phase32.py" "$d/previous" "$d/inspected" "$d/hp.csv"
python3 "$tool/pixels32.py" "$d/previous" "$d/cpuonly" "$d/inspected" "$d/pixels.csv"
pages="$d/watch/monitor/pages.csv"
python3 "$tool/watch31.py" "$pages" "$d/inspected" "$d/pages.csv"
python3 "$tool/repeats31.py" "$pages" "$d/inspected" "$d/episodes.csv" "$d/repeats.csv"
rustc --cfg ir68_coverage -O --edition 2021 -L "$d" --extern ir68_fps="$d/libfpspc.rlib" --extern ir68_3d="$d/libir68_3dpc.rlib" "$tool/uv31.rs" -o "$d/uv31"
(cd "$d";./uv31 previous "$pages" probes.csv >uv.csv)
for key in hp pixels states pages episodes repeats uv probes;do
    cmp "$d/$key.csv" "$v/ir68-32-$key.csv"
done
export PYTHONPATH="$build/console:$build/port/ir68_codegen:$PYTHONPATH"
# Use C31 as the fixed sampling clock. Camera poses match across runs,
# but the set of ticks reached in phase 3 can vary with CPU timing.
cd "$d"
python3 "$tool/bench32.py" "$old/tmp/ir68_fps" controls/{strict,direct}/tmp/ir68_fps . previous "$pages" cycles.csv
python3 "$tool/cycles32.py"
cmp summary.csv "$v/ir68-32-cycles.csv"
echo 'Extended checks passed'
