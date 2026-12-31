#!/usr/bin/env bash
set -euo pipefail
tools=$(cd "$(dirname "$0")" && pwd)
source env.sh
export SER5DIR="$PWD" PYTHONPATH="$IR68_KIT/lab/work/nas25:$IR68_KIT/lab/work/nas24:$PYTHONPATH"
export BIOS_DIR="${BIOS_DIR:-$IR68_KIT/bios}"
d=tmp/ir68_fps
out=$(realpath "$2")
test -s "$d/work07/campaign/run.csv"
test ! -e "$d/clip25" && test ! -e "$d/clip26" && test ! -e "$d/before25.neo" || exit 2
cp "$1" "$d/before25.neo"
unset IR68_REPLAY IR68_TRIALS PYTHONOPTIMIZE
export IR68_REELS=30400-31700 IR68_CONTINUE=JCYC6R3W22DF3F2C29K4 IR68_CHAIN_UNTIL=17 IR68_CHAIN_REPLAY=work07/campaign
for v in 25 26; do
    export IR68_GAME=demo.neo
    extra=()
    if [[ $v == 25 ]]; then IR68_GAME=before25.neo; else extra=(video-memory); fi
    sha=$(awk -v game="Citadel-$v-IR68.neo" '$2==game{print $1}' "$tools/../SHA256SUMS.txt")
    [[ $(sha256sum "$d/$IR68_GAME"|cut -d' ' -f1) == "$sha" ]]
    (cd lab/work/audio29; PYTHONPATH="$PWD:$PYTHONPATH" python3 "$SER5DIR/port/citadel/play.py" aes 16 31730 "clip$v" route campaign display-trace lite "${extra[@]}") > "$d/clip$v.log"
    echo "Captured $v"
done
for name in play.rgb play.pcm run.csv display.frames.csv; do cmp "$d/clip25/$name" "$d/clip26/$name"; done
python3 "$tools/check25.py" "$d" "$d/clip26" "$out/ir68-26-actor.csv"
cmp "$out/ir68-26-actor.csv" "$tools/../validation/ir68-25-actor.csv"
python3 -B "$tools/compare26.py" "$d" "$out"
