#!/bin/bash
# Après build.sh, décompresser mesures/rejeu.zip sous tmp/ir68_fps.
# bash port/citadel/campaign.sh aes campagne-neuve [cartouche.neo]
set -euo pipefail
source env.sh
export PATH="$PWD/sysroot/usr/bin:$PATH" PYTHONPATH="$PWD/console:$PWD/port/ir68_codegen:$PYTHONPATH" SER5DIR="$PWD"
d=tmp/ir68_fps
g=port/citadel
bios=${1:-aes}
name=${2:-campagne-test}
export IR68_GAME="${3:-demo.neo}"
case "$bios" in aes|mvs) ;; *) echo "BIOS attendu AES ou MVS en minuscules"; exit 1 ;; esac
[[ "$name" =~ ^[a-zA-Z0-9_-]+$ && ! -e "$d/$name" && ! -e "$d/$name.log" ]]
test -e "$d/$IR68_GAME"
test -e "$d/work07/campaign/run.csv"
test -e "$d/chain7b/run.csv"
rustc --edition 2021 -O -L "$d" --extern ir68_fps="$d/libfpspc.rlib" --extern ir68_3d="$d/libir68_3dpc.rlib" "$g/verify.rs" -o "$d/verify-$name"
export IR68_REELS=520-1560,69550-71100,101340-102600,170100-171630,266700-267880,309800-311200,469800-471600,502500-504550,516700-518200,534100-542200
export IR68_CHAIN_REPLAY=work07/campaign IR68_CHAIN_UNTIL=21
unset IR68_CONTINUE IR68_REPLAY IR68_TRIALS IR68_TRIAL_FROM
# Facultatif, observateur de pages sur une copie de Geo-Lith.
runner="$PWD/lab/work/audio29"
work="${IR68_WATCH_DIR:-$runner}"
if [[ -n ${IR68_WATCH_DIR:-} ]];then
    [[ -f "$work/build/first.dll" && ! -e "$work/pages.csv" ]]
fi
(cd "$work"; PYTHONPATH=$runner:$PYTHONPATH python3 "$SER5DIR"/$g/play.py "$bios" 0 590000 "$name" route audit gate aim detour campaign supply lite snap progress rescue bypass guard brake settle voices reticle display-trace fingerprint) > "$d/$name.log"
python3 "$g/timeline.py" "$d/$name" | tee "$d/$name.csv"
"$d/verify-$name" "$d/$name/verify.bin" "$d/$name/rear.bin" | tee "$d/$name.grid"
python3 "$g/hud_check.py" "$d" "$d/$name"
opts=(--sampled)
if [[ ! -e "$d/chain7b/verify.bin" ]]; then opts+=(--states-only); fi
python3 "$g/chain_check.py" "${opts[@]}" "$d/chain7b" "$d/$name" 21 > "$d/$name-check.csv"
dial=()
if [[ -f "$d/plan_uv4.bin" ]]; then dial=(--uv4); fi
python3 "$g/dial_check.py" "$d" "$d/$name" "$d/chain7b" "${dial[@]}"
grep -q '^21;sortie;.*;6$' "$d/$name.csv"
echo VERIFIED
