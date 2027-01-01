set -euo pipefail
export IR68_STRICT_SPILLS=1
source env.sh
export PATH="$PWD/sysroot/usr/bin:$PATH" IR68_VASM="$PWD/vasmm68k_mot" IR68_STRICT_ASM=1 PYTHONPATH="$PWD/console:$PWD/port/ir68_codegen:$PYTHONPATH"
g=port/citadel
d=tmp/ir68_fps
mkdir -p $d/src
source <(grep '^common=' port/build.sh)
export IR68_AS=$PWD/$d/as68
if [[ "${1:-}" != quick ]];then
 if [[ -n "${CITADEL_ZIP:-}" ]];then
   unzip -oq "$CITADEL_ZIP" '*.adf' -d "$d/src"
   rustc -O --edition 2021 "$g/import.rs" -o "$d/import"
   (cd "$d";./import src/*E.adf > import.log)
 fi
 (cd "$d";sha256sum assets/* >assets.sha)
 rustc --edition 2021 port/ir68_tube/as68.rs -o $d/as68
 for k in ir68_3d ir68_portal audio68 pad68;do
   rustc --edition 2021 --crate-name $k --crate-type rlib -O "$(if [[ -f port/$k/lib.rs ]];then echo port/$k/lib.rs;else echo port/$k/src/lib.rs;fi)" -o $d/lib${k}pc.rlib
 done
 for k in ir68_3d pad68;do
  rustc "${common[@]:2}" --emit=link --crate-name $k -o $d/lib$k.rlib "$(if [[ -f port/$k/lib.rs ]];then echo port/$k/lib.rs;else echo port/$k/src/lib.rs;fi)"
 done
fi
rustc --edition 2021 --crate-name ir68_fps --crate-type rlib -O --extern ir68_3d=$d/libir68_3dpc.rlib port/ir68_fps/lib.rs -o $d/libfpspc.rlib
rustc --cfg ir68_paired --cfg ir68_angle_zoom --cfg ir68_coverage "${common[@]:2}" --emit=link --crate-name ir68_fps --extern ir68_3d=$d/libir68_3d.rlib -o $d/libfps.rlib port/ir68_fps/lib.rs
if [[ "${1:-}" != quick ]];then
 rustc --edition 2021 -O -L $d --extern ir68_fps=$d/libfpspc.rlib --extern ir68_portal=$d/libir68_portalpc.rlib --extern ir68_3d=$d/libir68_3dpc.rlib --extern audio68=$d/libaudio68pc.rlib $g/bake.rs -o $d/bake
 rustc --edition 2021 -O -L $d --extern ir68_fps=$d/libfpspc.rlib --extern ir68_3d=$d/libir68_3dpc.rlib $g/wallpack.rs -o $d/wallpack
 (cd $d;./bake;./wallpack;python3 ../../port/citadel/forge.py)
 (cd $d;sha256sum plan_uv4.bin plan_uv5.bin plan_slots.bin wall_map.bin centers.bin pal.bin atlas.bin >plan_uv4.sha)
else
 (cd $d;sha256sum -c plan_uv4.sha) || { echo "Reconstruction UV4 complète nécessaire" >&2;exit 1; }
fi
if [[ "${1:-}" == assets ]];then exit;fi
python3 port/ir68_codegen/compiler.py --word-guards --branches relax --sret-local --require-sret --sret-rlib "$d/libir68_3d.rlib" --sret-rlib "$d/libfps.rlib" --sret-rlib "$d/libpad68.rlib" --out $d/ir68demo.o -- rustc --cfg ir68_paired --cfg ir68_angle_zoom --cfg ir68_coverage "${common[@]:2}" --extern ir68_3d=$d/libir68_3d.rlib -L dependency=$d --extern pad68=$d/libpad68.rlib --extern ir68_fps=$d/libfps.rlib --crate-name ir68demo $g/main.rs
mv $d/ir68demo.s $d/llvm.s
mv $d/assembled.s $d/ir68demo.s
nm -u $d/ir68demo.o
cp console/{header.inc,startup.s} $d/
rustc --edition 2021 $g/cart.rs -o $d/cart
(cd $d;python3 ../../console/packneo.py "CITADEL IR68";./cart;sha256sum demo.neo)

python3 - <<'PY'
from pathlib import Path
import json,os
from batch114t import check_link
d=Path("tmp/ir68_fps")
rom=(d/"demo.neo").read_bytes()
raw=rom[4096:4096+1048576]
p1=bytearray(len(raw));p1[::2],p1[1::2]=raw[1::2],raw[::2]
meta=json.loads((d/"carte.json").read_text())
report=json.loads((d/"ir68demo.json").read_text())
linked=check_link((d/"ir68demo.o").read_bytes(),meta,p1,report)
if not linked:raise ValueError("Projection de lots non vérifiée")
for name in ("ir68_fps_ground140","ir68_fps_strip32","ir68_fps_wall64","ir68_fps_nearest","ir68_fps_collect128"):
    if os.getenv("IR68_FPS_GENERIC")=="1" and d.name.endswith("_ref"):
        if name in report: raise ValueError(f"Témoin déjà spécialisé {name}")
        continue
    if name=="ir68_fps_wall64" and report.get(name,{}).get("checks",{}).get("paired_groups")!=1024:raise ValueError("Zoom mural 4x incomplet")
    if name=="ir68_fps_wall64" and not report[name]["checks"].get("angle_zoom"):raise ValueError("Incidence non validée")
    if name=="ir68_fps_wall64" and not report[name]["checks"].get("coverage"):raise ValueError("Empreinte horizontale non validée")
    if name not in report:raise ValueError(f"Noyau FPS non validé {name}")
    from object51 import Object
    obj=Object((d/"ir68demo.o").read_bytes())
    block=obj.contents(obj.names.index(".text."+name))
    at=meta["symboles"][name]
    if p1[at:at+len(block)]!=block:raise ValueError("Noyau FPS différent dans P1")
    linked[name]=dict(address=at,bytes=len(block),**report[name]["checks"])
(d/"link.json").write_text(json.dumps(linked,indent=2))
PY
