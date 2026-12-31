#!/bin/bash
set -euo pipefail
source env.sh
[[ ${IR68_JOBS:-1} =~ ^[1-9][0-9]*$ ]] || { echo "IR68_JOBS doit être positif" >&2; exit 2; }
export PYTHONPATH="$PWD/console:$PWD/port/ir68_codegen:$PYTHONPATH"
date;export SER5DIR="$PWD" IR68_GAME="${1:-demo.neo}" g=port/citadel d=tmp/ir68_fps folder="${2:-controle-liens}"
[[ "$folder" =~ ^[a-zA-Z0-9_-]+$ && ! -e "$d/$folder" ]]
mkdir $d/$folder
function scan_targets {
 local n=$1 k
 for k in aes mvs;do
   (cd lab/work/audio29; PYTHONPATH=$PWD:$PYTHONPATH python3 "$SER5DIR"/$g/survey_check.py "$k" "$folder/$k$n" "$n" links) >$d/$folder/$k$n.log 2>&1 || { tail -12 $d/$folder/$k$n.log;return 1; }
   grep '^LINKS' $d/$folder/$k$n.log || return 1
 done
 diff <(grep '^PIXELS' "$d/$folder/aes$n.log") <(grep '^PIXELS' "$d/$folder/mvs$n.log")
}
export -f scan_targets
seq 0 25|xargs -n1 -P "${IR68_JOBS:-1}" bash -c 'scan_targets "$1"' run
awk '/^LINKS/{n++;a+=$3;b+=$4;c+=$5}END{print n,a,b,c;if(n!=52)exit 1}' $d/$folder/*.log
date;echo VERIFIED
