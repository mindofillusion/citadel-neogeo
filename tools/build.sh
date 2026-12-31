#!/usr/bin/env bash
# Build from the released editable resources in a disposable tree.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
kit=$(realpath "${IR68_KIT:?Set IR68_KIT to the installed Linux toolchain}")
ir=$(realpath "${IR68_REPO:?Set IR68_REPO to the IR68 source checkout}")
version=${1:-21}
case "$version" in 18|19|20|21) ;; *) echo "Use 18, 19, 20 or 21" >&2; exit 2 ;; esac
expected=73d962b97e67491394afe46ae8df6d2de7923fad
[[ $(git -C "$ir" rev-parse HEAD) = "$expected" ]] || { echo "IR68 $expected required" >&2; exit 1; }
for f in sysroot/usr/bin/rustc lab/IR68/libcore-m68k.rmeta lab/IR68/libcompiler_builtins-m68k.rmeta vasmm68k_mot tmp/core/m68k tmp/bench63/ops.o tmp/cpu.o tmp/ir68-as/usr/bin/m68k-linux-gnu-as tmp/ir68-as/usr/bin/m68k-linux-gnu-objdump; do
    [[ -e "$kit/$f" ]] || { echo "Missing $kit/$f" >&2; exit 1; }
done
unset CITADEL_ZIP IR68_FPS_GENERIC PYTHONOPTIMIZE IR68_SRET_LIBS
export IR68_KIT="$kit" RUSTC_BOOTSTRAP=1
export IR68_M68K_INCLUDE="$kit/tmp/core/m68k" IR68_M68K_CPU="$kit/tmp/cpu.o" IR68_M68K_OPS="$kit/tmp/bench63/ops.o"
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
out=$(mktemp -d "${CITADEL_BUILD_ROOT:-/tmp}/citadel-$version.XXXXXXXX")
echo "Build directory: $out"
cd "$out"
git -C "$ir" archive "$expected:neogeo" | tar -xf -
cp -R "$root/port/." port/
if [[ $version != 21 ]]; then
    cp "$root"/reference/20/{state,main}.rs port/citadel/
    cp "$root"/reference/20/cadence.rs port/ir68_fps/
    for f in fps68.s fps68.py test_fps68.py; do
        git -C "$ir" show "$expected:neogeo/port/ir68_codegen/$f" > "port/ir68_codegen/$f"
    done
fi
if [[ $version == 18 || $version == 19 ]]; then
    cp "$root"/reference/19/* port/citadel/
    # Historical builds use the original indexed wall transfer in the pinned kit.
    git -C "$ir" show "$expected:neogeo/port/ir68_codegen/indexed68.s" > port/ir68_codegen/indexed68.s
    if [[ $version = 18 ]]; then cp "$root"/reference/18/* port/citadel/; fi
fi
mkdir -p tmp/ir68_fps
for f in lab sysroot vasmm68k_mot tmp/core tmp/bench63 tmp/cpu.o tmp/ir68-as; do ln -s "$kit/$f" "$f"; done
cp -R "$root/assets" tmp/ir68_fps/
(cd tmp/ir68_fps && sha256sum -c "$root/validation/assets.sha256" --quiet)
bash port/citadel/build.sh
source env.sh
export PATH="$kit/tmp/ir68-as/usr/bin:$PATH"
d=tmp/ir68_fps
head -c 4096 "$d/p1.bin" > "$d/start.bin"
python3 -B port/ir68_codegen/vram68.py "$d/ir68demo.o" --startup "$d/start.bin" > "$d/vram.json"
name=Citadel-$version-IR68.neo
cp "$d/demo.neo" "$name"
sha256sum "$name"
grep -F "  $name" "$root/SHA256SUMS.txt" | sha256sum -c -
echo "ROM: $out/$name"
