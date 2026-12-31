#!/bin/bash
# Après build.sh, dans une racine d'essai IR68.
set -euo pipefail
source env.sh
export PATH="$PWD/sysroot/usr/bin:$PATH" PYTHONPATH="$PWD/console:$PWD/port/ir68_codegen:$PYTHONPATH"
d=tmp/ir68_fps
gen=port/ir68_codegen
q=port/ir68_fps
c=$d/tests
mkdir "$c"
sed 's/python3 -O /python3 /g' "$gen/test_render3d.sh" > "$c/test_render3d.sh"
bash "$c/test_render3d.sh" "$d/libir68_3d.rlib" >"$c/render3d.log" 2>&1 || { tail -12 "$c/render3d.log";exit 1; }
for t in spill24 returns68 literal_tables stack_words selects fps68 wall68 ground68;do opt=();if [[ $t == fps68 || $t == wall68 || $t == ground68 ]];then opt=("$d/ir68demo.rust.o");fi;python3 "$gen/test_$t.py" "${opt[@]}" >"$c/$t.log" 2>&1 || { tail -14 "$c/$t.log";exit 1; };done
for i in ir68_3d ir68_fps audio68 pad68 ir68_portal wall64 frame_pacing;do
 f=port/$i/lib.rs
 if ! test -f "$f";then f=port/$i/src/lib.rs;fi
 opt=()
 case "$i" in
 ir68_fps) opt=(--extern ir68_3d="$d/libir68_3dpc.rlib");;
 wall64) f="$q/wall64.rs";opt=(-L "$d" --extern ir68_fps="$d/libfpspc.rlib");;
 frame_pacing) f="$q/tools/frame_pacing.rs";;
 esac
 (rustc --edition 2021 --test --crate-name "$i" -O "${opt[@]}" "$f" -o "$c/$i" && "$c/$i") >"$c/$i.log" 2>&1 || { tail -9 "$c/$i.log";exit 1; }
done
rustc --edition 2021 --test -O -L "$d" --extern ir68_fps="$d/libfpspc.rlib" --extern ir68_3d="$d/libir68_3dpc.rlib" "$q/tests/pipeline.rs" -o "$c/pipeline"
"$c/pipeline" >"$c/pipeline.log" || { tail -15 "$c/pipeline.log";exit 1; }
python3 "$gen/test_flags_join.py" >"$c/flags_join.log" 2>&1 || { tail -15 "$c/flags_join.log"; exit 1; }
for part in material_pages tests/scene23 tests/upright24;do
 f=${part##*/}
 rustc --edition 2021 --test -O -L "$d" --extern ir68_fps="$d/libfpspc.rlib" --extern ir68_3d="$d/libir68_3dpc.rlib" "$q/$part.rs" -o "$c/$f"
 "$c/$f" >"$c/$f.log" || { tail -18 "$c/$f.log";exit 1; }
done
python3 "$gen/test_tile_stream68.py" > "$c/streams.log" 2>&1 || { tail -16 "$c/streams.log";exit 1; }
grep -hE 'test result|^Ran|^OK' "$c"/*.log;date;echo VERIFIED
