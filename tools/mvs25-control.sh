#!/usr/bin/env bash
# In the same folder after mvs26.sh. Compare the same BIOS on both runs.
set -euo pipefail
source env.sh
export SER5DIR="$PWD" PYTHONPATH="$IR68_KIT/lab/work/nas25:$IR68_KIT/lab/work/nas24:$PYTHONPATH"
export BIOS_DIR="${BIOS_DIR:-$IR68_KIT/bios}"
d=tmp/ir68_fps
test -s "$d/clip26mvs/play.rgb" && test ! -e "$d/clip25mvs"
unset IR68_REPLAY IR68_TRIALS PYTHONOPTIMIZE
export IR68_GAME=before25.neo IR68_REELS=30400-31700 IR68_CONTINUE=JCYC6R3W22DF3F2C29K4 IR68_CHAIN_UNTIL=17 IR68_CHAIN_REPLAY=work07/campaign
(cd lab/work/audio29; PYTHONPATH="$PWD:$PYTHONPATH" python3 "$SER5DIR/port/citadel/play.py" mvs 16 31730 clip25mvs route campaign display-trace lite) > "$d/clip25mvs.log"
for name in play.rgb play.pcm run.csv display.frames.csv; do cmp "$d/clip25mvs/$name" "$d/clip26mvs/$name"; done
sha256sum "$d"/clip{25,26}mvs/{display.frames.csv,play.rgb,play.pcm,run.csv}
