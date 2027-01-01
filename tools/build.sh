#!/usr/bin/env bash
# Build from the released editable resources in a disposable tree.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
kit=$(realpath "${IR68_KIT:?Set IR68_KIT to the installed Linux toolchain}")
ir=$(realpath "${IR68_REPO:?Set IR68_REPO to the IR68 source checkout}")
version=${1:-32}
case "$version" in 18|19|20|21|22|23|24|25|26|27|28|29|30|31|32) ;; *) echo "Use 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31 or 32" >&2; exit 2 ;; esac
expected=73d962b97e67491394afe46ae8df6d2de7923fad
if [[ $version = 22 ]]; then expected=50455cbe94fa46542c88838ec4ae47b7ed9fb3fc; fi
if [[ $version -ge 23 ]]; then expected=3e0e78d5a3563fae05b59db1b59747dff1e58b01; fi
if [[ $version  = 32 ]]; then
    expected=747afa72e3c3b48990a7adc17f2b2578e05c83d5
    if [[ -f "$ir" ]]; then
        [[ $(sha256sum "$ir" | cut -d' ' -f1) = 82091e0e73e75e5a75380d4effe4f29e201c97c5a53865be98b9e65d297a3c56 ]] || { echo "Invalid IR68 32 archive" >&2; exit 1; }
    else
        [[ $(git -C "$ir" rev-parse HEAD) = "$expected" ]] || { echo "IR68 $expected required" >&2; exit 1; }
    fi
elif [[ $version  = 31 ]]; then
    expected=4a9aa45c7bb380643eb6d6c08b50790d22489464
    if [[ -f "$ir" ]]; then
        [[ $(sha256sum "$ir" | cut -d' ' -f1) = 5345af55236230af8deaae10ec460e077ffc969803ff1e3dbd85611f76f96ea9 ]] || { echo "Invalid IR68 31 archive" >&2; exit 1; }
    else
        [[ $(git -C "$ir" rev-parse HEAD) = "$expected" ]] || { echo "IR68 $expected required" >&2; exit 1; }
    fi
elif [[ $version = 30 ]]; then
    expected=0e6357927cdfa776d0b7a0b8d2172d2e961ebb8c
    if [[ -f "$ir" ]]; then
        [[ $(sha256sum "$ir" | cut -d' ' -f1) = 6c915e61d4351aade7fbfa648383f1ea76fdc7647e8d1ad3ef9d9815f20c9122 ]] || { echo "Invalid IR68 30 archive" >&2; exit 1; }
    else
        [[ $(git -C "$ir" rev-parse HEAD) = "$expected" ]] || { echo "IR68 $expected required" >&2; exit 1; }
    fi
elif [[ $version = 29 ]]; then
    expected=a6a9507e6652d679747424bd2e587f650468f7ee
    if [[ -f "$ir" ]]; then
        [[ $(sha256sum "$ir" | cut -d' ' -f1) = 7ce0d7570d49146bf87eeaae738f4fa9212206a9daaba386110f72ab9c48d03a ]] || { echo "Invalid IR68 29 archive" >&2; exit 1; }
    else
        [[ $(git -C "$ir" rev-parse HEAD) = "$expected" ]] || { echo "IR68 $expected required" >&2; exit 1; }
    fi
elif [[ $version = 28 ]]; then
    expected=7730f7eea71e0590b525b878eb232a3c3a837d47
    if [[ -f "$ir" ]]; then
        [[ $(sha256sum "$ir" | cut -d' ' -f1) = caa05acabfa995ace6e34cb61df496ca2cba5e99d1f9690356259eaa1394dcbf ]] || { echo "Invalid IR68 28 archive" >&2; exit 1; }
    else
        [[ $(git -C "$ir" rev-parse HEAD) = "$expected" ]] || { echo "IR68 $expected required" >&2; exit 1; }
    fi
elif [[ $version = 27 ]]; then
    expected=f56be5a51c86ea0e0f0bb4dbac159997f8bf8711
    if [[ -f "$ir" ]]; then
        [[ $(sha256sum "$ir" | cut -d' ' -f1) = 9981e774f27596295c00a00edc42f0aa652d1191433594ebff93091311aeb171 ]] || { echo "Invalid IR68 27 archive" >&2; exit 1; }
    else
        [[ $(git -C "$ir" rev-parse HEAD) = "$expected" ]] || { echo "IR68 $expected required" >&2; exit 1; }
    fi
elif [[ $version = 26 ]]; then
    expected=bbe30cc9ed5402a060a112857091c6902d9363e9
    if [[ -f "$ir" ]]; then
        [[ $(sha256sum "$ir" | cut -d' ' -f1) = 60f7a51768cb26105e0edd021395f03087adea41902f5aa8015259a343f3aafc ]] || { echo "Invalid IR68 26 archive" >&2; exit 1; }
    else
        [[ $(git -C "$ir" rev-parse HEAD) = "$expected" ]] || { echo "IR68 $expected required" >&2; exit 1; }
    fi
