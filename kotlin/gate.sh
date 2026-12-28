#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, compile, tests, and the example of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "Kotlin: javac is not installed" >&2; exit 1; }
command -v java >/dev/null 2>&1 || { echo "Kotlin: java is not installed" >&2; exit 1; }
KOTLINC_REAL="$(readlink -f "$(command -v kotlinc)")"
STDLIB="$(dirname "$KOTLINC_REAL")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || { echo "Kotlin: kotlin-stdlib.jar is not in $(dirname "$KOTLINC_REAL")/../lib" >&2; exit 1; }

OUT=target/kotlin
SRC=kotlin/src/main/kotlin/com/ricemath/orthopoly/kotlin
python3 -I tools/gen_kotlin.py --check

cargo build --release --offline --locked -p ricemath-orthopoly-capi
rm -rf "$OUT"
mkdir -p "$OUT/java" "$OUT/classes" "$OUT/test" "$OUT/example"
cargo run --offline --locked --quiet -p ricemath-orthopoly-wasm --example fixture_results > "$OUT/fixture_results.tsv"

javac --release 22 -d "$OUT/java" java/src/main/java/com/ricemath/orthopoly/*.java
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/classes" "$SRC"/*.kt
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/classes" -d "$OUT/test" kotlin/src/test/kotlin/*.kt

CP="$OUT/java:$OUT/classes:$OUT/test:$OUT/example:$STDLIB"
run_java() {
  java --enable-native-access=ALL-UNNAMED \
    -Dricemath.orthopoly.lib="$PWD/target/release/libricemath_orthopoly_capi.so" -cp "$CP" "$@"
}
run_java TestMainKt coverage capi/include "$SRC" kotlin/not-in-this-package.tsv
run_java TestMainKt replay "$OUT/fixture_results.tsv"
run_java TestMainKt errors
run_java TestMainKt page kotlin/README.md

# The example of the page: take the code and the output from the page, run it, compare.
python3 -I - "$OUT" <<'PY'
import re
import sys
from pathlib import Path

out = Path(sys.argv[1])
text = Path("kotlin/README.md").read_text(encoding="utf-8")
m = re.search(r"## Example\n.*?```kotlin\n(.*?)```.*?\nOutput:\n\n```text\n(.*?)```", text, re.S)
if not m:
    raise SystemExit("kotlin/README.md: no example with an output")
(out / "example").mkdir(exist_ok=True)
(out / "example/Example.kt").write_text(m.group(1), encoding="utf-8")
(out / "example/expected.txt").write_text(m.group(2), encoding="utf-8")
PY
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/classes" -d "$OUT/example" "$OUT/example/Example.kt"
run_java ExampleKt > "$OUT/example/actual.txt"
diff "$OUT/example/expected.txt" "$OUT/example/actual.txt" || { echo "Kotlin: the example of the page gives another output" >&2; exit 1; }
echo "Kotlin: all checks passed"
