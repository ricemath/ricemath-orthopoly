#!/usr/bin/env bash
# Gate of the Visual Basic package: build, tests and the example of the page.
set -euo pipefail
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
cd "$(dirname "${BASH_SOURCE[0]}")/.."
echo "== Visual Basic =="
cargo build --release --offline --locked -p ricemath-orthopoly-capi
LIB="$PWD/target/release/libricemath_orthopoly_capi.so"
mkdir -p target/vb/nosrc
# Same replay data as the C# step of tools/gate.sh, written here.
cargo run --offline --locked --quiet -p ricemath-orthopoly-wasm --example fixture_results > target/vb/fixture_results.tsv
for p in vb/tests/RiceMath.Orthopoly.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet build "$p" -c Release -warnaserror --no-incremental -nologo -v quiet -p:RestoreSources="$PWD/target/vb/nosrc"
done
RICEMATH_ORTHOPOLY_LIB="$LIB" dotnet target/vb/bin/RiceMath.Orthopoly.Vb.Tests/Release/net10.0/RiceMath.Orthopoly.Vb.Tests.dll \
  target/vb/fixture_results.tsv tests/data/uncertain_reference.tsv vb/README.md
# The example and its output come from the page.
python3 -I - "$PWD" <<'PY'
import re, sys
from pathlib import Path
root = Path(sys.argv[1])
text = (root / "vb/README.md").read_text(encoding="utf-8")
code = re.search(r"## Example\n+```vb\n(.*?)```\n+Output:\n+```text\n(.*?)```", text, re.DOTALL)
if not code:
    sys.exit("vb/README.md: no example with its output")
(root / "target/vb/example_page.out").write_text(code.group(2), encoding="utf-8")
if code.group(1).strip() != (root / "vb/example/Program.vb").read_text(encoding="utf-8").strip():
    sys.exit("vb/README.md: the example of the page differs from vb/example/Program.vb")
PY
RICEMATH_ORTHOPOLY_LIB="$LIB" dotnet target/vb/bin/Example/Release/net10.0/Example.dll > target/vb/example_run.out
diff target/vb/example_page.out target/vb/example_run.out
echo "Visual Basic: tests and example passed"
