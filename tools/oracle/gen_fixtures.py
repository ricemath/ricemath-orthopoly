"""Write the fixtures of tests/fixtures/ and their MANIFEST.

Run from the repository root (needs mpmath, numpy and scipy; the gate does not run this file):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Route O: mpmath at DPS digits. Polynomial values from the mpmath functions (legendre,
chebyt, chebyu, hermite, laguerre, gegenbauer, jacobi) and from the recurrence of
families.py in mpmath arithmetic; the run fails when the two differ. Gauss nodes: the zeros
of the monic polynomial, found by Newton iteration in mpmath from a float64 start; weights
from the closed form h_{n-1} / (p_{n-1}(x) p_n'(x)), checked against the Christoffel sum
and against the closed-form moments. Route X: scipy.special at the same inputs (float64).
The tolerance factor k of each row is defined in the RULES text of each file below. Nothing
here calls the crate.
"""

from __future__ import annotations

import argparse
import hashlib
import heapq
import itertools
import math
import os
import sys
import time
import warnings
from pathlib import Path
from typing import TYPE_CHECKING, Literal

from numpy.typing import NDArray

sys.path.insert(0, str(Path(__file__).resolve().parent))

import families
import mpmath
import numpy as np
import scipy
import scipy.special as sp
from mpmath import mpf

if TYPE_CHECKING:
    from collections.abc import Sequence

Number = float | int | mpf | np.floating
Parameter = float | None
Kind = Literal["f64", "f32"]
Rows = list[list[str | None]]
EvalPoint = tuple[str, int, Number, Parameter, Parameter]
GaussCase = tuple[str, str, int, Parameter, Parameter]
OracleValues = tuple[mpf, mpf, mpf, mpf]
GaussValues = tuple[list[mpf], list[mpf], int]
EvalCache = dict[tuple[str, int, Parameter, Parameter, float], OracleValues]
GaussCache = dict[tuple[str, Parameter, Parameter, int], GaussValues]
FloatArray = NDArray[np.float32 | np.float64]
RowSettings = tuple[Kind, list[str], int]
OutputHeader = tuple[str, str, list[str], list[str]]

GENERATOR_VERSION = "1.0"
DPS = 60
EPS = {"f64": 2.0**-52, "f32": 2.0**-23}
DT = {"f64": np.float64, "f32": np.float32}
TMAX = {"f64": 1.7976931348623157e308, "f32": 3.4028234663852886e38}
MAX_ORDER = 1 << 20
X_DROP = 1e-9

# function name: (family, number of parameters used, scipy name)
EVAL = {
    "legendre_p": ("legendre", 0, "eval_legendre"),
    "chebyshev_t": ("chebyshev_t", 0, "eval_chebyt"),
    "chebyshev_u": ("chebyshev_u", 0, "eval_chebyu"),
    "hermite_h": ("hermite_h", 0, "eval_hermite"),
    "hermite_he": ("hermite_he", 0, "eval_hermitenorm"),
    "laguerre_l": ("laguerre", 0, "eval_laguerre"),
    "gen_laguerre_l": ("laguerre", 1, "eval_genlaguerre"),
    "gegenbauer_c": ("gegenbauer", 1, "eval_gegenbauer"),
    "jacobi_p": ("jacobi", 2, "eval_jacobi"),
}
X_UNIT = [
    -1.0,
    -0.96875,
    -0.875,
    -0.7,
    -0.375,
    -0.125,
    0.0,
    0.0625,
    0.3,
    0.5,
    0.75,
    0.9375,
    0.999,
    1.0,
    -3.0,
    -1.25,
    1.5,
    10.0,
]
X_HERMITE = [0.0, 0.5, -1.0, 1.75, -3.7, 5.0, 8.0, -12.5, 20.0]
X_LAGUERRE = [0.0, 0.125, 0.5, 1.0, 2.5, 7.0, 15.0, 40.0, 100.0, 300.0, -1.0, -6.0]
N_EVAL = [0, 1, 2, 3, 4, 5, 8, 13, 20, 33, 50, 100]
PARAMS = {
    "legendre_p": [(None, None)],
    "chebyshev_t": [(None, None)],
    "chebyshev_u": [(None, None)],
    "hermite_h": [(None, None)],
    "hermite_he": [(None, None)],
    "laguerre_l": [(None, None)],
    "gen_laguerre_l": [(-0.5, None), (0.75, None), (3.0, None), (12.5, None)],
    "gegenbauer_c": [(-0.25, None), (0.5, None), (1.0, None), (2.75, None), (10.0, None)],
    "jacobi_p": [(0.0, 0.0), (-0.5, -0.5), (0.5, -0.5), (2.0, 3.0), (-0.75, 1.25), (10.0, 0.5)],
}
BAD = {  # (n, a, b, x, name of the bad input)
    "common": [
        (3, None, None, math.nan, "x"),
        (3, None, None, math.inf, "x"),
        (3, None, None, -math.inf, "x"),
        (MAX_ORDER + 1, None, None, 0.5, "n"),
    ],
    "gen_laguerre_l": [
        (3, -1.0, None, 0.5, "alpha"),
        (3, -3.0, None, 0.5, "alpha"),
        (3, math.nan, None, 0.5, "alpha"),
        (3, math.inf, None, 0.5, "alpha"),
    ],
    "gegenbauer_c": [
        (3, -0.5, None, 0.5, "lambda"),
        (3, 0.0, None, 0.5, "lambda"),
        (3, -2.0, None, 0.5, "lambda"),
        (3, math.nan, None, 0.5, "lambda"),
    ],
    "jacobi_p": [
        (3, -1.0, 0.0, 0.5, "alpha"),
        (3, math.nan, 0.0, 0.5, "alpha"),
        (3, 0.0, -1.5, 0.5, "beta"),
        (3, 0.0, math.inf, 0.5, "beta"),
    ],
}
GOOD_PARAM = {"gen_laguerre_l": (0.75, None), "gegenbauer_c": (2.75, None), "jacobi_p": (2.0, 3.0)}

