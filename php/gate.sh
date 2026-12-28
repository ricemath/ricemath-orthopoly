#!/usr/bin/env bash
# Gate of the PHP package: generator check, syntax, tests, and the example of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP: PHP 8.2 or later is needed, found $(php -r 'echo PHP_VERSION;')" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "PHP: the extension ffi is not loaded" >&2; exit 1; }

OUT=target/php
python3 -I tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-orthopoly-capi
rm -rf "$OUT"
mkdir -p "$OUT/example"
cargo run --offline --locked --quiet -p ricemath-orthopoly-wasm --example fixture_results > "$OUT/fixture_results.tsv"

for f in php/src/*.php php/tests/*.php; do php -l "$f" >/dev/null; done

export RICEMATH_ORTHOPOLY_LIB="$PWD/target/release/libricemath_orthopoly_capi.so"
run_php() { php -d ffi.enable=1 -d precision=14 -d error_reporting=-1 -d display_errors=stderr "$@"; }
run_php php/tests/coverage.php capi/include php/src php/not-in-this-package.tsv
run_php php/tests/replay.php "$OUT/fixture_results.tsv" capi/include
run_php php/tests/errors.php
run_php php/tests/loader.php
run_php php/tests/page.php php/README.md

# The example of the page: take the code and the output from the page, run it, compare.
python3 -I - "$OUT" <<'PY'
import re
import sys
from pathlib import Path

out = Path(sys.argv[1])
text = Path("php/README.md").read_text(encoding="utf-8")
m = re.search(r"## Example\n.*?```php\n(.*?)```.*?\nOutput:\n\n```text\n(.*?)```", text, re.S)
if not m:
    raise SystemExit("php/README.md: no example with an output")
(out / "example/example.php").write_text(m.group(1), encoding="utf-8")
(out / "example/expected.txt").write_text(m.group(2), encoding="utf-8")
PY
# The page loads the package with Composer; here a small file does the same.
mkdir -p "$OUT/example/vendor"
printf '<?php\nrequire "%s/php/src/autoload.php";\n' "$PWD" > "$OUT/example/vendor/autoload.php"
php -l "$OUT/example/example.php" >/dev/null
run_php "$OUT/example/example.php" > "$OUT/example/actual.txt"
diff "$OUT/example/expected.txt" "$OUT/example/actual.txt" || { echo "PHP: the example of the page gives another output" >&2; exit 1; }
echo "PHP: all checks passed"
