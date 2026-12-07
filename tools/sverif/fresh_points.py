"""Fresh oracle points for SVERIF: inputs that are not in tests/fixtures/.

Run: python3 -I tools/sverif/fresh_points.py [--check] [--upstream-src PATH].
Needs mpmath and numpy; scipy for route X. Imports tools/oracle/families.py (not changed). Writes
tests/sverif/generated/fresh_points.tsv: function, n, a, b, x, o (17 digits), d, mag, dmag, x_ref.
Every x is exactly representable in f32, so one row serves f32 and f64.
With --tables it writes nothing and prints the FRESH_TABLES rows of tests/sverif.rs: recurrence
coefficients (O9), remaining Gauss rules (O7), arbitrary positive-beta Jacobi matrices (O7 form),
Legendre and Chebyshev series (O10) and distinct discrete measures (O11), from mpmath at 60 digits.
"""

import argparse
import datetime as dt
import importlib
import math
import struct
import sys
from pathlib import Path
from types import ModuleType

import mpmath
import numpy as np

ROOT = Path(__file__).resolve().parents[2]

# function: (family, scipy name, parameter count)
FUNCS = {
    "legendre_p": ("legendre", "eval_legendre", 0),
    "chebyshev_t": ("chebyshev_t", "eval_chebyt", 0),
    "chebyshev_u": ("chebyshev_u", "eval_chebyu", 0),
    "hermite_h": ("hermite_h", "eval_hermite", 0),
    "hermite_he": ("hermite_he", "eval_hermitenorm", 0),
    "laguerre_l": ("laguerre", "eval_laguerre", 0),
    "gen_laguerre_l": ("laguerre", "eval_genlaguerre", 1),
    "gegenbauer_c": ("gegenbauer", "eval_gegenbauer", 1),
    "jacobi_p": ("jacobi", "eval_jacobi", 2),
}
ORDERS = [3, 6, 11, 17, 29, 41]


def f32(v: float) -> float:
    """Round an input to the caller's f32 representation."""
    return struct.unpack("f", struct.pack("f", v))[0]


def fixture_keys() -> set:
    """Collect fixture inputs after rounding to each supported float type."""
    keys = set()
    for name in ("eval.tsv", "eval_f32.tsv"):
        for line in (ROOT / "tests" / "fixtures" / name).read_text().splitlines():
            f = line.split("\t")
            if line.startswith("#") or len(f) < 5 or f[0] == "function":
                continue
            keys.update((f[0], int(f[1]), f[2], f[3], rnd(float(f[4]))) for rnd in (float, f32))
    return keys


def candidates(fn: str, n: int, rng: np.random.Generator) -> list[float]:
    """Interior, near each end of the main range, and each side of the turning point."""
    r = rng.random
    if fn in ("legendre_p", "chebyshev_t", "chebyshev_u", "gegenbauer_c", "jacobi_p"):
        return [r() * 1.6 - 0.8, 1 - r() * 2**-9, -1 + r() * 2**-9, 1 + r() * 2**-6,
                -1 - r() * 2**-6]
    if fn in ("hermite_h", "hermite_he"):
        t = math.sqrt(2 * n + 1) if fn == "hermite_h" else math.sqrt(n + 0.5) * 1.4142
        return [r() * t * 0.5, t * (1 - 0.02 * r()), t * (1 + 0.02 * r()), -t * (1 + 0.02 * r())]
    t = 4 * n + 2
    return [r() * t * 0.5, t * (1 - 0.02 * r()), t * (1 + 0.02 * r()), r() * 0.01]


def param(fn: str, rng: np.random.Generator) -> tuple:
    """Select exactly representable parameters inside the accepted domains."""
    if fn == "gen_laguerre_l":
        return (float(rng.choice([0.5, 1.25, 2.75, -0.5])), None)
    if fn == "gegenbauer_c":
        return (float(rng.choice([0.25, 0.75, 1.5, 3.25])), None)
    if fn == "jacobi_p":
        return (float(rng.choice([0.5, 1.5, -0.25])), float(rng.choice([0.75, -0.5, 2.5])))
    return (None, None)


def _reference(sp: ModuleType | None, sname: str, args: tuple, expected: tuple) -> str:
    if sp is None:
        return "-"
    v, mag = expected
    ref = float(getattr(sp, sname)(*args))
    return repr(ref) if abs(ref - float(v)) <= 1e-9 * float(mag) else "-"