# Gauss rules: name: (family, scipy name)
RULES = {
    "gauss_legendre": ("legendre", "roots_legendre"),
    "gauss_chebyshev_t": ("chebyshev_t", "roots_chebyt"),
    "gauss_chebyshev_u": ("chebyshev_u", "roots_chebyu"),
    "gauss_hermite": ("hermite_h", "roots_hermite"),
    "gauss_hermite_e": ("hermite_he", "roots_hermitenorm"),
    "gauss_laguerre": ("laguerre", "roots_laguerre"),
    "gauss_gen_laguerre": ("laguerre", "roots_genlaguerre"),
    "gauss_gegenbauer": ("gegenbauer", "roots_gegenbauer"),
    "gauss_jacobi": ("jacobi", "roots_jacobi"),
    "gauss_lobatto_legendre": ("legendre", None),
    "gauss_radau_legendre": ("legendre", None),
}
RULE_PARAMS = {
    "gauss_laguerre": [(0.0, None)],
    "gauss_gen_laguerre": [(-0.5, None), (0.75, None), (3.0, None), (12.5, None)],
    "gauss_gegenbauer": [(-0.25, None), (0.5, None), (2.75, None), (10.0, None)],
    "gauss_jacobi": [(0.0, 0.0), (-0.5, -0.5), (0.5, -0.5), (2.0, 3.0), (-0.75, 1.25), (10.0, 0.5)],
}
N_GAUSS = {"f64": [1, 2, 3, 4, 5, 8, 10, 16, 20, 32, 50], "f32": [1, 2, 3, 4, 5, 8, 10, 16, 20]}
N_DISCRETE = [1, 2, 3, 5, 8, 10, 16, 20]
F32_WEIGHT_RANGE = (1e-30, 1e30)
REC_K = [*range(65), 100, 1000, 100000, MAX_ORDER]
REC_PARAMS = {
    "laguerre": [(0.0, None), (-0.5, None), (0.75, None), (3.0, None), (12.5, None)],
    "gegenbauer": [(-0.25, None), (0.5, None), (1.0, None), (2.75, None), (10.0, None)],
    "jacobi": [
        (0.0, 0.0),
        (-0.5, -0.5),
        (0.5, -0.5),
        (2.0, 3.0),
        (-0.75, 1.25),
        (10.0, 0.5),
        (-0.5, 0.5),
    ],
}
REC_BAD = {
    "laguerre": [(-1.0, None, "alpha"), (math.nan, None, "alpha")],
    "gegenbauer": [(0.0, None, "lambda"), (-0.5, None, "lambda")],
    "jacobi": [(-1.0, 0.0, "alpha"), (0.0, -1.0, "beta"), (0.0, math.nan, "beta")],
}
SERIES_N = [1, 2, 5, 16, 50]


def dense_grid(
    values: Sequence[Number], density: int, *, integer: bool = False
) -> Sequence[Number]:
    """Refine the largest gaps, retaining seeds; finite integer grids saturate."""
    if density == 1 or len(values) < 2:
        return values
    points = sorted(set(values))
    target = len(points) * density
    if integer:
        target = min(target, points[-1] - points[0] + 1)
    # Split the widest interval first; ties use the smaller left endpoint.
    gaps = [(-(b - a), a, b) for a, b in itertools.pairwise(points) if not integer or b - a > 1]
    heapq.heapify(gaps)
    while len(points) < target and gaps:
        _, a, b = heapq.heappop(gaps)
        mid = (a + b) // 2 if integer else a + (b - a) / 2
        if not a < mid < b:
            continue
        points.append(mid)
        for lo, hi in ((a, mid), (mid, b)):
            if not integer or hi - lo > 1:
                heapq.heappush(gaps, (-(hi - lo), lo, hi))
    return sorted(points)


def dense_params(
    values: list[tuple[Parameter, Parameter]], density: int
) -> list[tuple[Parameter, Parameter]]:
    """Interpolate between parameter configurations without changing their domain."""
    if density == 1 or len(values) < 2:
        return values
    rows = list(values)
    for position in dense_grid(list(range(len(values))), density):
        i = int(position)
        fraction = position - i
        if fraction == 0:
            continue
        rows.append(
            tuple(
                None if a is None else a + fraction * (b - a)
                for a, b in zip(values[i], values[i + 1], strict=True)
            )
        )
    return rows


def sample_grid(
    orders: Sequence[int], xs: Sequence[float], density: int
) -> list[tuple[int, float]]:
    """Refine both axes independently, keeping the original Cartesian grid."""
    rows = list(itertools.product(orders, xs))
    if density > 1:
        rows += [
            (n, x) for n in dense_grid(orders, density, integer=True) if n not in orders for x in xs
        ]
        rows += [(n, x) for x in dense_grid(xs, density) if x not in xs for n in orders]
    return rows


