#!/usr/bin/env bash
# After capture26.sh in same build directory
set -euo pipefail
source env.sh
export SER5DIR="$PWD" PYTHONPATH="$IR68_KIT/lab/work/nas25:$IR68_KIT/lab/work/nas24:$PYTHONPATH"
export BIOS_DIR="${BIOS_DIR:-$IR68_KIT/bios}"
d=tmp/ir68_fps
test -s "$d/clip26/play.rgb" && test ! -e "$d/clip26mvs"
unset IR68_REPLAY IR68_TRIALS PYTHONOPTIMIZE
export IR68_GAME=demo.neo IR68_REELS=30400-31700 IR68_CONTINUE=JCYC6R3W22DF3F2C29K4 IR68_CHAIN_UNTIL=17 IR68_CHAIN_REPLAY=work07/campaign
(cd lab/work/audio29; PYTHONPATH="$PWD:$PYTHONPATH" python3 "$SER5DIR/port/citadel/play.py" mvs 16 31730 clip26mvs route campaign display-trace lite) > "$d/clip26mvs.log"
cmp "$d/clip26/display.frames.csv" "$d/clip26mvs/display.frames.csv"
cmp "$d/clip26/play.rgb" "$d/clip26mvs/play.rgb"
sha256sum "$d"/clip26{,mvs}/{display.frames.csv,play.rgb,play.pcm}
