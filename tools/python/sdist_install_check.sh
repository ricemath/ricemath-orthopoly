#!/usr/bin/env bash
# Install the pyrmathorthopoly source package in a new virtual environment and replay the fixtures.
# usage: sdist_install_check.sh <folder with the .tar.gz> <replay results file>
# The package holds no built C library: the ctypes layer must load the C exports from the module file.
set -euo pipefail
dir=${1:?usage: sdist_install_check.sh <folder with the .tar.gz> <results file>}
results=$(realpath "${2:?results file missing}")
root=$(cd "$(dirname "$0")/../.." && pwd)
archive=$(realpath "$(ls "$dir"/*.tar.gz | head -n 1)")
work=$(mktemp -d)
unset RICEMATH_ORTHOPOLY_LIB PYTHONPATH
export PYTHONDONTWRITEBYTECODE=1
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python.exe"
if "$py" -c 'import maturin' 2>/dev/null; then
  "$py" -m pip install -q --no-deps --no-build-isolation "$archive"
else
  # maturin is a program here and no Python module: build the wheel from the unpacked archive.
  mkdir "$work/src"
  python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' "$archive" "$work/src"
  (cd "$work/src"/*/ && CARGO_TARGET_DIR="$work/target" maturin build --release --offline -i "$py" --out "$work/wheels")
  "$py" -m pip install -q --no-deps --no-index --find-links "$work/wheels" pyrmathorthopoly
fi
cd "$work"
"$py" -I - <<'PY'
import importlib.util
import pathlib
import sys

spec = importlib.util.find_spec("pyrmathorthopoly")
package = pathlib.Path(spec.origin).parent
if (package / "_lib").exists():
    sys.exit(f"_lib exists in the install: {package / '_lib'}")
if "site-packages" not in str(package):
    sys.exit(f"the package is not the installed one: {package}")
from pyrmathorthopoly import _native

module = importlib.util.find_spec("pyrmathorthopoly._native_pyo3").origin
if pathlib.Path(_native.LIB._name).resolve() != pathlib.Path(module).resolve():
    sys.exit(f"the ctypes layer loaded {_native.LIB._name}, not the module file {module}")
print("ctypes layer loaded the module file", module)
PY
RICEMATH_ORTHOPOLY_TRANSCRIPT="$results" "$py" -m pytest -q -p no:cacheprovider "$root/python/tests/test_replay.py"
