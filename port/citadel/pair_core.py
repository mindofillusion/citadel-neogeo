"""Private Geo-Lith build for pair-complete only. Do not patch the installed core."""
import os
from pathlib import Path
import subprocess
import sys

kit = Path(os.environ["IR68_KIT"])/"lab/work/audio29"
src = Path(os.environ["GEOSRC"])/"src"
deps = src.parent/"deps"
work = Path(sys.argv[1]).resolve()
work.mkdir(exist_ok=True)
trigger = "ram[(address + 1) & 0xffff] = (uint8_t)value;"
hook = r"""
        /* Every geometry pass ends with a word store, before painting. */
        if (address == 0x10030a && value == 2 && ram[0x301] == 2) {
            static FILE *geometry;
            if (!geometry) geometry = fopen(getenv("IR68_PAIR_PATH"), "wb");
            if (!geometry || fwrite(ram+0x304,6,1,geometry)!=1 ||
                fwrite(ram+0x30c,2,1,geometry)!=1 || fwrite(ram+0xb000,512,1,geometry)!=1 ||
                fwrite(ram+0x1000,32768,1,geometry)!=1) abort();
        }
"""
bus = (kit/"build/bus.c").read_text()
assert bus.count(trigger)==1
(work/'bus.c').write_text('#include <stdio.h>\n#include <stdlib.h>\nunsigned visible29 __attribute__((weak));\n'+bus.replace(trigger,trigger+hook))
runner = (kit/'runner.py').read_text()
target = 'Path("build",'
assert runner.count(target)==1
(work/'runner.py').write_text(runner.replace(target,'Path(__file__).parent.joinpath('))
files = [kit/"build"/s for s in ("bridge.c","cpu.c","raster.c")]+[work/"bus.c"]
files += [p for p in src.glob("*.c") if p.name not in ("geo_chd.c","geo_lspc.c","geo_m68k.c")]
files += [src/"ymfm"/s for s in ("ymfm_adpcm.c","ymfm_opn.c","ymfm_ssg.c")]
files += [src/"m68k/m68kops.c",src/"z80/z80.c",deps/"miniz/miniz.c",deps/"speex/resample.c"]
includes = (src,src/'m68k',deps,deps/'miniz',deps/'libretro-common/include',kit,kit/'build')
subprocess.run(["gcc","-fPIC","-Wl,-Bsymbolic","-D__declspec(x)=","-march=native","-shared",
                "-O2","-fno-strict-aliasing","-Wno-unused-result","-o",work/'first.dll',
                *files,"-lm",*["-I"+str(x) for x in includes]],check=True)
