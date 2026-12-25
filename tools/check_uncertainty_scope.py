"""Gate check: each function that docs/uncertainty-scope.md names as in scope has a C uncertainty form.

For a plain function `module::name` (module other than `uncertain`) marked "in scope", the C headers
must declare `rm_orthopoly_<name>_propagate` and `_propagate_f32` (ricemath_orthopoly_uncertain.h) and
`rm_orthopoly_<name>_u` and `rm_orthopoly_<name>_f32_u` (ricemath_orthopoly_measured.h).
Run: python3 -I tools/check_uncertainty_scope.py [--self-test]
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ROW = re.compile(r"^\| `(\w+)::(\w+)` \| in scope \|", re.MULTILINE)


def in_scope(page: str) -> list[str]:
    """Names of the plain functions that the page puts in scope."""
    return [n for m, n in ROW.findall(page) if m != "uncertain"]


def missing(page: str, uncertain_h: str, measured_h: str) -> list[str]:
    """Return the C symbols that the page requires and the headers do not declare."""
    out = []
    for name in in_scope(page):
        for text, suffixes in ((uncertain_h, ("_propagate", "_propagate_f32")), (measured_h, ("_u", "_f32_u"))):
            for s in suffixes:
                sym = f"rm_orthopoly_{name}{s}" if not s.startswith("_f32_u") else f"rm_orthopoly_{name}_f32_u"
                if not re.search(rf"\b{sym}\(", text):
                    out.append(sym)
    return out


def main() -> int:
    page = (ROOT / "docs/uncertainty-scope.md").read_text()
    uh = (ROOT / "capi/include/ricemath_orthopoly_uncertain.h").read_text()
    mh = (ROOT / "capi/include/ricemath_orthopoly_measured.h").read_text()
    if "--self-test" in sys.argv:
        names = in_scope(page)
        assert "recurrence_coefficients" in names and len(names) > 10, "page parse"
        assert not missing(page, uh, mh), "the headers must pass before the self-test"
        broken = uh.replace("rm_orthopoly_recurrence_coefficients_propagate(", "rm_orthopoly_removed(")
        assert missing(page, broken, mh) == ["rm_orthopoly_recurrence_coefficients_propagate"], "removal must fail"
        print("check_uncertainty_scope: self-test ok")
        return 0
    bad = missing(page, uh, mh)
    for sym in bad:
        print(f"check_uncertainty_scope: in scope but not in the C headers: {sym}", file=sys.stderr)
    if not bad:
        print(f"check_uncertainty_scope: {len(in_scope(page))} functions have C uncertainty forms")
    return 1 if bad else 0


sys.exit(main())