def parse_args(argv: Sequence[str] | None = None) -> argparse.Namespace:
    """Parse output, date, and grid density options."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--density", type=int, default=1)
    ap.add_argument("--out")
    args = ap.parse_args(argv)
    if args.density < 1:
        ap.error("--density must be a positive integer")
    if args.density > 1:
        if args.out is None:
            ap.error("--out is required with --density > 1")
        fixtures = str((Path(__file__).parent / "../../tests/fixtures").resolve())
        destination = str(Path(args.out).resolve())
        common = os.path.commonpath((fixtures, destination))
        if common in (fixtures, destination):
            ap.error("dense output must be separate from tests/fixtures")
        names = [
            f"{name}{suffix}.tsv"
            for name in ("eval", "recurrence", "gauss", "moments", "discrete", "series")
            for suffix in ("", "_f32")
        ] + ["MANIFEST"]
        for name in names:
            path = str((Path(destination) / name).resolve())
            if os.path.commonpath((fixtures, path)) == fixtures:
                ap.error("dense output file resolves into tests/fixtures")
    if args.out is None:
        args.out = "tests/fixtures"
    return args


def fmt(v: Number | None) -> str:
    """Format a binary64 value or the missing-value marker."""
    if v is None:
        return "-"
    v = float(v)
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(v)


def dec(v: Number | None) -> str:
    """Format an oracle value with 30 decimal digits."""
    return mpmath.nstr(v, 30) if v is not None else "-"


def rnd(v: Number | None, kind: Kind) -> float | None:
    """V rounded to the type (f32 inputs of the f32 files), as a Python float."""
    if v is None:
        return None
    return float(np.float32(v)) if kind == "f32" else float(v)


def pow2ceil(v: Number | None) -> int:
    """Return the smallest power of two at least as large as the value."""
    return 1 if v <= 1 else 2 ** math.ceil(math.log2(v))


def mpv(v: Number | None) -> mpf | None:
    """Convert an optional parameter to mpmath."""
    return None if v is None else mpf(v)


def as_type(v: Number | None, kind: Kind) -> float:
    """Return the nearest value of the type as a Python float (inf on overflow)."""
    with np.errstate(all="ignore"):
        return float(DT[kind](float(v)))


# ---------------------------------------------------------------- evaluation


def rel_err(y: Number, o: Number, unit: float) -> float:
    """Measure absolute error in units of the supplied scale."""
    e = abs(float(y) - float(o))
    if unit == 0:
        return 0.0 if e == 0 else math.inf
    return e / unit


def numpy_run(point: EvalPoint, kind: Kind) -> tuple[list[Number], list[Number]]:
    """Evaluate the recurrence and its derivative in the selected float type."""
    fam, n, x, a, b = point
    t = DT[kind]
    with np.errstate(all="ignore"):
        p, d, _, _ = families.run(
            fam, n, t(x), None if a is None else t(a), None if b is None else t(b), t(1)
        )
    return p, d


def eval_reference(
    point: EvalPoint,
    reference: tuple[str, int, str, Parameter],
    value: tuple[float, mpf, mpf],
    notes: list[str],
) -> float | None:
    """Compare a finite oracle value with its scipy reference."""
    _, n, x, aa, b = point
    fn, npar, spname, a = reference
    vo, v, mag = value
    xr = None
    if math.isfinite(vo):
        args = [n, *([aa] if npar >= 1 else []), *([b] if npar == 2 else []), x]
        with np.errstate(all="ignore"):
            xr = float(getattr(sp, spname)(*args))
        if not math.isfinite(xr):
            xr = None
        elif abs(xr - float(v)) > X_DROP * float(mag):
            notes.append(
                f"{fn} n={n} a={a} b={b} x={x}: scipy {xr!r} differs from "
                f"route O {float(v)!r} by {abs(xr - float(v)) / float(mag):.2e} * mag"
            )
            xr = None
    return xr


def eval_point_row(
    point: EvalPoint,
    reference: tuple[str, int, str, str, Parameter],
    settings: tuple[Kind, list[str]],
    cache: EvalCache,
) -> tuple[list[str | None] | None, float]:
    """Build one evaluation row, omitting values outside the accuracy promise."""
    fam, n, x0, aa, b = point
    fn, npar, spname, parity, a = reference
    kind, notes = settings
    eps = EPS[kind]
    worst = 0.0
    x = rnd(x0, kind)
    key = (fn, n, aa, b, x)
    if key not in cache:
        cache[key] = eval_oracle(fam, n, x, aa, b)
    v, d, mag, dmag = cache[key]
    big = TMAX[kind]
    outside = families.beyond_zeros(fam, n, x, aa or 0.0)
    if (abs(v) > big or abs(d) > big) and not outside:
        return None, 0.0
    if (abs(v) > big) != (abs(d) > big):
        return None, 0.0
    if max(mag, dmag) > big / 16 and not outside:
        return None, 0.0
    vo = as_type(v, "f64") if abs(v) <= big else math.copysign(math.inf, v)
    do = as_type(d, "f64") if abs(d) <= big else math.copysign(math.inf, d)
    pn, dn = numpy_run((fam, n, x, aa, b), kind)
    if math.isfinite(vo) and math.isfinite(float(pn[n])):
        worst = max(worst, rel_err(pn[n], v, eps * float(mag)))
    if math.isfinite(do) and math.isfinite(float(dn[n])) and n > 0:
        worst = max(worst, rel_err(dn[n], d, eps * float(dmag)))
    xr = eval_reference((fam, n, x, aa, b), (fn, npar, spname, a), (vo, v, mag), notes)
    return (
        [
            fn,
            str(n),
            fmt(a),
            fmt(b),
            fmt(x),
            fmt(vo),
            dec(v) if math.isfinite(vo) else "-",
            fmt(do),
            fmt(mag),
            fmt(dmag),
            None,
            fmt(xr),
            parity,
            "-",
        ],
        worst,
    )


def eval_rows(
    kind: Kind, notes: list[str], cache: EvalCache, density: int = 1
) -> tuple[Rows, dict[str, float]]:
    """Build evaluation rows and track each function's largest float error."""
    rows, errs = [], {}
    for fn, (fam, npar, spname) in EVAL.items():
        parity = {"laguerre": "-", "jacobi": "swap"}.get(fam, "sym")
        xs = X_HERMITE if fam.startswith("hermite") else X_LAGUERRE if fam == "laguerre" else X_UNIT

        worst = 0.0
        frows = []
        for a0, b0 in dense_params(PARAMS[fn], density):
            refinement = density if (a0, b0) in PARAMS[fn] else 1
            grid = sample_grid(N_EVAL, xs, refinement)
            if fam.startswith("hermite"):
                grid += [(300, x) for x in dense_grid([40.0, -40.0], refinement)]
            a, b = rnd(a0, kind), rnd(b0, kind)
            aa = a if a is not None else (0.0 if fam == "laguerre" else None)
            for n, x0 in grid:
                row, error = eval_point_row(
                    (fam, n, x0, aa, b), (fn, npar, spname, parity, a), (kind, notes), cache
                )
                worst = max(worst, error)
                if row is not None:
                    frows.append(row)
        k = str(max(32, pow2ceil(4 * worst)))
        errs[fn] = worst
        for r in frows:
            r[10] = k
        bads = BAD["common"] + BAD.get(fn, [])
        for n, a0, b0, x0, name in bads:
            a, b = (
                (a0, b0)
                if name in ("alpha", "beta", "lambda")
                else GOOD_PARAM.get(fn, (None, None))
            )
            if npar == 1:
                b = None
            if npar == 0:
                a = b = None
            frows.append(
                [
                    fn,
                    str(n),
                    fmt(rnd(a, kind)),
                    fmt(rnd(b, kind)),
                    fmt(rnd(x0, kind)),
                    "-",
                    "-",
                    "-",
                    "-",
                    "-",
                    k,
                    "-",
                    parity,
                    name,
                ]
            )
        rows += frows
    return rows, errs


def eval_oracle(fam: str, n: int, x: Number, a: Parameter, b: Parameter) -> OracleValues:
    """Cross-check mpmath function values against the recurrence."""
    xm, am, bm = mpf(x), mpv(a), mpv(b)
    p, d, m, md = families.run(fam, n, xm, am, bm, mpf(1))
    v, dv = families.mp_value(fam, n, xm, am, bm)
    tol = mpf(10) ** (-(DPS - 15))
    if abs(v - p[n]) > tol * m[n] or abs(dv - d[n]) > tol * max(md[n], mpf(1)):
        message = (
            f"route O cross-check failed: {fam} n={n} x={x} a={a} b={b}: "
            f"{v} vs {p[n]}, {dv} vs {d[n]}"
        )
        raise SystemExit(message)
    return v, dv, m[n], md[n]


# ---------------------------------------------------------------- recurrence coefficients


def rec_rows(kind: Kind, _notes: list[str], density: int = 1) -> Rows:
    """Build monic recurrence coefficient rows and error bounds."""
    rows = []
    eps = EPS[kind]
    t = DT[kind]
    for fam in families.FAMILIES:
        params = REC_PARAMS.get(fam, [(None, None)])
        worst, frows = 0.0, []
        for a0, b0 in dense_params(params, density):
            refinement = density if (a0, b0) in params else 1
            a, b = rnd(a0, kind), rnd(b0, kind)
            for k in dense_grid(REC_K, refinement, integer=True):
                al, be = families.monic(fam, k, mpv(a), mpv(b), mpf(1))
                scale = abs(al) + (mpmath.sqrt(be) if k else 1)
                with np.errstate(all="ignore"):
                    ta, tb = families.monic(
                        fam,
                        k,
                        None if a is None else t(a),
                        None if b is None else t(b),
                        t(1),
                        lgamma=lambda z: sp.gammaln(t(z)).astype(t),
                    )
                worst = max(
                    worst,
                    abs(float(ta) - float(al)) / (eps * float(scale)),
                    abs(float(tb) - float(be)) / (eps * float(be)),
                )
                frows.append(
                    [
                        fam,
                        fmt(a),
                        fmt(b),
                        str(k),
                        fmt(as_type(al, "f64")),
                        dec(al),
                        fmt(as_type(be, "f64")),
                        dec(be),
                        fmt(scale),
                        None,
                        "-",
                    ]
                )
        k = str(max(16, pow2ceil(4 * worst)))
        for r in frows:
            r[9] = k
        bads = [(None, None, "k")] if not REC_BAD.get(fam) else [(params[0][0], params[0][1], "k")]
        bads += REC_BAD.get(fam, [])
        for a0, b0, name in bads:
            kk = MAX_ORDER + 1 if name == "k" else 2
            frows.append(
                [
                    fam,
                    fmt(rnd(a0, kind)),
                    fmt(rnd(b0, kind)),
                    str(kk),
                    "-",
                    "-",
                    "-",
                    "-",
                    "-",
                    k,
                    name,
                ]
            )
        rows += frows
    return rows


