#!/usr/bin/env bash
# Usage: bash tools/regression.sh BUILD_DIRECTORY [Citadel-Replay.zip [full]]
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
build=$(realpath "${1:?Use a fresh build directory}")
kit=$(realpath "${IR68_KIT:?Install IR68 first}")
export IR68_KIT="$kit"
replay=""
if [[ -n ${2:-} ]]; then
    replay=$(realpath "$2")
    digest=$(awk '$2=="Citadel-Replay.zip"{print $1}' "$root/SHA256SUMS.txt")
    [[ $(sha256sum "$replay" | cut -d' ' -f1) = "$digest" ]]
fi
cd "$build"
unset PYTHONOPTIMIZE IR68_FPS_GENERIC IR68_CONTINUE IR68_CHAIN_REPLAY IR68_REPLAY IR68_CHAIN_UNTIL
export RUST_TEST_THREADS=1 IR68_JOBS="${IR68_JOBS:-1}"
export RUSTC_BOOTSTRAP=1 SER5DIR="$PWD" GEOSRC="$kit/geolith" IR68_GAME=demo.neo
export BIOS_DIR="${BIOS_DIR:-$kit/bios}" OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
export IR68_M68K_INCLUDE="$kit/tmp/core/m68k" IR68_M68K_CPU="$kit/tmp/cpu.o" IR68_M68K_OPS="$kit/tmp/bench63/ops.o"
export PATH="$kit/tmp/ir68-as/usr/bin:$PATH" PYTHONPATH="$kit/lab/work/nas25:$kit/lab/work/nas24"
source env.sh
d=tmp/ir68_fps
g=port/citadel
if [[ -f "$build/Citadel-32-IR68.neo" || -f "$build/Citadel-31-IR68.neo" ]]; then
    if [[ -f "$build/Citadel-32-IR68.neo" ]]; then
        cmp "$build/Citadel-32-IR68.neo" "$d/demo.neo"
        rustc --test --edition 2021 -O -L "$d" --extern ir68_fps="$d/libfpspc.rlib" --cfg ir68_paired --cfg ir68_angle_zoom --cfg ir68_coverage --cfg ir68_record_ports port/ir68_fps/tests/coverage32.rs -o "$d/coverage32"
        "$d/coverage32"
    else
        cmp "$build/Citadel-31-IR68.neo" "$d/demo.neo"
    fi
    python3 "$root/tools/check_billboards31.py" "$d"
    python3 "$root/tools/check_relief31.py" "$d"
    cmp "$root/validation/ir68-27-detail.csv" "$d/detail27.csv"
    rustc --edition 2021 -O -L "$d" --extern ir68_fps="$d/libfpspc.rlib" "$root/tools/detail31.rs" -o "$d/detail31"
    (cd "$d";./detail31)
    rustc --test --edition 2021 -O -L "$d" --extern ir68_fps="$d/libfpspc.rlib" "$root/tools/coverage31.rs" -o "$d/coverage31"
    "$d/coverage31"
    for part in tools/grid_audit tests/collect31; do
        target="$d/${part##*/}"
        rustc --test --edition 2021 -O -L "$d" --extern ir68_3d="$d/libir68_3dpc.rlib" --extern ir68_fps="$d/libfpspc.rlib" "port/ir68_fps/$part.rs" -o "$target"
        "$target"
    done
elif [[ -f "$build/Citadel-30-IR68.neo" ]]; then
    cmp "$build/Citadel-30-IR68.neo" "$d/demo.neo"
    python3 "$root/tools/check_billboards.py" "$d"
    python3 "$root/tools/check_relief30.py" "$d"
    cmp "$root/validation/ir68-27-detail.csv" "$d/detail27.csv"
    rustc --edition 2021 -O -L "$d" --extern ir68_fps="$d/libfpspc.rlib" "$root/tools/detail27.rs" -o "$d/detail27"
    (cd "$d";./detail27)
elif [[ -f "$build/Citadel-29-IR68.neo" ]]; then
    cmp "$build/Citadel-29-IR68.neo" "$d/demo.neo"
    python3 "$root/tools/check_billboards.py" "$d"
    python3 "$root/tools/check_relief29.py" "$d"
    cmp "$root/validation/ir68-27-detail.csv" "$d/detail27.csv"
    rustc --edition 2021 -O -L "$d" --extern ir68_fps="$d/libfpspc.rlib" "$root/tools/detail27.rs" -o "$d/detail27"
    (cd "$d";./detail27)
elif [[ -f "$build/Citadel-28-IR68.neo" ]]; then
    cmp "$build/Citadel-28-IR68.neo" "$d/demo.neo"
    python3 "$root/tools/check_billboards.py" "$d"
    python3 "$root/tools/check_relief28.py" "$d"
    cmp "$root/validation/ir68-27-detail.csv" "$d/detail27.csv"
    rustc --edition 2021 -O -L "$d" --extern ir68_fps="$d/libfpspc.rlib" "$root/tools/detail27.rs" -o "$d/detail27"
    (cd "$d";./detail27)
elif [[ -f "$build/Citadel-27-IR68.neo" ]]; then
    cmp "$build/Citadel-27-IR68.neo" "$d/demo.neo"
    python3 "$root/tools/check_billboards.py" "$d"
    python3 "$root/tools/check_relief27.py" "$d"
    cmp "$root/validation/ir68-27-detail.csv" "$d/detail27.csv"
    rustc --edition 2021 -O -L "$d" --extern ir68_fps="$d/libfpspc.rlib" "$root/tools/detail27.rs" -o "$d/detail27"
    (cd "$d";./detail27)
