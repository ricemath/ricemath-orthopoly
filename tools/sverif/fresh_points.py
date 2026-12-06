"""Fresh oracle points for SVERIF: inputs that are not in tests/fixtures/.

Run: python3 tools/sverif/fresh_points.py [--upstream-src PATH] (needs mpmath; numpy and scipy for
route X). Imports tools/oracle/families.py (route O definitions, not changed). Writes
tests/sverif/generated/fresh_points.tsv: function, n, a, b, x, o (17 digits), d, mag, dmag, x_ref.
Every x is exactly representable in f32, so one row serves f32 and f64. Evaluation functions only.
"""

import argparse
import datetime
import math
import random
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import families  # noqa: E402
import mpmath  # noqa: E402

# function: (family, parameter count, scipy name, has a, has b)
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
    return struct.unpack("f", struct.pack("f", v))[0]


def fixture_keys() -> set:
    keys = set()
    for name in ("eval.tsv", "eval_f32.tsv"):
        for line in (ROOT / "tests" / "fixtures" / name).read_text().splitlines():
            f = line.split("\t")
            if line.startswith("#") or len(f) < 5 or f[0] == "function":
                continue
            for rnd in (float, f32):
                try:
                    keys.add((f[0], int(f[1]), f[2], f[3], rnd(float(f[4]))))
                except ValueError:
                    pass
    return keys


def candidates(fn: str, n: int, rng: random.Random) -> list[float]:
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


def param(fn: str, rng: random.Random) -> tuple:
    if fn == "gen_laguerre_l":
        return (rng.choice([0.5, 1.25, 2.75, -0.5]), None)
    if fn == "gegenbauer_c":
        return (rng.choice([0.25, 0.75, 1.5, 3.25]), None)
    if fn == "jacobi_p":
        return (rng.choice([0.5, 1.5, -0.25]), rng.choice([0.75, -0.5, 2.5]))
    return (None, None)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    args = ap.parse_args()
    if args.upstream_src:
        sys.path.insert(0, args.upstream_src)
    try:
        import scipy
        import scipy.special as sp
        up = scipy.__version__
    except ImportError:
        sp, up = None, "none"
    mpmath.mp.dps = 60
    rng = random.Random(20261206)
    seen = fixture_keys()
    out = [f"# generator: tools/sverif/fresh_points.py {datetime.date.today()} mpmath "
           f"{mpmath.__version__} upstream {up}",
           "function\tn\ta\tb\tx\to\td\tmag\tdmag\tx_ref"]
    for fn, (fam, sname, npar) in FUNCS.items():
        got = 0
        for _ in range(200):
            n = rng.choice(ORDERS)
            a, b = param(fn, rng)
            if fn == "laguerre_l":
                a = 0.0
            for x0 in candidates(fn, n, rng):
                x = f32(x0)
                key = (fn, n, "-" if a is None else None, None, x)
                if any(k[0] == fn and k[1] == n and k[4] == x for k in seen):
                    continue
                seen.add((fn, n, "-", "-", x))
                am = None if a is None else mpmath.mpf(a)
                bm = None if b is None else mpmath.mpf(b)
                p, d, m, md = families.run(fam, n, mpmath.mpf(x), am, bm, mpmath.mpf(1))
                v = p[n]
                if max(m[n], md[n]) > 1e28 or abs(v) < 1e-30:
                    continue
                ref = "-"
                if sp is not None:
                    args_ = {0: (n, x), 1: (n, a, x), 2: (n, a, b, x)}[npar]
                    ref = repr(float(getattr(sp, sname)(*args_)))
                    if abs(float(ref) - float(v)) > 1e-9 * float(m[n]):
                        ref = "-"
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
    (ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv").write_text("\n".join(out) + "\n")
    print(len(out) - 2, "rows")


if __name__ == "__main__":
    main()