# ---------------------------------------------------------------- Gauss rules


def monic_eval(
    alpha: Sequence[mpf], beta: Sequence[mpf], n: int, x: Number
) -> tuple[list[mpf], mpf]:
    """Evaluate pi_0..pi_n at x and pi_n' (monic recurrence), in mpmath."""
    p0, p1, d0, d1 = mpf(0), mpf(1), mpf(0), mpf(0)
    ps = [p1]
    for k in range(n):
        p2 = (x - alpha[k]) * p1 - (beta[k] * p0 if k else 0)
        d2 = p1 + (x - alpha[k]) * d1 - (beta[k] * d0 if k else 0)
        p0, p1, d0, d1 = p1, p2, d1, d2
        ps.append(p1)
    return ps, d1


def gauss_from_family(
    fam: str, n: int, a: Parameter, b: Parameter
) -> tuple[list[mpf], list[mpf], list[mpf], list[mpf]]:
    """Return oracle Gauss nodes, weights, and monic coefficients (mpmath).

    Coefficients: alpha_0..alpha_{n-1}, beta_0..beta_{n-1}.
    """
    coef = [families.monic(fam, k, mpv(a), mpv(b), mpf(1)) for k in range(n + 1)]
    alpha, beta = [c[0] for c in coef], [c[1] for c in coef]
    J = np.diag([float(v) for v in alpha[:n]])
    for k in range(1, n):
        J[k, k - 1] = J[k - 1, k] = math.sqrt(float(beta[k]))
    start = np.linalg.eigvalsh(J)
    nodes = []
    for x0 in start:
        x = mpf(float(x0))
        for _ in range(60):
            ps, dn = monic_eval(alpha, beta, n, x)
            step = ps[n] / dn
            x -= step
            if abs(step) <= mpf(10) ** (-DPS + 5) * (1 + abs(x)):
                break
        nodes.append(x)
    nodes.sort()
    h = mpf(1)
    for k in range(n):
        h *= beta[k]
    weights = []
    for x in nodes:
        ps, dn = monic_eval(alpha, beta, n, x)
        w = h / (ps[n - 1] * dn)
        hk, chr_sum = mpf(1), mpf(0)
        for k in range(n):
            hk *= beta[k]
            chr_sum += ps[k] ** 2 / hk
        if abs(w - 1 / chr_sum) > mpf(10) ** (-DPS + 15) * w:
            message = f"weight cross-check failed: {fam} n={n} a={a} b={b} x={x}"
            raise SystemExit(message)
        weights.append(w)
    return nodes, weights, alpha[:n], beta[:n]


def special_rule(rule: str, n: int) -> GaussValues:
    """Return Lobatto (n >= 2) or Radau (n >= 1) rules for the Legendre weight.

    Ends: -1 and 1 for Lobatto, -1 for Radau.
    Interior nodes: the Gauss-Jacobi (1, 1) and (0, 1) nodes.
    """
    leg = mpmath.legendre
    if rule == "gauss_lobatto_legendre":
        inner = gauss_from_family("jacobi", n - 2, 1.0, 1.0)[0] if n > 2 else []
        nodes = [mpf(-1), *inner, mpf(1)]
        c = mpf(2) / (n * (n - 1))
        weights = [c if abs(x) == 1 else c / leg(n - 1, x) ** 2 for x in nodes]
        return nodes, weights, 2 * n - 3
    inner = gauss_from_family("jacobi", n - 1, 0.0, 1.0)[0] if n > 1 else []
    nodes = [mpf(-1), *inner]
    weights = [mpf(2) / n**2] + [(1 - x) / (n**2 * leg(n - 1, x) ** 2) for x in inner]
    return nodes, weights, 2 * n - 2


def numpy_endpoint_rule(case: GaussCase, kind: Kind) -> tuple[FloatArray, FloatArray]:
    """Measure a Lobatto or Radau rule from its inner Jacobi rule."""
    rule, _, n, _, _ = case
    t = DT[kind]
    lob = rule == "gauss_lobatto_legendre"
    m = n - 2 if lob else n - 1
    inner = (
        numpy_gauss(("gauss_jacobi", "jacobi", m, 1.0 if lob else 0.0, 1.0), kind)[0]
        if m > 0
        else np.zeros(0, t)
    )
    xs = np.concatenate([[t(-1)], inner] + ([[t(1)]] if lob else [])).astype(t)
    ws = []
    for x in xs:
        p = numpy_run(("legendre", n - 1, x, None, None), kind)[0][n - 1]
        if lob:
            ws.append(t(2) / t(n * (n - 1)) / (p * p if abs(x) != 1 else t(1)))
        else:
            ws.append(t(2) / t(n * n) if x == -1 else (t(1) - x) / (t(n * n) * p * p))
    return xs, np.array(ws, dtype=t)


def numpy_orth(
    x: Number, coefficients: tuple[FloatArray, FloatArray], kind: Kind, n: int
) -> tuple[Number, Number, Number]:
    """Evaluate an orthonormal recurrence, its derivative, and Christoffel sum."""
    al, sq = coefficients
    t = DT[kind]
    q0, q1, d0, d1 = t(0), t(1) / sq[0], t(0), t(0)
    s = q1 * q1
    for k in range(n):
        q2 = ((x - al[k]) * q1 - (sq[k] * q0 if k else t(0))) / sq[k + 1]
        d2 = (q1 + (x - al[k]) * d1 - (sq[k] * d0 if k else t(0))) / sq[k + 1]
        q0, q1, d0, d1 = q1, q2, d1, d2
        if k < n - 1:
            s += q1 * q1
    return q1, d1, s


