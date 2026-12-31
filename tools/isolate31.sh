#!/usr/bin/env bash
# Build the CPU-only control from a staged 31 tree. Never edit the user's build.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
build=$(realpath "${1:?31 build directory}")
cart=$(realpath "${2:?reference 30 ROM}")
(cd "$(dirname "$cart")";test "$(sha256sum "$cart"|cut -d' ' -f1)" = "$(awk '$2=="Citadel-30-IR68.neo"{print $1}' "$root/SHA256SUMS.txt")")
dir=$(mktemp -d "${CITADEL_BUILD_ROOT:-/tmp}/control31.XXXXXXXX")
echo "Control directory: $dir"
cd "$dir"
mkdir -p tmp/ir68_fps
for f in lab sysroot vasmm68k_mot tmp/core tmp/bench63 tmp/cpu.o tmp/ir68-as;do ln -s "$build/$f" "$f"; done
cp -R "$build"/{console,env.sh,port} .
cp -R "$root/assets" tmp/ir68_fps/
(cd tmp/ir68_fps;sha256sum -c "$root/validation/assets.sha256" --quiet)
# Retain the new gatherer and the new compiler. Restore the entire C30
# atlas pipeline including theme-relative addressing of the old shots.
cp "$root"/reference/30/citadel/{banks.rs,bake.rs,wallpack.rs,forge.py,build.sh} port/citadel/
python3 - <<'PY'
from pathlib import Path
p=Path('port/citadel/objects.rs')
src=p.read_text()
a='banks::SHOTS + ((id as usize - 64) << 5)'
b='banks::SHOTS + ((s.theme as usize * 6 + id as usize - 64) << 5)'
if src.count(a)!=1:
    raise ValueError('unknown shot layout')
p.write_text(src.replace(a,b))
PY
bash port/citadel/build.sh
d=tmp/ir68_fps
grep -q '"kind": "verified-collect"' "$d/ir68demo.json"
cmp -n 4096 "$cart" "$d/demo.neo"
cmp -i $((4096+1048576)) "$cart" "$d/demo.neo"
echo 'Control cartridge verified outside P1'