elif [[ -f "$ir" && $version -ge 23 ]]; then
    [[ $(sha256sum "$ir" | cut -d' ' -f1) = 9c2f0cbd253373c6e8a2dce4b9fa06e8460e406d3d5fac2e9524770fb07f8167 ]] || { echo "Invalid P48 archive" >&2; exit 1; }
elif [[ -f "$ir" && $version = 22 ]]; then
    [[ $(sha256sum "$ir" | cut -d' ' -f1) = 07f5ff0627090054a0dfad4bb902e89bc070e09d1aab8294775f28ddc377e9d2 ]] || { echo "Invalid P47 archive" >&2; exit 1; }
else
    [[ $(git -C "$ir" rev-parse HEAD) = "$expected" ]] || { echo "IR68 $expected required" >&2; exit 1; }
fi
for f in sysroot/usr/bin/rustc lab/IR68/libcore-m68k.rmeta lab/IR68/libcompiler_builtins-m68k.rmeta vasmm68k_mot tmp/core/m68k tmp/bench63/ops.o tmp/cpu.o tmp/ir68-as/usr/bin/m68k-linux-gnu-as tmp/ir68-as/usr/bin/m68k-linux-gnu-objdump; do
    [[ -e "$kit/$f" ]] || { echo "Missing $kit/$f" >&2; exit 1; }
done
unset CITADEL_ZIP IR68_FPS_GENERIC PYTHONOPTIMIZE IR68_SRET_LIBS
export IR68_KIT="$kit" RUSTC_BOOTSTRAP=1 PATH="$kit/tmp/ir68-as/usr/bin:$PATH"
export IR68_M68K_INCLUDE="$kit/tmp/core/m68k" IR68_M68K_CPU="$kit/tmp/cpu.o" IR68_M68K_OPS="$kit/tmp/bench63/ops.o"
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
out=$(mktemp -d "${CITADEL_BUILD_ROOT:-/tmp}/citadel-$version.XXXXXXXX")
echo "Build directory: $out"
cd "$out"
if [[ -f "$ir" ]]; then
    tar -xf "$ir"
else
    git -C "$ir" archive "$expected:neogeo" | tar -xf -
fi
if [[ $version -ge 26 ]]; then
    cp -R "$root/port/"{citadel,ionrift8} port/
else
    cp -R "$root/port/." port/
fi
if [[ $version -le 31 ]];then
    cp -R "$root/reference/31/citadel/." port/citadel/
fi
if [[ $version -le 30 ]];then
    cp -R "$root/reference/30/citadel/." port/citadel/
fi
if [[ $version -le 29 ]];then
    cp -R "$root/reference/29/citadel/." port/citadel/
fi
if [[ $version -le 28 ]];then
    cp -R "$root/reference/28/citadel/." port/citadel/
fi
if [[ $version -le 27 ]];then
    cp -R "$root/reference/27/citadel/." port/citadel/
fi
if [[ $version -le 26 ]];then
    cp -R "$root/reference/26/citadel/." port/citadel/
fi
if [[ $version -le 25 ]];then
    cp "$root/reference/25/wallpack.rs" port/citadel/
fi
if [[ $version -le 24 ]]; then
    cp -R "$root/reference/24/." port/
fi
if [[ $version -le 23 ]]; then
    cp -R "$root/reference/23/citadel/." port/citadel/
    cp -R "$root/reference/23/ir68_fps/." port/ir68_fps/
    cp "$root"/reference/23/*.py port/ir68_codegen/
fi
if [[ $version -le 22 ]]; then
    cp -R "$root/reference/22/citadel/." port/citadel/
    cp -R "$root/reference/22/ir68_fps/." port/ir68_fps/
fi
if [[ $version -le 21 ]]; then
    cp -R "$root/reference/21/citadel/." port/citadel/
    cp -R "$root/reference/21/ir68_fps/." port/ir68_fps/
    cp "$root/reference/21/fps68.py" port/ir68_codegen/
    git -C "$ir" show "$expected:neogeo/port/ir68_codegen/flags68.py" > port/ir68_codegen/flags68.py
fi
if [[ $version -le 20 ]]; then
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
if [[ $version -ge 27 ]];then
    cmp "$root/validation/ir68-27-detail.csv" tmp/ir68_fps/detail27.csv
elif [[ $version == 26 ]];then
    cmp "$root/validation/ir68-26-detail.csv" tmp/ir68_fps/detail26.csv
fi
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