def numpy_gauss(case: GaussCase, kind: Kind) -> tuple[FloatArray, FloatArray]:
    """Measure tolerances with a straight float Gauss implementation.

    Use Golub-Welsch eigenvalues of the Jacobi matrix in the type,
    two Newton steps on the orthonormal polynomial, and Christoffel weights.
    Lobatto and Radau use the inner Jacobi rule and weights by formula.
    """
    rule, fam, n, a, b = case
    t = DT[kind]
    with np.errstate(all="ignore"):
        if rule == "gauss_chebyshev_t":
            i = np.arange(n, 0, -1, dtype=t)
            return np.cos((2 * i - 1) * t(math.pi) / (2 * n)).astype(t), np.full(
                n, t(math.pi) / n, dtype=t
            )
        if rule == "gauss_chebyshev_u":
            i = np.arange(n, 0, -1, dtype=t)
            th = i * t(math.pi) / (n + 1)
            return np.cos(th).astype(t), (t(math.pi) / (n + 1) * np.sin(th) ** 2).astype(t)
        if rule in ("gauss_lobatto_legendre", "gauss_radau_legendre"):
            return numpy_endpoint_rule(case, kind)
        coef = [
            families.monic(
                fam,
                k,
                None if a is None else t(a),
                None if b is None else t(b),
                t(1),
                lgamma=lambda z: sp.gammaln(t(z)).astype(t),
            )
            for k in range(n + 1)
        ]
        al = np.array([c[0] for c in coef], dtype=t)
        be = np.array([c[1] for c in coef], dtype=t)
        J = np.diag(al[:n]).astype(t)
        for k in range(1, n):
            J[k, k - 1] = J[k - 1, k] = np.sqrt(be[k])
        xs = np.linalg.eigvalsh(J).astype(t)
        sq = np.sqrt(be)

        out_x, out_w = [], []
        for x0 in xs:
            x = x0
            for _ in range(2):
                q, d, _ = numpy_orth(x, (al, sq), kind, n)
                if d != 0 and np.isfinite(q / d):
                    x = t(x - q / d)
            out_x.append(x)
            out_w.append(t(1) / numpy_orth(x, (al, sq), kind, n)[2])
        return np.array(out_x, dtype=t), np.array(out_w, dtype=t)


def node_cond(point: EvalPoint, s: Number) -> mpf:
    """Measure the node sensitivity using the recurrence magnitude."""
    fam, n, x, a, b = point
    if n == 0:
        return mpf(0)
    _, d, m, _ = families.run(fam, n, x, mpv(a), mpv(b), mpf(1))
    return m[n] / (abs(d[n]) * s) if d[n] else mpf(0)


def gauss_rows(
    kind: Kind, notes: list[str], gcache: GaussCache, density: int = 1
) -> tuple[Rows, Rows]:
    """Build Gauss node and moment rows across rules and parameters."""
    rows, mrows = [], []
    for rule, (fam, spname) in RULES.items():
        params = RULE_PARAMS.get(rule, [(None, None)])
        for a0, b0 in dense_params(params, density):
            refinement = density if (a0, b0) in params else 1
            a, b = rnd(a0, kind), rnd(b0, kind)
            orders = dense_grid(N_GAUSS[kind], refinement, integer=True)
            if density > 1:
                orders = sorted(set(orders) | set(dense_grid(N_DISCRETE, refinement, integer=True)))
            for n in orders:
                if rule == "gauss_lobatto_legendre" and n < 2:
                    continue
                key = (rule, a, b, n)
                if key not in gcache:
                    gcache[key] = gauss_oracle(rule, fam, n, a, b)
                X, W, deg = gcache[key]
                if kind == "f32" and not all(
                    F32_WEIGHT_RANGE[0] < w < F32_WEIGHT_RANGE[1] for w in W
                ):
                    notes.append(
                        f"{rule} a={a} b={b} n={n}: not in the f32 file (a weight is outside "
                        f"{F32_WEIGHT_RANGE})"
                    )
                    continue
                grows, moments = gauss_rule_rows(
                    (rule, fam, n, a, b), spname, (X, W, deg), (kind, notes, density)
                )
                rows.extend(grows)
                mrows.extend(moments)
    return rows, mrows


def gauss_tolerances(
    case: GaussCase, X: Sequence[mpf], s: Number, meas_x: float, meas_w: float
) -> tuple[list[int], list[int]]:
    """Calculate node and weight tolerance factors."""
    rule, fam, n, a, b = case
    if fam in (
        "legendre",
        "chebyshev_t",
        "chebyshev_u",
        "hermite_h",
        "hermite_he",
    ) or rule.startswith(("gauss_lob", "gauss_rad")):
        cf, ca, cb = (
            ("jacobi", 1.0, 1.0)
            if rule.startswith("gauss_lob")
            else ("jacobi", 0.0, 1.0)
            if rule.startswith("gauss_rad")
            else (fam, None, None)
        )
    else:
        cf, ca, cb = fam, a, b
    kxs, kws = [], []
    for i in range(n):
        if rule.startswith(("gauss_lob", "gauss_rad")):
            inner_n = n - 2 if rule.startswith("gauss_lob") else n - 1
            cx = node_cond((cf, inner_n, X[i], ca, cb), s) if abs(X[i]) != 1 else mpf(0)
            cw = mpf(2 * n)
        else:
            cx = node_cond((cf, n, X[i], ca, cb), s)
            cw = weight_cond((fam, n, X[i], a, b), s)
        kxs.append(max(32, pow2ceil(8 * (n + float(cx))), pow2ceil(4 * meas_x)))
        kws.append(max(32, pow2ceil(8 * (n + float(cw))), pow2ceil(4 * meas_w)))
    return kxs, kws


