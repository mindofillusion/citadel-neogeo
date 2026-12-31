#!/usr/bin/env bash
# Run in a new Citadel 29 build. Arguments: release 25, release 28, output.
set -euo pipefail
tools=$(cd "$(dirname "$0")" && pwd)
source env.sh
export SER5DIR="$PWD" PYTHONPATH="$IR68_KIT/lab/work/nas25:$IR68_KIT/lab/work/nas24:$PYTHONPATH"
export BIOS_DIR="${BIOS_DIR:-$IR68_KIT/bios}"
prev=$(realpath "$1")
base=$(realpath "$2")
out=$(realpath "$3")
d=tmp/ir68_fps
unset IR68_REPLAY IR68_TRIALS PYTHONOPTIMIZE IR68_REELS
test ! -e "$d/clip28" && test ! -e "$d/clip29" && test ! -e "$d/work07" || exit 2
(cd "$prev";grep -F '  Citadel-Replay.zip' "$tools/../SHA256SUMS.txt"|sha256sum -c -)
(cd "$base";grep -F '  Citadel-28-IR68.neo' "$tools/../SHA256SUMS.txt"|sha256sum -c -)
grep -F '  Citadel-29-IR68.neo' "$tools/../SHA256SUMS.txt"|sha256sum -c -
cmp Citadel-29-IR68.neo "$d/demo.neo"
cp "$base/Citadel-28-IR68.neo" "$d/before28.neo"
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
run before28.neo 9 aes 12000 level9-28 trace snap stop-after-snap
run demo.neo 9 aes 81000 level9-29 trace snap stop-after-snap
run demo.neo 9 mvs 12000 mvs9-29 trace snap stop-after-snap
for f in display.frames.csv end09.rgb;do cmp "$d/level9-29/$f" "$d/mvs9-29/$f";done
IR68_REELS=30000-31700 run before28.neo 17 aes 81000 clip28 video-memory snap stop-after-snap
IR68_REELS=30000-31700 run demo.neo 17 aes 81000 clip29 video-memory snap stop-after-snap
python3 "$tools/validate29.py" "$d" "$d" "$out/ir68-29-pacing.csv"
python3 "$tools/check29.py" "$d" "$d/clip29" "$out/ir68-29-actor.csv"
for name in pacing actor;do cmp "$tools/../validation/ir68-29-$name.csv" "$out/ir68-29-$name.csv";done
IR68_REELS=2920-3400 run before28.neo 9 aes 3420 zoom28 video-memory
IR68_REELS=2920-3400 run demo.neo 9 aes 3420 zoom29 video-memory
python3 "$tools/compare29.py" "$d" "$out"
