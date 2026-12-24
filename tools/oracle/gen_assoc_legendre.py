"""Reference values for the associated Legendre functions (route O); shares no code with the crate.

Writes tests/fixtures/assoc_legendre.tsv and adds its lines to tests/fixtures/MANIFEST.
Run from the repository root: nice -n 10 python3 -I tools/oracle/gen_assoc_legendre.py --date YYYY-MM-DD

Definition used (no recurrence of the crate, no library special function): the Legendre polynomial
from its explicit sum with exact integer coefficients, differentiated m times with exact integers,
then P_l^m(cos t) = (-1)^m sin(t)^m Q^(m)(cos t) with the Condon-Shortley phase. The three
normalisations are the factorial formulas. The angle derivative is mpmath's numerical derivative
of that expression at high precision (so it does not use the derivative identity of the crate).
Rows: `val` rows have x = k / 2^j exactly (a binary fraction, exact in f32 and f64); `dth` rows
have theta = a binary fraction, or the token `0` or `pi`.
"""

import argparse
import hashlib
import pathlib
import sys
from math import comb

import mpmath
from mpmath import mp, mpf

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "fixtures" / "assoc_legendre.tsv"
MANIFEST = ROOT / "tests" / "fixtures" / "MANIFEST"
NA = "NA"

X_LOW = ["0", "0.5", "-0.75", "0.125", "-0.9375", "0.999755859375"]
X_HIGH = ["0.99999904632568359375", "0.5", "-0.9375", "0.75"]
THETA_LOW = ["0", "0.5", "1", "1.5", "2.5", "pi"]
THETA_HIGH = ["0.0009765625", "0.5", "1.5", "pi"]
SMALL_L = [0, 1, 2, 3, 5, 8, 13, 20]
MID = {50: [0, 1, 2, 10, 25, 50], 200: [0, 1, 3, 50, 100, 200]}
HIGH = {2000: [0, 1, 2, 100]}


def poly_derivative(l, m):
    """Integer-over-2^l coefficients of the m-th derivative of P_l: {power: numerator}."""
    coeffs = {}
    for k in range(l // 2 + 1):
        p = l - 2 * k
        c = (-1) ** k * comb(l, k) * comb(2 * l - 2 * k, l)
        if p < m:
            continue
        for j in range(m):
            c *= p - j
        coeffs[p - m] = c
    return coeffs, l


def make_plain(l, m):
    """Return a function t -> P_l^m(cos t) with the Condon-Shortley phase, in mpmath."""
    coeffs, shift = poly_derivative(l, m)

    def f(t):
        x = mpmath.cos(t)
        total = mpf(0)
        for p, c in coeffs.items():
            total += c * x**p
        return (-1) ** m * mpmath.sin(t) ** m * total / mpf(2) ** shift

    return f


def factors(l, m):
    ratio = mpmath.factorial(l - m) / mpmath.factorial(l + m)
    ortho = mpmath.sqrt((2 * l + 1) / (4 * mp.pi) * ratio)
    schmidt = mpmath.sqrt((1 if m == 0 else 2) * ratio)
    return mpf(1), ortho, schmidt


def parse_theta(s):
    return mp.pi if s == "pi" else mpf(s)


def fmt(v):
    if abs(v) > mpf(10) ** 290:
        return NA
    return mpmath.nstr(v, 30, min_fixed=1, max_fixed=0) if v != 0 else "0"


def set_precision(l, m):
    digits = len(str(max(abs(c) for c in poly_derivative(l, m)[0].values() or [1])))
    return 80 + int(0.7 * l) + digits


def rows():
    cases = [(l, m, X_LOW, THETA_LOW) for l in SMALL_L for m in range(l + 1)]
    cases += [(l, m, X_HIGH, THETA_HIGH) for l, ms in (MID | HIGH).items() for m in ms]
    for l, m, xs, thetas in cases:
        with mpmath.workdps(set_precision(l, m)):
            f = make_plain(l, m)
            norms = factors(l, m)
            for xs_ in xs:
                x = mpf(xs_)
                t = mpmath.acos(x)
                v = f(t)
                yield ["val", l, m, xs_] + [fmt(v * n) for n in norms]
            for ts in thetas:
                t = parse_theta(ts)
                d = mpmath.diff(f, t)
                yield ["dth", l, m, ts] + [fmt(d * n) for n in norms]


def update_manifest(rows_count):
    lines = MANIFEST.read_text(encoding="utf-8").splitlines()
    keep = [ln for ln in lines if not ln.endswith(("assoc_legendre.tsv", "gen_assoc_legendre.py"))]
    for path, count in ((OUT, rows_count), (pathlib.Path(__file__).resolve(), 0)):
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        keep.append(f"{digest}  {count}  {path.relative_to(ROOT).as_posix()}")
    MANIFEST.write_text("\n".join(keep) + "\n", encoding="utf-8")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    args = ap.parse_args()
    body = ["kind\tl\tm\targ\tplain\torthonormal\tschmidt"]
    for r in rows():
        body.append("\t".join(str(c) for c in r))
    header = (
        "# generator: tools/oracle/gen_fixtures.py (extension tools/oracle/gen_assoc_legendre.py) "
        f"date {args.date}; python {sys.version.split()[0]}; mpmath {mpmath.__version__}; "
        "precision 80+ digits (set per degree); values carry the Condon-Shortley phase; "
        "val: arg = x, dth: arg = theta (derivative in theta); NA = beyond f64 range"
    )
    OUT.write_text(header + "\n" + "\n".join(body) + "\n", encoding="utf-8")
    update_manifest(len(body) - 1)
    print(f"wrote {len(body) - 1} rows")


if __name__ == "__main__":
    main()