def gauss_rule_rows(
    case: GaussCase, spname: str | None, oracle: GaussValues, settings: RowSettings
) -> tuple[Rows, Rows]:
    """Build node and moment rows for one Gauss rule."""
    rule, fam, n, a, b = case
    X, W, deg = oracle
    kind, notes, density = settings
    rows, mrows = [], []
    eps = EPS[kind]
    s = max(abs(x) for x in X)
    s = s if s > 0 else mpf(1)
    xn, wn = numpy_gauss((rule, fam, n, a, b), kind)
    meas_x = max(abs(float(xn[i]) - float(X[i])) / (eps * float(s)) for i in range(n))
    meas_w = max(abs(float(wn[i]) - float(W[i])) / (eps * float(W[i])) for i in range(n))
    if not (math.isfinite(meas_x) and math.isfinite(meas_w)):
        meas_x = meas_w = 0.0
        notes.append(f"{rule} a={a} b={b} n={n}: the float measure gave no finite value")
    xr = wr = None
    if spname:
        args = (
            [n]
            + ([a] if a is not None and rule != "gauss_laguerre" else [])
            + ([b] if b is not None else [])
        )
        xr, wr = getattr(sp, spname)(*args)
    lo, hi = families.support(fam)
    parity = (
        "sym"
        if (families.FAMILIES[fam][2] and rule != "gauss_radau_legendre")
        or (fam == "jacobi" and a == b)
        else "-"
    )
    kxs, kws = gauss_tolerances((rule, fam, n, a, b), X, s, meas_x, meas_w)
    for i in range(n):
        xri = wri = None
        if xr is not None and wr is not None:
            xri, wri = float(xr[i]), float(wr[i])
            if abs(xri - float(X[i])) > X_DROP * float(s):
                notes.append(
                    f"{rule} a={a} b={b} n={n} i={i}: scipy node differs by "
                    f"{abs(xri - float(X[i])) / float(s):.2e} * s"
                )
                xri = None
            if abs(wri - float(W[i])) > X_DROP * float(W[i]):
                notes.append(
                    f"{rule} a={a} b={b} n={n} i={i}: scipy weight differs by "
                    f"{abs(wri - float(W[i])) / float(W[i]):.2e} (relative)"
                )
                wri = None
        rows.append(
            [
                rule,
                fmt(a),
                fmt(b),
                str(n),
                str(i),
                fmt(as_type(X[i], "f64")),
                dec(X[i]),
                fmt(as_type(W[i], "f64")),
                dec(W[i]),
                fmt(s),
                str(kxs[i]),
                str(kws[i]),
                fmt(lo),
                fmt(hi),
                parity,
                fmt(xri),
                fmt(wri),
            ]
        )
    for j in dense_grid(
        sorted(j for j in {0, 1, 2, deg - 1, deg} if 0 <= j <= deg), density, integer=True
    ):
        mu = families.moment(
            fam, j, mpv(a) if a is not None else (mpf(0) if fam == "laguerre" else None), mpv(b)
        )
        tsum = sum(
            W[i]
            * (
                kws[i] * abs(X[i]) ** j
                + (kxs[i] * s * j * abs(X[i]) ** (j - 1) if j else 0)
                + 4 * (j + n) * abs(X[i]) ** j
            )
            for i in range(n)
        )
        mrows.append(
            [
                rule,
                fmt(a),
                fmt(b),
                str(n),
                str(j),
                fmt(as_type(mu, "f64")),
                dec(mu),
                fmt(float(tsum)),
            ]
        )
    return rows, mrows


def weight_cond(point: EvalPoint, s: Number) -> mpf:
    """S * |d ln(lambda)/dx| at x, lambda = 1 / sum_k q_k(x)^2 the Christoffel function."""
    fam, n, x, a, b = point
    coef = [families.monic(fam, k, mpv(a), mpv(b), mpf(1)) for k in range(n + 1)]
    alpha, beta = [c[0] for c in coef], [c[1] for c in coef]
    p0, p1, d0, d1 = mpf(0), mpf(1), mpf(0), mpf(0)
    hk, s2, sd = beta[0], 1 / beta[0], mpf(0)
    for k in range(n - 1):
        p2 = (x - alpha[k]) * p1 - (beta[k] * p0 if k else 0)
        d2 = p1 + (x - alpha[k]) * d1 - (beta[k] * d0 if k else 0)
        p0, p1, d0, d1 = p1, p2, d1, d2
        hk *= beta[k + 1]
        s2 += p1 * p1 / hk
        sd += p1 * d1 / hk
    return s * abs(2 * sd / s2)


def gauss_oracle(rule: str, fam: str, n: int, a: Parameter, b: Parameter) -> GaussValues:
    """Generate Gauss nodes and weights and verify their moments."""
    if rule in ("gauss_lobatto_legendre", "gauss_radau_legendre"):
        X, W, deg = special_rule(rule, n)
    else:
        aa = 0.0 if rule == "gauss_laguerre" else a
        X, W, _, _ = gauss_from_family(fam, n, aa, b)
        deg = 2 * n - 1
    am = mpv(a) if a is not None else (mpf(0) if fam == "laguerre" else None)
    for j in range(deg + 1):
        mu = families.moment(fam, j, am, mpv(b))
        got = sum(W[i] * X[i] ** j for i in range(n))
        size = sum(W[i] * abs(X[i]) ** j for i in range(n))
        if abs(got - mu) > mpf(10) ** (-DPS + 20) * size:
            message = f"moment check failed: {rule} a={a} b={b} n={n} j={j}: {got} vs {mu}"
            raise SystemExit(message)
    if any(X[i] >= X[i + 1] for i in range(n - 1)):
        message = f"nodes not rising: {rule} n={n}"
        raise SystemExit(message)
    return X, W, deg


# ---------------------------------------------------------------- discrete measures


def numpy_discrete(
    method: str, xs: FloatArray, ws: FloatArray, m: int, kind: Kind
) -> tuple[FloatArray, FloatArray]:
    """Compute discrete recurrence coefficients in the selected float type."""
    t = DT[kind]
    x = xs.astype(t)
    w = ws.astype(t)
    with np.errstate(all="ignore"):
        al, be = np.zeros(m, t), np.zeros(m, t)
        be[0] = np.sum(w, dtype=t)
        q_prev = np.zeros_like(x)
        q = np.full_like(x, t(1) / np.sqrt(be[0]))
        basis = [q * np.sqrt(w)]
        for k in range(m):
            al[k] = np.sum(w * x * q * q, dtype=t)
            if k == m - 1:
                break
            r = (x - al[k]) * q - (np.sqrt(be[k]) * q_prev if k else t(0))
            if method == "lanczos":
                v = r * np.sqrt(w)
                for _ in range(2):
                    for u in basis:
                        v = v - np.dot(u, v).astype(t) * u
                r = np.where(w > 0, v / np.sqrt(w), t(0)).astype(t)
            be[k + 1] = np.sum(w * r * r, dtype=t)
            q_prev, q = q, (r / np.sqrt(be[k + 1])).astype(t)
            basis.append(q * np.sqrt(w))
    return al, be


def discrete_rows(kind: Kind, notes: list[str], gcache: GaussCache, density: int = 1) -> Rows:
    """Build discrete recurrence rows from cached Gauss rules."""
    rows = []
    eps = EPS[kind]
    for method in ("stieltjes", "lanczos"):
        for rule, (fam, _) in RULES.items():
            if rule.startswith(("gauss_lob", "gauss_rad")):
                continue
            for a0, b0 in dense_params(RULE_PARAMS.get(rule, [(None, None)]), density):
                a, b = rnd(a0, kind), rnd(b0, kind)
                for n in dense_grid(N_DISCRETE, density, integer=True):
                    key = (rule, a, b, n)
                    if key not in gcache:
                        continue
                    X, W, _ = gcache[key]
                    if kind == "f32" and not all(
                        F32_WEIGHT_RANGE[0] < w < F32_WEIGHT_RANGE[1] for w in W
                    ):
                        continue
                    xs = np.array([float(v) for v in X])
                    ws = np.array([float(v) for v in W])
                    aa = 0.0 if rule == "gauss_laguerre" else a
                    exp = [families.monic(fam, k, mpv(aa), mpv(b), mpf(1)) for k in range(n)]
                    al, be = numpy_discrete(method, xs, ws, n, kind)
                    scale = [abs(e[0]) + (mpmath.sqrt(e[1]) if k else 1) for k, e in enumerate(exp)]
                    ma = max(
                        abs(float(al[k]) - float(exp[k][0])) / (eps * float(scale[k]))
                        for k in range(n)
                    )
                    mb = max(
                        abs(float(be[k]) - float(exp[k][1])) / (eps * float(exp[k][1]))
                        for k in range(n)
                    )
                    worst = max(ma, mb)
                    if not math.isfinite(worst) or worst * eps > 1e-3:
                        notes.append(
                            f"{method} {rule} a={a} b={b} n={n}: not in the file "
                            "(the float measure "
                            f"error is {worst * eps:.1e}, relative)"
                        )
                        continue
                    kk = str(max(64, pow2ceil(4 * worst)))
                    rows.extend(
                        [
                            method,
                            rule,
                            fmt(a),
                            fmt(b),
                            str(n),
                            str(k),
                            fmt(as_type(exp[k][0], "f64")),
                            fmt(as_type(exp[k][1], "f64")),
                            fmt(scale[k]),
                            kk,
                        ]
                        for k in range(n)
                    )
    return rows


