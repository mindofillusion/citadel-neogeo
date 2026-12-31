#!/usr/bin/env bash
# Linux. Serial. Never run from an installed game. Pasmo is required in PATH.
set -euo pipefail
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 RAYON_NUM_THREADS=1 RUST_TEST_THREADS=1 PYTHONDONTWRITEBYTECODE=1
unset PYTHONOPTIMIZE IR68_FPS_GENERIC
tools=$(cd "$(dirname "$0")" && pwd)
K=$(realpath "${IR68_KIT:?}");repo=$(realpath "${IR68_REPO:?use the complete git checkout}")
W=$(realpath "${1:?Wolf3D P49 source}"); I=$(realpath "${2:?Ion Rift 08 source}")
T=$(mktemp -d "${CITADEL_BUILD_ROOT:-/tmp}/cross27.XXXXXXXX")
export T K
echo "Cross validation directory: $T"
cd "$T"
mkdir -p baseline ir68 wolfbase wolf ion cross logs
git -C "$repo" archive bbe30cc9ed5402a060a112857091c6902d9363e9 |tar xf - -C baseline
git -C "$repo" archive f56be5a51c86ea0e0f0bb4dbac159997f8bf8711 |tar xf - -C ir68
git -C "$repo" archive b175c3a4b538554fc703640a3fe6c1cba1906dc3 |tar xf - -C wolfbase
cp -R baseline/neogeo/port/{ir68_fps,ir68_codegen} wolfbase/neogeo/port/
cp -R wolfbase wolf27
cp -R ir68/neogeo/port/{ir68_fps,ir68_codegen} wolf27/neogeo/port/
cp -R "$W"/{src,ir68,compiler.sh,metadata.sh} wolf/
cp -R "$I"/{tools,port,SHA256SUMS.txt} ion/
export PATH="$K/tmp/ir68-as/usr/bin:$K/sysroot/usr/bin:$PATH" LD_LIBRARY_PATH="$K/sysroot/usr/lib/x86_64-linux-gnu:$K/tmp/ir68-as/usr/lib/x86_64-linux-gnu"
export CORE_RS="${CORE_RS:-$K/sysroot/usr/src/rustc-1.85.1/library/core/src/lib.rs}"
export BUILTINS_RS="${BUILTINS_RS:-$K/sysroot/usr/share/cargo/registry/compiler_builtins-0.1.139/src/lib.rs}"
command -v pasmo >/dev/null
IR68_ROOT="$T/wolfbase/neogeo" IR68_KIT="$T/metadata" bash wolf/metadata.sh
run() (
set -euo pipefail
export IR68_REPO="$T/$1" IR68_KIT="$T/metadata" IR68_ROOT="$T/$1/neogeo" IR68_VASM="$K/vasmm68k_mot"
export PYTHONPATH="$K/sysroot/usr/lib/python3/dist-packages"
export IR68_M68K_INCLUDE="$K/tmp/core/m68k" IR68_M68K_CPU="$K/tmp/cpu.o" IR68_M68K_OPS="$K/tmp/bench63/ops.o"
export PATH="$K/tmp/ir68-as/usr/bin:$K/sysroot/usr/bin:$PATH" LD_LIBRARY_PATH="$K/sysroot/usr/lib/x86_64-linux-gnu:$K/tmp/ir68-as/usr/lib/x86_64-linux-gnu" RUSTC_BOOTSTRAP=1
for bios in aes mvs;do
  bash wolf/compiler.sh "$bios" > logs/$1-$bios.log 2>&1 || { tail -14 logs/$1-$bios.log;exit 1; }
  dest=moteur; if [[ $bios == aes ]];then dest=moteur-aes;fi
  mkdir -p cross/$1/$bios
  cp wolf/kit/$dest/*.bin cross/$1/$bios/
  echo "$1 $bios ok"
done
export IR68_REPO="$T/$2" IR68_KIT="$K"
bash ion/tools/build.sh current > logs/$1-ion.log 2>&1 || { tail -12 logs/$1-ion.log;exit 1; }
folder=$(sed -n 's/^Build directory: //p' logs/$1-ion.log|head -1)
cp "$folder/Ion-Rift-08-IR68.neo" "cross/$1/"
echo "$1 ion ok"
)
run wolfbase baseline
run wolf27 ir68
python3 "$tools/cross27.py" "$T/cross" "$T/results.csv"
cmp "$T/results.csv" "$tools/../validation/ir68-27-cross.csv"
