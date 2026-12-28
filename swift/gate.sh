#!/usr/bin/env bash
# Gate of the Swift package: build the C library, generate-check, test, run the example.
set -euo pipefail
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
here="${BASH_SOURCE[0]%/*}"; [ "$here" = "${BASH_SOURCE[0]}" ] && here=.
cd "$here/.."
fail() { echo "Swift gate: $*" >&2; exit 1; }

python3 -I tools/gen_swift.py --check || fail "generated files differ"

cargo build --release --offline --locked -p ricemath-orthopoly-capi
LIB="$PWD/target/release"
[ -f "$LIB/libricemath_orthopoly_capi.so" ] || fail "the C library was not built"

mkdir -p target/swift
cargo run --offline --locked --quiet -p ricemath-orthopoly-wasm --example fixture_results \
  > target/swift/fixture_results.tsv
[ -s target/swift/fixture_results.tsv ] || fail "the replay data is empty"

LINK=(-Xlinker -L"$LIB" -Xlinker -rpath -Xlinker "$LIB")
export RICEMATH_REPLAY="$PWD/target/swift/fixture_results.tsv"
OUT=$(swift test --package-path swift --scratch-path "$PWD/target/swift" \
  -Xswiftc -warnings-as-errors "${LINK[@]}" 2>&1) || { printf '%s\n' "$OUT"; fail "swift test failed"; }
printf '%s\n' "$OUT"
EXEC=$(printf '%s\n' "$OUT" | sed -n 's/.*Executed \([0-9][0-9]*\) tests\{0,1\}.*/\1/p' | tail -1)
[ -n "$EXEC" ] && [ "$EXEC" -gt 0 ] || fail "no test was executed"
if printf '%s\n' "$OUT" | grep -qi "skipped"; then fail "a test was skipped"; fi
if printf '%s\n' "$OUT" | grep -q "warning:"; then fail "the build gave a warning"; fi

swift build --package-path swift --scratch-path "$PWD/target/swift" \
  -Xswiftc -warnings-as-errors "${LINK[@]}" --product RiceMathOrthopolyExample >/dev/null
BIN=$(find target/swift -name RiceMathOrthopolyExample -type f -perm -u+x | head -1)
[ -n "$BIN" ] || fail "the example program was not built"
python3 -I - "$BIN" <<'PY' || fail "the example output differs from the page"
import re
import subprocess
import sys
from pathlib import Path

page = Path("swift/README.md").read_text(encoding="utf-8")
m = re.search(r"<!-- example:begin -->.*?```swift\n(.*?)```.*?```text\n(.*?)```", page, re.S)
if not m:
    sys.exit("the page has no example and output")
code = Path("swift/Sources/RiceMathOrthopolyExample/main.swift").read_text(encoding="utf-8")
if code.strip() != m.group(1).strip():
    sys.exit("the example on the page is not the example program")
got = subprocess.run([sys.argv[1]], capture_output=True, text=True, check=True).stdout
if got.strip() != m.group(2).strip():
    sys.exit("output differs:\n" + got)
PY
echo "Swift gate: ok ($EXEC tests)"