def _rows(families: ModuleType, sp: ModuleType | None) -> list[str]:
    rng = np.random.default_rng(20261206)
    seen = fixture_keys()
    out = []
    for fn, (fam, sname, npar) in FUNCS.items():
        got = 0
        for _ in range(200):
            n = int(rng.choice(ORDERS))
            a, b = param(fn, rng)
            if fn == "laguerre_l":
                a = 0.0
            for x0 in candidates(fn, n, rng):
                x = f32(x0)
                if any(k[0] == fn and k[1] == n and k[4] == x for k in seen):
                    continue
                seen.add((fn, n, "-", "-", x))
                am = None if a is None else mpmath.mpf(a)
                bm = None if b is None else mpmath.mpf(b)
                p, d, m, md = families.run(fam, n, mpmath.mpf(x), am, bm, mpmath.mpf(1))
                v = p[n]
                if max(m[n], md[n]) > 1e28 or abs(v) < 1e-30:
                    continue
                args = {0: (n, x), 1: (n, a, x), 2: (n, a, b, x)}[npar]
                ref = _reference(sp, sname, args, (v, m[n]))
                fa = "-" if a is None else repr(a)
                fb = "-" if b is None else repr(b)
                out.append("\t".join([fn, str(n), fa, fb, repr(x), mpmath.nstr(v, 17),
                                      mpmath.nstr(d[n], 17), mpmath.nstr(m[n], 6),
                                      mpmath.nstr(md[n], 6), ref]))
                got += 1
                if got >= 6:
                    break
            if got >= 6:
                break
    return out


def _check(families: ModuleType, sp: ModuleType | None, upstream: str) -> None:
    """Recompute retained binary inputs without writing or resampling references."""
    lines = (ROOT / "tests/sverif/generated/fresh_points.tsv").read_text().splitlines()
    if len(lines) != 2 + 6 * len(FUNCS):
        message = "expected six retained points per evaluation family"
        raise ValueError(message)
    seen = fixture_keys()
    maximum = 0.0
    for line in lines[2:]:
        f = line.split("\t")
        fn, n, x = f[0], int(f[1]), float(f[4])
        a, b = (None if v == "-" else mpmath.mpf(float(v)) for v in f[2:4])
        fam, sname, npar = FUNCS[fn]
        p, d, mag, dmag = families.run(fam, n, mpmath.mpf(x), a, b, mpmath.mpf(1))
        expected = [mpmath.nstr(p[n], 17), mpmath.nstr(d[n], 17),
                    mpmath.nstr(mag[n], 6), mpmath.nstr(dmag[n], 6)]
        if f[5:9] != expected:
            message = f"{fn} n={n} x={x}: retained oracle digits differ"
            raise ValueError(message)
        if any(k[0] == fn and k[1] == n and k[4] == rnd(x)
               for rnd in (float, f32) for k in seen):
            message = f"{fn} n={n} x={x}: fixture collision"
            raise ValueError(message)
        if sp is not None:
            args = {0: (n, x), 1: (n, float(a or 0), x),
                    2: (n, float(a or 0), float(b or 0), x)}[npar]
            ref = float(getattr(sp, sname)(*args))
            error = abs(ref - float(p[n])) / float(mag[n])
            if not math.isfinite(error) or error > 1e-9:
                message = f"{fn} n={n} x={x}: upstream disagrees"
                raise ValueError(message)
            maximum = max(maximum, error)
    print(f"check: {len(lines) - 2} retained rows match oracle digits; no fixture collisions")
    print(f"precision: {mpmath.mp.dps}; mpmath {mpmath.__version__}; "
          f"numpy {np.__version__}; scipy {upstream}")
    print(f"max scipy discrepancy / magnitude: {maximum}" if sp is not None
          else "SKIPPED: scipy comparison (module unavailable)")


def main() -> None:
    """Write independent evaluation references using the repository oracle definitions."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true", help="verify retained rows without writing")
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--tables", action="store_true", help="print FRESH_TABLES rows")
    args = ap.parse_args()
    if args.tables:
        tables()
        return
    if args.upstream_src:
        sys.path.insert(0, args.upstream_src)
    try:
        scipy = importlib.import_module("scipy")
        sp = importlib.import_module("scipy.special")
        up = scipy.__version__
    except ImportError:
        sp, up = None, "none"
    sys.path.insert(0, str(ROOT / "tools" / "oracle"))
    families = importlib.import_module("families")
    mpmath.mp.dps = 60
    if args.check:
        _check(families, sp, up)
        return
    date = dt.datetime.now(tz=dt.UTC).date()
    out = [(f"# generator: tools/sverif/fresh_points.py {date} mpmath "
            f"{mpmath.__version__} upstream {up}"),
           "function\tn\ta\tb\tx\to\td\tmag\tdmag\tx_ref", *_rows(families, sp)]
    (ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv").write_text("\n".join(out) + "\n")
    print(len(out) - 2, "rows")


if __name__ == "__main__":
    main()
