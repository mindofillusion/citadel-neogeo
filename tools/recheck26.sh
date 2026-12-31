#!/usr/bin/env bash
# Reuse campaign evidence only when the WHOLE cartridge is identical.
set -euo pipefail
unset PYTHONOPTIMIZE
root=$(cd "$(dirname "$0")/.." && pwd)
build=$(realpath "${1:?build directory}")
prev=$(realpath "${2:?Citadel 25 directory}")
work=$(mktemp -d "$build/tmp/tnr26.XXXXXXXX")
echo "Validation directory: $work"
(cd "$prev"; echo '210f0395b3502e8e9d198e229bf6912b066a9be9e1c55c8ee81e28439a6dd20f  Citadel-25-traces.zip' | sha256sum -c -)
for n in 25 26; do
    folder=$prev
    if [[ $n == 26 ]];then folder=$build;fi
    (cd "$folder"; grep -F "  Citadel-$n-IR68.neo" "$root/SHA256SUMS.txt" | sha256sum -c -)
done
cmp "$prev/Citadel-25-IR68.neo" "$build/Citadel-26-IR68.neo"
cmp "$build/Citadel-26-IR68.neo" "$build/tmp/ir68_fps/demo.neo"
cmp "$build/tmp/ir68_fps/detail26.csv" "$root/validation/ir68-26-detail.csv"
unzip -q "$prev/Citadel-25-traces.zip" -d "$work"
python3 -B "$root/tools/test_qualify.py"
python3 -B "$root/tools/test_qualify23.py"
python3 -B "$root/tools/qualify25.py" "$work"
python3 -B "$root/tools/check_generic25.py" "$work" "$work/verified.csv"
cmp "$work/verified.csv" "$root/validation/ir68-25-generic-all.csv"
echo 'Verified archived campaign and generic traces, no new campaign emulation.'
