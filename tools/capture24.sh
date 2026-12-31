#!/usr/bin/env bash
# Run in a clean 24 build with the replay installed. Argument 1 = verified v23 ROM.
set -euo pipefail
tools=$(cd "$(dirname "$0")" && pwd)
source env.sh
export SER5DIR="$PWD" PYTHONPATH="$IR68_KIT/lab/work/nas25:$IR68_KIT/lab/work/nas24"
export BIOS_DIR="${BIOS_DIR:-$IR68_KIT/bios}"
d=tmp/ir68_fps
test -s "$d/work07/campaign/run.csv"
test ! -e "$d/clip23" && test ! -e "$d/clip24" || exit 2
test ! -e "$d/before23.neo"
cp "$1" "$d/before23.neo"
out=$(realpath "${2:-$d}")
unset IR68_REPLAY IR68_TRIALS PYTHONOPTIMIZE
export IR68_REELS=30400-31700 IR68_CONTINUE=JCYC6R3W22DF3F2C29K4 IR68_CHAIN_UNTIL=17 IR68_CHAIN_REPLAY=work07/campaign
for v in 23 24; do
    export IR68_GAME=demo.neo
    extra=()
    if [[ $v == 23 ]]; then IR68_GAME=before23.neo; else extra=(video-memory); fi
    sha=$(awk -v game="Citadel-$v-IR68.neo" '$2==game{print $1}' "$tools/../SHA256SUMS.txt")
    [[ $(sha256sum "$d/$IR68_GAME"|cut -d' ' -f1) == "$sha" ]]
    (cd lab/work/audio29; PYTHONPATH="$PWD:$PYTHONPATH" python3 "$SER5DIR/port/citadel/play.py" aes 16 31730 "clip$v" route campaign display-trace lite "${extra[@]}") > "$d/clip$v.log"
done
python3 "$tools/check24.py" "$d" "$d/clip24" "$out/ir68-24-actor.csv"
cmp "$out/ir68-24-actor.csv" "$tools/../validation/ir68-24-actor.csv"
(cd "$d" && python3 "$tools/compare24.py" clip23 clip24 "$out")
