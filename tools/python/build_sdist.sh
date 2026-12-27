#!/usr/bin/env bash
# Build the pyrmathorthopoly source package into the folder given as $1.
# python/ keeps copies of the licence files for the wheel. The source package gets the same files
# from the root crate, and maturin refuses duplicate paths, so the copies move aside for the build.
# MATURIN names the maturin command (default: maturin).
set -euo pipefail
out=${1:?usage: build_sdist.sh <output folder>}
root=$(cd "$(dirname "$0")/../.." && pwd)
mkdir -p "$out"
out=$(cd "$out" && pwd)
aside=$(mktemp -d)
restore() {
  for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
    if [ -f "$aside/$f" ]; then mv "$aside/$f" "$root/python/$f"; fi
  done
}
trap restore EXIT
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ -f "$root/python/$f" ]; then mv "$root/python/$f" "$aside/$f"; fi
done
cd "$root/python"
${MATURIN:-maturin} sdist --out "$out"
# The root crate keeps vendor/ out of its package; the patch of ricemath-core needs the checked copy.
python3 -I "$root/tools/python/add_vendor_to_sdist.py" "$root" "$out"
