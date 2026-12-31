#!/usr/bin/env bash
# Run in a new Citadel 31 build. Arguments: release 25, release 30, output.
set -euo pipefail
tools=$(cd "$(dirname "$0")" && pwd)
source env.sh
export SER5DIR="$PWD" PYTHONPATH="$IR68_KIT/lab/work/nas25:$IR68_KIT/lab/work/nas24:$PYTHONPATH"
export BIOS_DIR="${BIOS_DIR:-$IR68_KIT/bios}"
prev=$(realpath "$1")
base=$(realpath "$2")
mkdir -p "$3"
out=$(realpath "$3")
d=tmp/ir68_fps
unset IR68_REPLAY IR68_TRIALS PYTHONOPTIMIZE IR68_REELS
test ! -e "$d/before30-9" && test ! -e "$d/lean-9" && test ! -e "$d/work07" || exit 2
(cd "$prev";grep -F '  Citadel-Replay.zip' "$tools/../SHA256SUMS.txt"|sha256sum -c -)
(cd "$base";grep -F '  Citadel-30-IR68.neo' "$tools/../SHA256SUMS.txt"|sha256sum -c -)
grep -F '  Citadel-31-IR68.neo' "$tools/../SHA256SUMS.txt"|sha256sum -c -
cmp Citadel-31-IR68.neo "$d/demo.neo"
cp "$base/Citadel-30-IR68.neo" "$d/before30.neo"
unzip -q "$prev/Citadel-Replay.zip" -d "$d"
rustc -O --edition 2021 port/ir68_fps/tools/pacing_csv.rs -o "$d/pacing"
export IR68_CHAIN_REPLAY=work07/campaign
run(){
    local rom="$1" n="$2" bios="$3" length="$4" name="$5"
    shift 5
    export IR68_GAME="$rom" IR68_CHAIN_UNTIL="$n"
    export IR68_CONTINUE=$(awk -v n="$n" '$1==n{print $2}' "$tools/../validation/ir68-22-resume.txt")
    (cd lab/work/audio29; PYTHONPATH="$PWD:$PYTHONPATH" python3 "$SER5DIR/port/citadel/play.py" "$bios" "$((n-1))" "$length" "$name" route campaign display-trace lite "$@") > "$d/$name.log"
}
# Collect both film excerpts during the timing runs.
# Each cartridge runs independently, always on one emulator at a time.
for name in before30 lean;do
    rom=demo.neo
    if [[ $name == before30 ]];then rom=before30.neo;fi
    IR68_REELS=2920-3400,7650-8200 run "$rom" 9 aes 12000 "$name-9" video-memory snap stop-after-snap
    IR68_REELS=30000-31700,55200-56900 run "$rom" 17 aes 79000 "$name-17" video-memory snap stop-after-snap
    IR68_REELS=12200-13800 run "$rom" 18 aes 14500 "$name-18" video-memory
done
python3 "$tools/check31.py" "$d" "$d/lean-17" "$out/ir68-31-actor.csv"
cmp "$out/ir68-31-actor.csv" "$tools/../validation/ir68-31-actor.csv"
python3 "$tools/compare31.py" "$d" "$out"
cmp "$out/Comparatif-30-31.json" "$tools/../validation/Comparatif-30-31.json"
