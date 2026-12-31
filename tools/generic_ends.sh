#!/usr/bin/env bash
# Contrôle séparé des fonds des bilans avec la cartouche générique.
set -euo pipefail
export SER5DIR=$(realpath "$1")
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$SER5DIR"
source env.sh
export PYTHONPATH="$IR68_KIT/lab/work/nas25:$IR68_KIT/lab/work/nas24"
export d=tmp/ir68_fps IR68_GAME=ref.neo IR68_CHAIN_REPLAY=work07/campaign
unset IR68_REPLAY IR68_TRIALS PYTHONOPTIMIZE
test -s "$d/ref.neo"
verify_end(){
 local n="$1" code="$2" name="generic-end$1"
 if [[ "$n" = 1 ]];then unset IR68_CONTINUE;else export IR68_CONTINUE="$code";fi
 export IR68_CHAIN_UNTIL="$n"
 test ! -e "$d/$name" || return 2
 (cd lab/work/audio29; PYTHONPATH="$PWD:$PYTHONPATH" python3 "$SER5DIR/port/citadel/play.py" aes "$((n-1))" 120000 "$name" route campaign trace display-trace lite snap stop-after-snap) > "$d/$name.log" 2>&1 || { tail -5 "$d/$name.log";return 2; }
 local file
 file=$(printf 'end%02d.rgb' "$n")
 test -s "$d/$name/$file" || return 3
 (cd "$d/$name";sha256sum "$file")
}
export -f verify_end
xargs -n2 -P3 bash -c 'verify_end "$1" "$2"' capture < "$root/validation/ir68-22-resume.txt"
