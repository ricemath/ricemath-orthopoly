"""Reference values for the Zernike polynomials (route O); shares no code with the crate.

Writes tests/fixtures/zernike.tsv and adds its lines to tests/fixtures/MANIFEST.
Run from the repository root:
    nice -n 10 python3 -I tools/oracle/gen_zernike.py --date YYYY-MM-DD

Definition used (no Jacobi recurrence, no library special function): the radial polynomial from
its explicit factorial sum with exact integer coefficients,
    R_n^a(r) = sum_s (-1)^s (n-s)! / (s! ((n+a)/2-s)! ((n-a)/2-s)!) r^(n-2s),
evaluated and differentiated in exact rational arithmetic (`fractions.Fraction`) at binary
fractions r, and in mpmath at 60 digits at other points. The full polynomial is R cos(a t) or
R sin(a t); the Cartesian derivatives use the chain rule in r and t. The mean square over the
disc is the exact rational integral of R^2 r dr times the angular average.
Rows: `rad` n a rho R dR (exact rationals, printed at 30 digits); `xy` n m x y then six values
(unit: Z, Zx, Zy; orthonormal: Z, Zx, Zy); `ms` n m value (mean square of the unit term).
"""

import argparse
import hashlib
import pathlib
import sys
from fractions import Fraction
from math import factorial
from typing import Any

import mpmath
from mpmath import mpf

MP = Any  # an mpmath number

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "fixtures" / "zernike.tsv"
MANIFEST = ROOT / "tests" / "fixtures" / "MANIFEST"

RHOS = [Fraction(k, 16) for k in range(17)]
POINTS = [
    ("0.5", "0.25"),
    ("-0.375", "0.625"),
    ("0.125", "-0.75"),
    ("0.75", "0"),
    ("0", "-0.5"),
    ("-0.625", "-0.25"),
    ("0.0009765625", "0.5"),
]
ORDERS = [*range(11), 20, 31]


