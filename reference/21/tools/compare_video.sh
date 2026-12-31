#!/usr/bin/env bash
# From a fresh campaign-capable build, with Citadel-Replay.zip already extracted.
# Usage: bash tools/compare_video.sh BUILD21 PATH_TO_20.neo OUTPUT_DIRECTORY
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
build=$(realpath "${1:?build directory}")
reference=$(realpath "${2:?reference ROM}")
dest=$(realpath "${3:?output directory}")
export IR68_KIT=$(realpath "${IR68_KIT:?IR68 kit required}")
export SER5DIR="$build" BIOS_DIR="${BIOS_DIR:-$IR68_KIT/bios}"
export PYTHONPATH="$IR68_KIT/lab/work/nas25:$IR68_KIT/lab/work/nas24"
cd "$build"
source env.sh
d=tmp/ir68_fps
test -e "$d/work07/campaign/run.csv"
test ! -e "$d/clip20"
test ! -e "$d/clip21"
export IR68_CONTINUE=JCYC6R3W22DF3F2C29K4 IR68_CHAIN_UNTIL=17 IR68_CHAIN_REPLAY=work07/campaign
unset IR68_REPLAY IR68_TRIALS PYTHONOPTIMIZE
for num in 20 21; do
    if [[ $num = 20 ]]; then
        export IR68_GAME="$reference" IR68_REELS=30830-31430,32750-33350
    else
        export IR68_GAME="$build/$d/demo.neo" IR68_REELS=30815-31415,32700-33300
    fi
    hash=$(awk -v name="Citadel-$num-IR68.neo" '$2==name{print $1}' "$root/SHA256SUMS.txt")
    [[ $(sha256sum "$IR68_GAME" | cut -d' ' -f1) = "$hash" ]]
    (cd lab/work/audio29
     PYTHONPATH=$PWD:$PYTHONPATH python3 "$build/port/citadel/play.py" aes 16 33500 "clip$num" route campaign display-trace lite)
done
python3 "$root/tools/compare_video.py" "$d" "$dest"