elif [[ -f "$build/Citadel-26-IR68.neo" ]]; then
    cmp "$build/Citadel-26-IR68.neo" "$d/demo.neo"
    python3 "$root/tools/check_billboards.py" "$d"
    python3 "$root/tools/check_relief25.py" "$d"
    cmp "$root/validation/ir68-26-detail.csv" "$d/detail26.csv"
elif [[ -f "$build/Citadel-25-IR68.neo" ]]; then
    cmp "$build/Citadel-25-IR68.neo" "$d/demo.neo"
    python3 "$root/tools/check_billboards.py" "$d"
    python3 "$root/tools/check_relief25.py" "$d"
elif [[ -f "$build/Citadel-24-IR68.neo" ]]; then
    cmp "$build/Citadel-24-IR68.neo" "$d/demo.neo"
    python3 "$root/tools/check_billboards.py" "$d"
    python3 "$root/tools/check_relief24.py" "$d"
elif [[ -f "$build/Citadel-23-IR68.neo" ]]; then
    cmp "$build/Citadel-23-IR68.neo" "$d/demo.neo"
    python3 "$root/tools/check_billboards.py" "$d"
elif [[ -f "$build/Citadel-22-IR68.neo" ]]; then
    cmp "$build/Citadel-22-IR68.neo" "$d/demo.neo"
    python3 "$root/tools/check_billboards.py" "$d"
fi
bash "$g/check_suite.sh"
python3 port/ir68_codegen/test_vram68.py
[[ -n "$replay" ]] || exit 0
test ! -e "$d/chain7b"
unzip -q "$replay" -d "$d"
bash "$g/bench.sh"
bash "$g/compare.sh"
bash "$g/training.sh"
bash "$g/links.sh"
for bios in aes mvs; do
  (
    cd lab/work/audio29
    export PYTHONPATH="$PWD:$PYTHONPATH"
    python3 "$build/$g/code_test.py" "$bios" "codes-$bios" chain7b.log full
    python3 "$build/$g/arm_check.py" "$bios" "arms-$bios"
    if [[ -e "$build/$d/plan_uv4.bin" ]]; then
      python3 "$root/tools/check_planes.py" "$build/$d" "$bios"
    fi
  )
done
bash "$g/replay_options.sh" "$PWD/$d"
[[ ${3:-} == full ]] || exit 0
rustc --edition 2021 -O port/ir68_fps/tools/pacing_csv.rs -o "$d/pacing"
for bios in aes mvs; do
    run="$d/full$bios"
    bash "$g/campaign.sh" "$bios" "full$bios"
    python3 "$g/voice_check.py" "$d" "$run"
    python3 "$g/reticle_check.py" "$run"
    python3 "$g/reticle_pixels.py" "$d" "$run"
    "$d/pacing" 60 20 20 < "$run/display.frames.csv" > "$run/windows.csv"
done
for file in display.csv display.frames.csv windows.csv; do
    cmp "$d/fullaes/$file" "$d/fullmvs/$file"
done
if [[ -f "$build/Citadel-32-IR68.neo" ]]; then
    python3 "$root/tools/test_qualify.py"
    python3 "$root/tools/test_qualify23.py"
    python3 "$root/tools/test_motion31.py"
    python3 "$root/tools/qualify32.py" "$d"
elif [[ -f "$build/Citadel-31-IR68.neo" ]]; then
    python3 "$root/tools/test_qualify.py"
    python3 "$root/tools/test_qualify23.py"
    python3 "$root/tools/test_motion31.py"
    python3 "$root/tools/qualify31.py" "$d"
elif [[ -f "$build/Citadel-30-IR68.neo" ]]; then
    python3 "$root/tools/test_qualify.py"
    python3 "$root/tools/test_qualify23.py"
    python3 "$root/tools/qualify30.py" "$d"
elif [[ -f "$build/Citadel-29-IR68.neo" ]]; then
    python3 "$root/tools/test_qualify.py"
    python3 "$root/tools/test_qualify23.py"
    python3 "$root/tools/qualify29.py" "$d"
elif [[ -f "$build/Citadel-28-IR68.neo" ]]; then
    python3 "$root/tools/test_qualify.py"
    python3 "$root/tools/test_qualify23.py"
    python3 "$root/tools/qualify28.py" "$d"
elif [[ -f "$build/Citadel-27-IR68.neo" ]]; then
    python3 "$root/tools/test_qualify.py"
    python3 "$root/tools/test_qualify23.py"
    python3 "$root/tools/qualify27.py" "$d"
elif [[ -f "$build/Citadel-26-IR68.neo" || -f "$build/Citadel-25-IR68.neo" ]]; then
    python3 "$root/tools/test_qualify.py"
    python3 "$root/tools/test_qualify23.py"
    python3 "$root/tools/qualify25.py" "$d"
elif [[ -f "$build/Citadel-24-IR68.neo" ]]; then
    python3 "$root/tools/test_qualify.py"
    python3 "$root/tools/test_qualify23.py"
    python3 "$root/tools/qualify24.py" "$d"
elif [[ -f "$build/Citadel-23-IR68.neo" ]]; then
    python3 "$root/tools/test_qualify.py"
    python3 "$root/tools/test_qualify23.py"
    python3 "$root/tools/qualify23.py" "$d"
elif [[ -f "$build/Citadel-22-IR68.neo" ]]; then
    python3 "$root/tools/test_qualify.py"
    python3 "$root/tools/qualify22.py" "$d"
elif [[ -f "$d/plan_uv5.bin" ]]; then
    python3 "$root/tools/test_qualify.py"
    args=(--version 20)
    if [[ -f "$build/Citadel-21-IR68.neo" ]]; then
        cmp "$build/Citadel-21-IR68.neo" "$d/demo.neo"
        args=(--version 21 --require-18 --require-rebuilt-18)
    fi
    python3 "$root/tools/qualify.py" "$d" "${args[@]}"
fi
echo VERIFIED
