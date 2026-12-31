#!/usr/bin/env python3
"""Linux: one logical CPU and low priority, inherited by the command and its children."""
import os, sys, shutil
if len(sys.argv) < 2:
    raise SystemExit('usage: python3 tools/light26.py bash tools/build.sh 26')
cpu=min(os.sched_getaffinity(0))
os.sched_setaffinity(0,{cpu})
if os.nice(0)<17:
    os.nice(17-os.nice(0))
for key in ('OPENBLAS_NUM_THREADS','OMP_NUM_THREADS','RAYON_NUM_THREADS','CARGO_BUILD_JOBS','RUST_TEST_THREADS'):
    os.environ[key]='1'
os.environ['MAKEFLAGS']='-j1'
args=sys.argv[1:]
if shutil.which('ionice'):
    args=['ionice','-c3','-t','--',*args]
os.execvp(args[0],args)
