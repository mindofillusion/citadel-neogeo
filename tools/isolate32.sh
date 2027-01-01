#!/usr/bin/env bash
# Build two controls from a clean C32 staging area, without editing that tree.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
build=$(realpath "${1:?32 build directory}")
out=$(realpath -m "${2:?new output directory}")
mkdir "$out"
unset IR68_FPS_GENERIC PYTHONOPTIMIZE CITADEL_ZIP
for mode in strict direct;do
    mkdir "$out/$mode"
    cd "$out/$mode"
    mkdir -p tmp/ir68_fps
    for f in lab sysroot vasmm68k_mot tmp/core tmp/bench63 tmp/cpu.o tmp/ir68-as;do ln -s "$build/$f" "$f"; done
    cp -R "$build"/{console,env.sh,port} .
    cp -R "$root/assets" tmp/ir68_fps/
    (cd tmp/ir68_fps;sha256sum -c "$root/validation/assets.sha256" --quiet)
    if [[ $mode == strict ]];then
        cp -R "$root/reference/31/citadel/." port/citadel/
        hash=1e6880066f5b2ec4c65c9a6406baa6fe5b1725be49a0d3a78eafa9adb9e58af3
    else
        sed -i 's/s.angle as u8,facing/s.angle as u8,0/' port/citadel/display.rs
        hash=bcc91bf3186f9420e6cae64be95c21558c8ef34e3bb818ea3978fc5d3937ae3b
    fi
    bash port/citadel/build.sh
    echo "$hash  tmp/ir68_fps/demo.neo" | sha256sum -c -
    cmp -i $((4096+1048576)) "$build/tmp/ir68_fps/demo.neo" tmp/ir68_fps/demo.neo
done
