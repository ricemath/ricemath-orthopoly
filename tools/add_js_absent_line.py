"""One-time edit: add the 'Not in this language' line of the C uncertainty names to the JS README generator."""
import re
from pathlib import Path

line = next(l for l in Path("java/README.md").read_text().splitlines() if l.startswith("Not in this language: chebyshev_t_u"))
p = Path("wasm/tests/build_readme.mjs")
s = p.read_text()
key = "## Release notes\n\n${jsNotes}"
assert key in s
if line in s:
    raise SystemExit(0)
add = "Measured inputs use the same function names, as described above, so the separate C names have no JavaScript function.\n\n" + line + "\n\n"
p.write_text(s.replace(key, add + key, 1))