def radial_coeffs(n: int, a: int) -> dict[int, int]:
    """Exact integer coefficients {power: coefficient} of R_n^a."""
    out: dict[int, int] = {}
    for s in range((n - a) // 2 + 1):
        num = (-1) ** s * factorial(n - s)
        den = factorial(s) * factorial((n + a) // 2 - s) * factorial((n - a) // 2 - s)
        out[n - 2 * s] = num // den
    return out


def eval_exact(c: dict[int, int], r: Fraction) -> tuple[Fraction, Fraction]:
    """Return R(r) and R'(r) in exact arithmetic."""
    v = Fraction(0)
    d = Fraction(0)
    for p, k in c.items():
        v += k * r**p
        if p > 0:
            d += k * p * r ** (p - 1)
    return v, d


def eval_mp(c: dict[int, int], r: MP) -> tuple[MP, MP]:
    """Return R(r) and R'(r) in mpmath."""
    v = sum(mpf(k) * r**p for p, k in c.items())
    d = sum(mpf(k * p) * r ** (p - 1) for p, k in c.items() if p > 0)
    return v, d


def frac_str(q: Fraction) -> str:
    """Format an exact rational at 30 digits."""
    if q == 0:
        return "0"
    return str(mpmath.nstr(mpf(q.numerator) / mpf(q.denominator), 30, min_fixed=1, max_fixed=0))


def fmt(v: MP) -> str:
    """Format a value with 30 digits."""
    return str(mpmath.nstr(v, 30, min_fixed=1, max_fixed=0)) if v != 0 else "0"


def terms() -> list[tuple[int, int]]:
    """All (n, m) of the fixture orders (m from -n to n in steps of 2, then thinned for big n)."""
    out = []
    for n in ORDERS:
        ms = range(-n, n + 1, 2)
        if n > 10:
            ms = [m for m in ms if abs(m) in (0, 1, 2, n - 2, n - 1, n)]
        out.extend((n, m) for m in ms)
    return out


def mean_square(c: dict[int, int], a: int) -> Fraction:
    """Exact mean square over the disc of the unit-normalised term."""
    integral = Fraction(0)
    for p, k in c.items():
        for q, h in c.items():
            integral += Fraction(k * h, p + q + 2)
    return 2 * integral * (1 if a == 0 else Fraction(1, 2))


def xy_row(n: int, m: int, xs: str, ys: str) -> list:
    """One `xy` row: values and Cartesian derivatives, unit then orthonormal."""
    a = abs(m)
    c = radial_coeffs(n, a)
    x, y = mpf(xs), mpf(ys)
    r = mpmath.sqrt(x * x + y * y)
    t = mpmath.atan2(y, x)
    rv, rd = eval_mp(c, r)
    if m >= 0:
        tv, td = mpmath.cos(a * t), -a * mpmath.sin(a * t)
    else:
        tv, td = mpmath.sin(a * t), a * mpmath.cos(a * t)
    zr, zt = rd * tv, rv * td
    zx = zr * mpmath.cos(t) - zt * mpmath.sin(t) / r
    zy = zr * mpmath.sin(t) + zt * mpmath.cos(t) / r
    z = rv * tv
    nf = mpmath.sqrt(mpf((1 if a == 0 else 2) * (n + 1)))
    vals = [z, zx, zy, z * nf, zx * nf, zy * nf]
    return ["xy", n, m, xs, ys] + [fmt(v) for v in vals]


def rows() -> list[list]:
    """Return the fixture rows."""
    out: list[list] = []
    with mpmath.workdps(60):
        for n, m in terms():
            a = abs(m)
            c = radial_coeffs(n, a)
            if m >= 0:
                for r in RHOS:
                    v, d = eval_exact(c, r)
                    out.append(["rad", n, a, str(float(r)), frac_str(v), frac_str(d)])
            for xs, ys in POINTS:
                out.append(xy_row(n, m, xs, ys))
            out.append(["ms", n, m, "0", frac_str(mean_square(c, a)), "0"])
    return out


def update_manifest(rows_count: int) -> None:
    """Write the MANIFEST lines (hash, row count, path) of this fixture and generator."""
    drop = ("zernike.tsv", "gen_zernike.py")
    keep = [ln for ln in MANIFEST.read_text(encoding="utf-8").splitlines() if not ln.endswith(drop)]
    for path, count in ((OUT, rows_count), (pathlib.Path(__file__).resolve(), 0)):
        rel = path.relative_to(ROOT).as_posix()
        keep.append(f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {count}  {rel}")
    MANIFEST.write_text("\n".join(keep) + "\n", encoding="utf-8")


def main() -> None:
    """Write the fixture and the MANIFEST lines."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    args = ap.parse_args()
    body = ["kind\tn\tm\tx\ty\tv1\tv2\tv3\tv4\tv5\tv6"]
    # every row has the width of the header (the Ada and Go readers need it); NA fills the rest
    width = len(body[0].split("\t"))
    body.extend("\t".join([*map(str, r), *["NA"] * (width - len(r))]) for r in rows())
    header = (
        "# generator: tools/oracle/gen_fixtures.py (extension tools/oracle/gen_zernike.py) "
        f"date {args.date}; python {sys.version.split()[0]}; mpmath {mpmath.__version__}; "
        "precision 60 digits; exact rational arithmetic for rad and ms; "
        "rad: columns 3..5 are rho, R, dR/drho (m column holds |m|); "
        "xy: columns 3,4 are x, y, then unit Z Zx Zy and orthonormal Z Zx Zy; "
        "ms: column 4 is the mean square of the unit term"
    )
    OUT.write_text(header + "\n" + "\n".join(body) + "\n", encoding="utf-8")
    update_manifest(len(body) - 1)
    print(f"wrote {len(body) - 1} rows")


if __name__ == "__main__":
    main()
