#!/usr/bin/env bash
# Run in a new Citadel 30 build. Arguments: release 25, release 29, output.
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
test ! -e "$d/clip29" && test ! -e "$d/clip30" && test ! -e "$d/work07" || exit 2
(cd "$prev";grep -F '  Citadel-Replay.zip' "$tools/../SHA256SUMS.txt"|sha256sum -c -)
(cd "$base";grep -F '  Citadel-29-IR68.neo' "$tools/../SHA256SUMS.txt"|sha256sum -c -)
grep -F '  Citadel-30-IR68.neo' "$tools/../SHA256SUMS.txt"|sha256sum -c -
cmp Citadel-30-IR68.neo "$d/demo.neo"
cp "$base/Citadel-29-IR68.neo" "$d/before29.neo"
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
for v in 29 30;do
    rom=demo.neo
    if [[ $v == 29 ]];then rom=before29.neo;fi
    dir="$d/level9-$v"
    IR68_REELS=2920-3400,7650-8200 run "$rom" 9 aes 12000 "level9-$v" video-memory snap stop-after-snap
    grep -Fxq '[(2920, 3400), (7650, 8200)]' "$dir/clips.txt"
    test "$(stat -c %s "$dir/play.rgb")" -eq $((1030*224*320*3))
    mkdir "$d/zoom$v" "$d/run$v"
    head -c $((480*224*320*3)) "$dir/play.rgb" >"$d/zoom$v/play.rgb"
    tail -c $((550*224*320*3)) "$dir/play.rgb" >"$d/run$v/play.rgb"
    echo '[(2920, 3400)]' >"$d/zoom$v/clips.txt"
    echo '[(7650, 8200)]' >"$d/run$v/clips.txt"
    for part in zoom run;do cp "$dir/display.frames.csv" "$d/$part$v/";done
done
run demo.neo 9 mvs 12000 mvs9-30 trace snap stop-after-snap
for f in display.frames.csv end09.rgb;do cmp "$d/level9-30/$f" "$d/mvs9-30/$f";done
IR68_REELS=30000-31700 run before29.neo 17 aes 81000 clip29 video-memory snap stop-after-snap
IR68_REELS=30000-31700 run demo.neo 17 aes 81000 clip30 video-memory snap stop-after-snap
python3 "$tools/validate30.py" "$d" "$d" "$out/ir68-30-pacing.csv"
python3 "$tools/check30.py" "$d" "$d/clip30" "$out/ir68-30-actor.csv"
for name in pacing actor;do cmp "$tools/../validation/ir68-30-$name.csv" "$out/ir68-30-$name.csv";done
python3 "$tools/compare30.py" "$d" "$out"