# ---------------------------------------------------------------- series


def coeffs(pattern: str, n: int) -> list[float]:
    """Return the selected deterministic series coefficients."""
    if pattern == "mixed":
        return [((k * 37) % 17 - 8) / 16 for k in range(n)]
    return [(-1) ** k / 2 ** (k // 2) for k in range(n)]


def series_rows(kind: Kind, _notes: list[str], density: int = 1) -> Rows:
    """Build series rows and measure Clenshaw rounding error."""
    rows = []
    eps = EPS[kind]
    t = DT[kind]
    xs = [x for x in X_UNIT if abs(x) <= 1]
    for fn, fam, mpfun in (
        ("chebyshev_series", "chebyshev_t", mpmath.chebyt),
        ("legendre_series", "legendre", mpmath.legendre),
    ):
        worst, frows = 0.0, []
        for pattern in ("mixed", "decay"):
            for n in dense_grid(SERIES_N, density, integer=True):
                c = coeffs(pattern, n)
                for x0 in dense_grid(xs, density) if n in SERIES_N else xs:
                    x = rnd(x0, kind)
                    o = sum(mpf(c[k]) * mpfun(k, mpf(x)) for k in range(n))
                    mag = sum(abs(v) for v in c)
                    with np.errstate(all="ignore"):
                        b1, b2 = t(0), t(0)
                        for k in range(n - 1, -1, -1):
                            A, _, _ = families.abc(fam, k, None, None, t(1))
                            _, _, C1 = families.abc(fam, k + 1, None, None, t(1))
                            b1, b2 = t(c[k]) + A * t(x) * b1 - C1 * b2, b1
                    worst = max(worst, abs(float(b1) - float(o)) / (eps * mag))
                    frows.append(
                        [
                            fn,
                            f"{pattern}{n}",
                            fmt(x),
                            ",".join(repr(v) for v in c),
                            fmt(as_type(o, "f64")),
                            dec(o),
                            fmt(mag),
                            None,
                        ]
                    )
        k = str(max(16, pow2ceil(4 * worst)))
        for r in frows:
            r[7] = k
        rows += frows
    return rows


# ---------------------------------------------------------------- output


def write(
    path: str | Path, header: OutputHeader, rows: Rows, notes: list[str]
) -> tuple[str | Path, int]:
    """Write a fixture header and rows, preserving newline conventions."""
    versions, what, columns, rules = header
    with Path(path).open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(f"# generator: tools/oracle/gen_fixtures.py {GENERATOR_VERSION}; {versions}\n")
        fh.write(f"# file: {what}; {len(rows)} rows\n")
        fh.write(
            f"# route O: mpmath at {DPS} digits (tools/oracle/families.py and gen_fixtures.py)\n"
        )
        fh.writelines(f"# {r}\n" for r in rules)
        fh.writelines(f"# note: {note}\n" for note in notes)
        fh.write("\t".join(columns) + "\n")
        fh.writelines("\t".join(r) + "\n" for r in rows)
    print(f"{path}: {len(rows)} rows, {len(notes)} notes")
    return path, len(rows)


COMMON = (
    "eps = 2^-52 (f64 file) or 2^-23 (f32 file); inputs of the f32 file are rounded to "
    "f32 and the oracle is computed at the rounded inputs; values are the nearest "
    "binary64 value of the oracle"
)
EVAL_RULES = [
    COMMON,
    (
        "o, d: p_n(x) and p_n'(x) (DLMF standard normalization); 'inf' or '-inf': the true "
        "value is above the largest finite value of the type and the function must return "
        "that infinity ('-': an error row)"
    ),
    (
        "mag, dmag: (n + 1) * max_{k <= n} |p_k(x)| and (n + 1) * max_{k <= n} |p_k'(x)| (p_k"
        " of DLMF 18.9.1), the scale of the rounding error of n recurrence steps; route O "
        "check: |y - o| <= k * eps * mag, |dy - d| <= k * eps * dmag"
    ),
    (
        "k (per function and file): the smallest power of two >= 4 * (largest error of a "
        "straight float evaluation of the recurrence in this type, numpy, in units of eps * "
        "mag), at least 32"
    ),
    (
        "x_ref (route X): scipy.special eval_* (float64) at the same inputs ('-': none, or "
        "more than 1e-9 * mag from o: listed below); check |y - x_ref| <= k * eps * mag + "
        "|x_ref - o|"
    ),
    (
        "parity (route P): sym: p_n(-x) = (-1)^n p_n(x); swap: P_n^(a,b)(-x) = (-1)^n "
        "P_n^(b,a)(x); check within 2 * k * eps * mag. error: '-' or the name of the bad "
        "input (the function must return an error that names it)"
    ),
    (
        "rows dropped: a value above the largest finite value of the type with x inside the "
        "zeros of p_n, or a magnitude above that value / 16 there (no accuracy promise), or a"
        " row where only one of o and d is above it"
    ),
]
REC_RULES = [
    COMMON,
    (
        "alpha, beta: the monic recurrence coefficients alpha_k, beta_k (DLMF 3.5.30); beta_0"
        " is the integral of the weight. scale: |alpha_k| + sqrt(beta_k) (k = 0: |alpha_0| + "
        "1)"
    ),
    (
        "check: |y_alpha - alpha| <= k * eps * scale and |y_beta - beta| <= k * eps * beta; k"
        " (per family and file): the smallest power of two >= 4 * (largest error of a "
        "straight float evaluation of the formulas in this type, numpy and "
        "scipy.special.gammaln), at least 16. error: '-' or the name of the bad input"
    ),
]
GAUSS_RULES = [
    COMMON,
    (
        "one row per node i (rising order) of the rule of n points; x, w: the oracle node and"
        " weight; s: the largest |x| of the rule; check: |y_x - x| <= kx * eps * s and |y_w -"
        " w| <= kw * eps * w"
    ),
    (
        "kx, kw: the largest of 32; the smallest power of two >= 8 * (n + c), c = the "
        "condition of the node (mag_n(x) / (|p_n'(x)| s), mag as in eval.tsv) or of the "
        "weight (s |d ln lambda / dx|, lambda the Christoffel function; Lobatto and Radau: "
        "2n); and 4 * the largest error of a straight float implementation (Golub-Welsch "
        "eigenvalues in the type, two Newton steps, Christoffel weights; Chebyshev: closed "
        "form)"
    ),
    (
        "lo, hi: the support; parity sym: the weight is even, so the nodes are symmetric: "
        "check y_x[i] = -y_x[n-1-i] within kx * eps * s; route P also checks rising order, lo"
        " < y_x < hi (Lobatto and Radau: ends included) and w > 0. x_ref, w_ref (route X): "
        "scipy.special roots_* (float64) ('-': none, or more than 1e-9 off)"
    ),
]
MOMENT_RULES = [
    COMMON,
    (
        "mu: the integral of x^j w(x) (closed form); t: the bound in units of eps; check: "
        "|sum_i y_w[i] y_x[i]^j - mu| <= t * eps (the sum in f64); j = 0 is the sum of the "
        "weights (beta_0)"
    ),
    (
        "t = sum_i w_i (kw_i |x_i|^j + kx_i s j |x_i|^(j-1) + 4 (j + n) |x_i|^j): first-order"
        " propagation of the node and weight bounds of gauss.tsv plus the rounding of the "
        "powers and the sum"
    ),
]
DISCRETE_RULES = [
    COMMON,
    (
        "input: the oracle Gauss rule of gauss.tsv (same rule, a, b, n), rounded to the type;"
        " output: the first n monic coefficients alpha_k, beta_k of the family (the oracle "
        "values of recurrence.tsv)"
    ),
    (
        "check: |y_alpha - alpha| <= k * eps * scale and |y_beta - beta| <= k * eps * beta; k"
        " (per method, rule and n): the smallest power of two >= 4 * (largest error of a "
        "straight float implementation in this type: Stieltjes in orthonormal form; Lanczos ="
        " the same with full reorthogonalization), at least 64"
    ),
]
SERIES_RULES = [
    COMMON,
    (
        "coeffs: c_0..c_{N-1} (exact in f32); o: sum_k c_k T_k(x) or sum_k c_k P_k(x) (mpmath"
        " functions, no recurrence); mag: sum_k |c_k|; check |y - o| <= k * eps * mag"
    ),
    (
        "k (per function and file): the smallest power of two >= 4 * (largest error of a "
        "straight float Clenshaw sum in this type, numpy, in units of eps * mag), at least 16"
    ),
]


def sha256(path: str | Path) -> str:
    """Return the SHA-256 digest of a file."""
    with Path(path).open("rb") as fh:
        return hashlib.sha256(fh.read()).hexdigest()


def main() -> None:
    """Generate the fixture tables and their source manifest."""
    args = parse_args()
    Path(args.out).mkdir(parents=True, exist_ok=True)
    warnings.simplefilter("ignore")
    mpmath.mp.dps = DPS
    t0 = time.time()
    versions = (
        f"python {sys.version.split()[0]}; mpmath {mpmath.__version__}; numpy {np.__version__}; "
        f"scipy {scipy.__version__}; date {args.date}"
    )
    if args.density > 1:
        versions += f"; density {args.density}"
    files = []
    ecache, gcache = {}, {}
    for kind in ("f64", "f32"):
        suf = "" if kind == "f64" else "_f32"

        def out(name: str, suffix: str = suf) -> Path:
            return Path(args.out) / f"{name}{suffix}.tsv"

        notes = []
        rows, errs = eval_rows(kind, notes, ecache, args.density)
        notes.insert(
            0,
            "largest straight-float error per function (eps * mag): "
            + ", ".join(f"{k} {v:.1f}" for k, v in errs.items()),
        )
        files.append(
            write(
                out("eval"),
                (
                    versions,
                    f"{kind} polynomial values and derivatives",
                    [
                        "function",
                        "n",
                        "a",
                        "b",
                        "x",
                        "o",
                        "o_dec",
                        "d",
                        "mag",
                        "dmag",
                        "k",
                        "x_ref",
                        "parity",
                        "error",
                    ],
                    EVAL_RULES,
                ),
                rows,
                notes,
            )
        )
        files.append(
            write(
                out("recurrence"),
                (
                    versions,
                    f"{kind} monic recurrence coefficients",
                    [
                        "family",
                        "a",
                        "b",
                        "k",
                        "alpha",
                        "alpha_dec",
                        "beta",
                        "beta_dec",
                        "scale",
                        "k_tol",
                        "error",
                    ],
                    REC_RULES,
                ),
                rec_rows(kind, [], args.density),
                [],
            )
        )
        notes = []
        grows, mrows = gauss_rows(kind, notes, gcache, args.density)
        files.append(
            write(
                out("gauss"),
                (
                    versions,
                    f"{kind} Gauss rules",
                    [
                        "rule",
                        "a",
                        "b",
                        "n",
                        "i",
                        "x",
                        "x_dec",
                        "w",
                        "w_dec",
                        "s",
                        "kx",
                        "kw",
                        "lo",
                        "hi",
                        "parity",
                        "x_ref",
                        "w_ref",
                    ],
                    GAUSS_RULES,
                ),
                grows,
                notes,
            )
        )
        files.append(
            write(
                out("moments"),
                (
                    versions,
                    f"{kind} moments of the Gauss rules",
                    ["rule", "a", "b", "n", "j", "mu", "mu_dec", "t"],
                    MOMENT_RULES,
                ),
                mrows,
                [],
            )
        )
        notes = []
        drows = discrete_rows(kind, notes, gcache, args.density)
        files.append(
            write(
                out("discrete"),
                (
                    versions,
                    f"{kind} coefficients from discrete measures",
                    ["method", "rule", "a", "b", "n", "k", "alpha", "beta", "scale", "k_tol"],
                    DISCRETE_RULES,
                ),
                drows,
                notes,
            )
        )
        files.append(
            write(
                out("series"),
                (
                    versions,
                    f"{kind} Chebyshev and Legendre series",
                    ["function", "set", "x", "coeffs", "o", "o_dec", "mag", "k"],
                    SERIES_RULES,
                ),
                series_rows(kind, [], args.density),
                [],
            )
        )
        print(f"{kind}: {time.time() - t0:.1f} s")
    here = Path(__file__).resolve().parent
    tracked = [*files, (here / "families.py", 0), (Path(__file__).resolve(), 0)]
    root = here.parent.parent
    with (Path(args.out) / "MANIFEST").open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(
            "# sha256 of each fixture file and of the generator sources; rows = data rows (0 for "
            "a source file). Written by tools/oracle/gen_fixtures.py; checked by "
            "tools/check_fixtures.py. "
        )
        fh.writelines(
            f"{sha256(path)}  {n}  {os.path.relpath(Path(path).resolve(), root)}\n"
            for path, n in tracked
        )


if __name__ == "__main__":
    main()
