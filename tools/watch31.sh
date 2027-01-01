#!/usr/bin/env bash
# Host-only build in a new directory. No change in the emulator installation.
set -euo pipefail
tool=$(cd "$(dirname "$0")" && pwd)
root=$(realpath "${1:?staged build}")
out=$(realpath -m "${2:?new monitor directory}")
profile=()
case ${3:-angle} in
  angle) ;;
  gated) profile=(--cfg footprint --cfg gate) ;;
  direct) profile=(--cfg footprint) ;;
  *) echo "Choose angle, gated or direct" >&2;exit 2 ;;
esac
mkdir "$out"
cd "$root"
source env.sh
d="$root/tmp/ir68_fps"
export WALL_MAP="$d/wall_map.bin" WALL_CENTERS="$d/centers.bin"
src=$(realpath "$root/lab/work/audio29")
cp "$root/port/ir68_fps/tools/grid_audit.rs" "$tool/watch31.rs" "$out/"
cp "$src"/*.h "$out/"
cd "$out"
mkdir build
cp "$src"/build/{bridge.c,bus.c,cpu.c,raster.c} build/
flags=(-O --edition 2021 -L "$d" --extern ir68_fps="$d/libfpspc.rlib" --extern ir68_3d="$d/libir68_3dpc.rlib")
rustc "${flags[@]}" --test grid_audit.rs -o grid-test
./grid-test
rustc "${flags[@]}" "${profile[@]}" --crate-type staticlib -C relocation-model=pic watch31.rs -o libwatch31.a
python3 - <<'PY'
from pathlib import Path
p=Path('build/bus.c')
s=p.read_text()
needle='ram[(address + 1) & 0xffff] = (uint8_t)value;'
assert s.count(needle)==1
p.write_text('#include <stdio.h>\n#include <stdlib.h>\n'+s.replace(needle,needle+'''
        if(address==0x10030a && (value&65535)==3 && ram[0x300]==0 && ram[0x301]==2){
            static FILE *audit31;
            extern const void *geo_lspc_vram_ptr(void);
            extern int verify_page31(const uint8_t *,const void *,unsigned *);
            if(!audit31) {
                audit31=fopen("pages.csv","wx");
                if(!audit31) exit(90);
                fprintf(audit31,"level;tick;x;y;angle;miss;normal;flat2;detail2;flat4;detail4\\n");
            }
            unsigned n[6]={0};
            if(verify_page31(ram,geo_lspc_vram_ptr(),n)) exit(91);
            fprintf(audit31,"%u;%u;%u;%u;%u;%u;%u;%u;%u;%u;%u\\n",ram[0x303]+1,
                (ram[0x30c]<<8)|ram[0x30d],(ram[0x304]<<8)|ram[0x305],
                (ram[0x306]<<8)|ram[0x307],ram[0x309],n[0],n[1],n[2],n[3],n[4],n[5]);
        }'''))
PY
s="${GEOSRC:?}/src"
d="$GEOSRC/deps"
files=()
for f in "$s"/*.c;do
    case "${f##*/}" in geo_chd.c|geo_lspc.c|geo_m68k.c) continue;; esac
    files+=("$f")
done
# The kit raster counter may only be declared in its cached C sources.
echo "unsigned visible29 __attribute__((weak));" >>build/bridge.c
gcc -fPIC -Wl,-Bsymbolic,-z,defs '-D__declspec(x)=' -march=native -shared -O2 -fno-strict-aliasing -Wno-unused-result -o build/first.dll \
    build/{bridge,bus,raster,cpu}.c "${files[@]}" "$s"/ymfm/{ymfm_adpcm,ymfm_opn,ymfm_ssg}.c \
    "$s/m68k/m68kops.c" "$s/z80/z80.c" "$d/miniz/miniz.c" "$d/speex/resample.c" libwatch31.a -ldl -lpthread -lm \
    -I"$s" -I"$s/m68k" -I"$d" -I"$d/miniz" -I"$d/libretro-common/include" -I.
echo "Monitor built in $out"
ln -s "$root/lab/work/nas24" nas24
for f in nas25 ir68lists;do ln -s "$root/lab/work/$f" "$f";done
mkdir monitor
ln -s ../build monitor/build
ln -s "$src/layouts.json" monitor/layouts.json
