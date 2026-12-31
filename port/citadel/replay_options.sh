#!/bin/bash
# Après bench.sh. Argument = dossier contenant les mesures de Citadel 17.
set -euo pipefail
source env.sh
[[ ${IR68_JOBS:-1} =~ ^[1-9][0-9]*$ ]] || { echo "IR68_JOBS doit être positif" >&2; exit 2; }
export PATH="$PWD/sysroot/usr/bin:$PATH" PYTHONPATH="$PWD/console:$PWD/port/ir68_codegen:$PYTHONPATH" SER5DIR="$PWD"
d=tmp/ir68_fps;g=port/citadel
export d g IR68_GAME=demo.neo
test ! -e "$d/controle17"
mkdir "$d/controle17"
unzip -qo "$1/entrainement.zip" 'practice/*/run.csv' -d "$d/controle17"
unzip -qo "$1/reprises.zip" 'walkdual17*/run.csv' -d "$d/controle17"
function test_parcours {
 local n=$1 k mode ref opt end
 for k in aes mvs;do
   mode=training-replay;ref="practice/$k$n";opt="";end=$((n+1))
   unset IR68_CONTINUE
   if [[ $n == 19 ]];then
     mode=campaign;ref="walkdual17$k";opt=spread;end=21
     export IR68_CONTINUE=M8WGFZ2N2Z33222229D2
   fi
   export IR68_CHAIN_REPLAY="controle17/$ref" IR68_CHAIN_UNTIL="$end"
   (cd lab/work/audio29; PYTHONPATH=$PWD:$PYTHONPATH python3 "$SER5DIR"/$g/play.py "$k" "$n" 120000 "controle17/$k$n" route aim audit gate lite "$mode" trace display-trace autoarm snap $opt) >"$d/controle17/$k$n.log" 2>&1 || { tail -7 "$d/controle17/$k$n.log";return 1; }
   "$d/verify" "$d/controle17/$k$n/verify.bin" "$d/controle17/$k$n/rear.bin" >"$d/controle17/$k$n.grid" || return 1
   python3 "$g/timeline.py" "$d/controle17/$k$n" >"$d/controle17/$k$n.csv" || return 1
   tail -1 "$d/controle17/$k$n.csv"
 done
 for f in verify.bin rear.bin display.csv display.frames.csv;do cmp "$d/controle17/aes$n/$f" "$d/controle17/mvs$n/$f" || return 1;done
}
export -f test_parcours
printf "%s\n" 19 23 21 22 24 25|xargs -P "${IR68_JOBS:-1}" -n1 bash -c 'test_parcours "$1"' run
echo VERIFIED
