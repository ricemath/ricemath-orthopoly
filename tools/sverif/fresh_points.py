"""Fresh oracle points for SVERIF: inputs that are not in tests/fixtures/.

Run: python3 -I tools/sverif/fresh_points.py [--check] [--upstream-src PATH].
Needs mpmath and numpy; scipy for route X. Imports tools/oracle/families.py (not changed). Writes
tests/sverif/generated/fresh_points.tsv: function, n, a, b, x, o (17 digits), d, mag, dmag, x_ref.
Every x is exactly representable in f32, so one row serves f32 and f64.
With --tables it writes nothing and prints the FRESH_TABLES rows of tests/sverif.rs: recurrence
coefficients (O9), remaining Gauss rules (O7), arbitrary positive-beta Jacobi matrices (O7 form),
Legendre and Chebyshev series (O10) and distinct discrete measures (O11), from mpmath at 60 digits.
With --audit it writes nothing and prints the upstream name map (from the pinned packages' docs,
as installed) and the citation table of docs/sverif/report.md; --audit --check compares both.
"""

import argparse
import datetime as dt
import importlib
import math
import re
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


def _bits(v: float) -> float:
    """Round to a dyadic value that f32 holds exactly."""
    return f32(round(v * 64) / 64)


def _g(v: object) -> str:
    """Print 17 significant digits for mpmath values and repr for floats."""
    if isinstance(v, mpmath.mpf):
        return mpmath.nstr(v, 17)
    return repr(v)


def _p2(v: float) -> int:
    return 2 ** math.ceil(math.log2(max(v, 1.0)))


def _straight(kind: type, al: list, be: list) -> tuple:
    """Golub-Welsch in plain float of `kind` (measurement only, O7 factor 4)."""
    n = len(al)
    j = np.diag(np.array(al, dtype=kind))
    off = np.sqrt(np.array(be[1:n], dtype=kind))
    j = j + np.diag(off, 1) + np.diag(off, -1)
    x, v = np.linalg.eigh(j)
    return x, kind(be[0]) * v[0] ** 2


def _eig(al: list, be: list) -> tuple:
    """60-digit nodes and weights of the Jacobi matrix; beta_0 is the mass."""
    n = len(al)
    j = mpmath.matrix(n, n)
    for i in range(n):
        j[i, i] = mpmath.mpf(al[i])
        if i + 1 < n:
            j[i, i + 1] = j[i + 1, i] = mpmath.sqrt(mpmath.mpf(be[i + 1]))
    e, q = mpmath.eigsy(j)
    order = sorted(range(n), key=lambda i: e[i])
    return [e[i] for i in order], [mpmath.mpf(be[0]) * q[0, i] ** 2 for i in order]


def _stieltjes(xs: list, ws: list, n: int, kind: type | None = None) -> tuple:
    """Discrete Stieltjes procedure, monic form; mpmath when kind is None, else plain float."""
    conv = mpmath.mpf if kind is None else kind
    x, w = [conv(v) for v in xs], [conv(v) for v in ws]
    p0, pm = [conv(1)] * len(x), [conv(0)] * len(x)
    al, be, norm0 = [], [], conv(1)
    for k in range(n):
        norm = sum((wi * p * p for wi, p in zip(w, p0, strict=True)), conv(0))
        a = sum((wi * xi * p * p for wi, xi, p in zip(w, x, p0, strict=True)), conv(0)) / norm
        b = norm if k == 0 else norm / norm0
        al.append(a)
        be.append(b)
        bk = b if k else conv(0)
        nxt = [(xi - a) * p - bk * q for xi, p, q in zip(x, p0, pm, strict=True)]
        p0, pm, norm0 = nxt, p0, norm
    return al, be


def _fixture_set(name: str, width: int) -> set:
    keys = set()
    for line in (ROOT / "tests" / "fixtures" / name).read_text().splitlines():
        f = line.split("\t")
        if not line.startswith("#") and len(f) > width:
            keys.add(tuple(f[:width]))
    return keys


def _recurrence_tables(families: ModuleType, rng: np.random.Generator) -> list[str]:
    known = _fixture_set("recurrence.tsv", 4)
    out = []
    cases = [("legendre", None, None), ("chebyshev_t", None, None), ("hermite_he", None, None),
             ("laguerre", 2.625, None), ("gegenbauer", -0.375, None), ("gegenbauer", 4.125, None),
             ("jacobi", 0.625, -0.375), ("jacobi", 1.75, 1.75), ("jacobi", -0.875, 3.5)]
    for fam, a, b in cases:
        for k in sorted({0, 1, 2, *(int(v) for v in rng.integers(3, 4000, 3))}):
            fa, fb = ("-" if v is None else repr(v) for v in (a, b))
            if any(set(key) >= {fam, str(k), fa} for key in known) and k > 2:
                continue
            am, bm = (None if v is None else mpmath.mpf(v) for v in (a, b))
            al, be = families.monic(fam, k, am, bm, mpmath.mpf(1))
            if be <= 0:
                message = f"{fam} k={k}: beta not positive"
                raise ValueError(message)
            row = ["R", fam, fa, fb, str(k), _g(mpmath.mpf(al)), _g(mpmath.mpf(be))]
            out.append("\t".join(row))
    return out


def _gauss_tables(families: ModuleType) -> list[str]:
    gf = importlib.import_module("gen_fixtures")
    rules = [("gauss_lobatto_legendre", "legendre", 7, None, None),
             ("gauss_radau_legendre", "legendre", 7, None, None),
             ("gauss_hermite_e", "hermite_he", 9, None, None),
             ("gauss_laguerre", "laguerre", 7, None, None),
             ("gauss_gen_laguerre", "laguerre", 7, 1.375, None),
             ("gauss_gegenbauer", "gegenbauer", 7, -0.375, None),
             ("gauss_gegenbauer", "gegenbauer", 9, 2.625, None),
             ("gauss_jacobi", "jacobi", 7, 0.625, -0.375),
             ("gauss_jacobi", "jacobi", 9, 1.75, 1.75)]
    out = []
    for rule, fam, n, a, b in rules:
        xs, ws, deg = gf.gauss_oracle(rule, fam, n, a, b)
        s = max(abs(v) for v in xs)
        ta = 0.0 if rule == "gauss_laguerre" else a
        kxs, kws = gf.gauss_tolerances((rule, fam, n, ta, b), xs, s, 0.0, 0.0)
        am = mpmath.mpf(0) if fam == "laguerre" and a is None else gf.mpv(a)
        mass = families.moment(fam, 0, am, gf.mpv(b))
        top = families.moment(fam, deg, am, gf.mpv(b))
        below = families.moment(fam, deg - 1, am, gf.mpv(b))
        fa, fb = ("-" if v is None else repr(v) for v in (a, b))
        out.extend("\t".join(["G", rule, fa, fb, str(n), str(i), _g(xs[i]), _g(ws[i]), _g(s),
                              str(kxs[i]), str(kws[i]), str(deg), _g(top), _g(below), _g(mass)])
                   for i in range(n))
    return out


def _matrix_tables(rng: np.random.Generator) -> list[str]:
    out = []
    for m, n in enumerate((5, 8)):
        al = [_bits(rng.uniform(-1, 1)) for _ in range(n)]
        be = [_bits(rng.uniform(0.5, 2))] + [_bits(rng.uniform(0.25, 1)) for _ in range(n - 1)]
        xs, ws = _eig(al, be)
        s = max(abs(v) for v in xs)
        kx, kw = 32, 32
        for kind, eps in ((np.float64, 2.0**-52), (np.float32, 2.0**-23)):
            x, w = _straight(kind, al, be)
            ex = max(abs(float(x[i]) - xs[i]) / s for i in range(n)) / eps
            ew = max(abs(float(w[i]) - ws[i]) / ws[i] for i in range(n)) / eps
            kx = max(kx, _p2(8 * n), _p2(4 * float(ex)))
            kw = max(kw, _p2(8 * n), _p2(4 * float(ew)))
        out.extend("\t".join(["M", str(m), tag, *map(_g, vals)])
                   for tag, vals in (("A", al), ("B", be), ("X", xs), ("W", ws), ("K", [kx, kw])))
    return out


def _series_tables(rng: np.random.Generator) -> list[str]:
    out = []
    for s, n in enumerate((3, 7, 12)):
        c = [_bits(rng.uniform(-2, 2)) for _ in range(n)]
        out.append("\t".join(["S", str(s), "C", *map(repr, c)]))
        for _ in range(3):
            x = _bits(rng.uniform(-1, 1))
            xm = mpmath.mpf(x)
            leg = mpmath.fsum(mpmath.mpf(ck) * mpmath.legendre(k, xm) for k, ck in enumerate(c))
            che = mpmath.fsum(mpmath.mpf(ck) * mpmath.chebyt(k, xm) for k, ck in enumerate(c))
            out.append("\t".join(["S", str(s), "V", repr(x), _g(leg), _g(che)]))
    return out


def _discrete_tables(rng: np.random.Generator) -> list[str]:
    out = []
    for d, (m, n) in enumerate(((6, 6), (9, 5), (12, 12))):
        pool = sorted({_bits(rng.uniform(-2, 3)) for _ in range(4 * m)})
        xs = sorted(float(v) for v in rng.choice(pool, m, replace=False))
        ws = [_bits(rng.uniform(0.125, 2)) for _ in range(m)]
        al, be = _stieltjes(xs, ws, n)
        k = 64
        for kind, eps in ((np.float64, 2.0**-52), (np.float32, 2.0**-23)):
            fa, fb = _stieltjes(xs, ws, n, kind)
            for i in range(n):
                ea = abs(float(fa[i]) - al[i]) / (abs(al[i]) + mpmath.sqrt(be[i])) / eps
                eb = abs(float(fb[i]) - be[i]) / be[i] / eps
                k = max(k, _p2(4 * float(ea)), _p2(4 * float(eb)))
        out.extend("\t".join(["D", str(d), tag, *map(_g, vals)])
                   for tag, vals in (("X", xs), ("W", ws), ("A", al), ("B", be), ("K", [k])))
    return out


def tables() -> None:
    """Print FRESH_TABLES rows for tests/sverif.rs (nothing is written)."""
    sys.path.insert(0, str(ROOT / "tools" / "oracle"))
    families = importlib.import_module("families")
    mpmath.mp.dps = 60
    rng = np.random.default_rng(20261207)
    rows = [*_recurrence_tables(families, rng), *_gauss_tables(families),
            *_matrix_tables(rng), *_series_tables(rng), *_discrete_tables(rng)]
    print(f"// generator: tools/sverif/fresh_points.py --tables; mpmath {mpmath.__version__}; "
          f"numpy {np.__version__}; 60 digits; {dt.datetime.now(tz=dt.UTC).date()}")
    print("\n".join(rows))


AUDIT_DATE = "2026-12-08"
EVAL_ROWS = {
    "legendre": "seed", "chebyt": "seed", "chebyu": "seed",
    "hermite": "HERMITE-H-AND-HE-EVALUATION", "hermitenorm": "HERMITE-H-AND-HE-EVALUATION",
    "laguerre": "LAGUERRE-AND-GENERALIZED-LAGUERRE-EVALUATION",
    "genlaguerre": "LAGUERRE-AND-GENERALIZED-LAGUERRE-EVALUATION",
    "gegenbauer": "GEGENBAUER-AND-JACOBI-EVALUATION", "jacobi": "GEGENBAUER-AND-JACOBI-EVALUATION",
}
CLASSICAL = "row GAUSS-HERMITE-LAGUERRE-GEGENBAUER-JACOBI-RULES"
LEG_CHEB = "row GAUSS-LEGENDRE-AND-GAUSS-CHEBYSHEV-RULES"
SERIES = "row CLENSHAW-CHEBYSHEV-AND-LEGENDRE-SERIES"
RULE_ROWS = {
    "legendre": LEG_CHEB, "chebyt": LEG_CHEB, "chebyu": LEG_CHEB, "hermite": CLASSICAL,
    "hermitenorm": CLASSICAL, "laguerre": CLASSICAL, "genlaguerre": CLASSICAL,
    "gegenbauer": CLASSICAL, "jacobi": CLASSICAL,
}
ROOT_ALIASES = {
    "p": "legendre", "t": "chebyt", "u": "chebyu", "c": "chebyc", "s": "chebys", "j": "jacobi",
    "l": "laguerre", "la": "genlaguerre", "h": "hermite", "he": "hermitenorm",
    "cg": "gegenbauer", "ps": "sh_legendre", "ts": "sh_chebyt", "us": "sh_chebyu",
    "js": "sh_jacobi",
}
SHIFTED = "gap G-SHIFTED (shifted polynomials and rules on [0, 1])"
SCALED = "gap G-CHEBYSHEV-CS (Chebyshev C and S on [-2, 2])"
COEFFS = "gap G-COEFFICIENT-OBJECTS (power-basis coefficient or series objects)"
ALGEBRA = "gap G-SERIES-ALGEBRA (series constants, arithmetic and trimming)"
CALCULUS = "gap G-SERIES-CALCULUS (derivative and integral of a series)"
CONVERT = "gap G-BASIS-CONVERSION (basis conversion and construction from roots)"
FIT = "gap G-FIT-INTERPOLATION (fitting, interpolation, extrema points)"
ROOTS = "gap G-SERIES-ROOTS (companion matrix and roots of a polynomial or series)"
MULTI = "gap G-MULTIDIMENSIONAL (2-D and 3-D forms)"
WEIGHT = "gap G-WEIGHT-FUNCTION (pointwise weight function)"
POWER = "gap G-POWER-BASIS (monomial-basis polynomials)"
OTHER_SERIES = "gap G-OTHER-SERIES (Hermite and Laguerre series summation)"
INTEGRATORS = "gap G-INTEGRATORS (integration of a caller function)"
UNRELATED = "gap G-OTHER-FUNCTIONS (not a classical orthogonal polynomial or Gauss rule)"
ASSOCIATED = "excluded: Later, not in 0.1 (associated Legendre functions and spherical harmonics)"


def _scipy_target(name: str) -> str:
    """Map one scipy.special name of the orthogonal polynomial index."""
    special = {"gammaln": "row seed (Float ln_gamma, O1)",
               "assoc_laguerre": "row " + EVAL_ROWS["genlaguerre"]}
    if name in special:
        return special[name]
    kind, base = "object", name
    if name.startswith(("eval_", "roots_")):
        kind, base = name.split("_", 1)
    elif name.endswith("_roots"):
        kind, base = "roots", ROOT_ALIASES[name[: -len("_roots")]]
    if base.startswith("sh_"):
        target = SHIFTED
    elif base in ("chebyc", "chebys"):
        target = SCALED
    else:
        row = EVAL_ROWS[base]  # an unknown name stops the audit here
        target = {"eval": "row " + row, "roots": RULE_ROWS[base], "object": COEFFS}[kind]
    return target


def _numpy_target(module: str, name: str) -> str:
    """Map one name of numpy.polynomial or one of its six basis modules."""
    if module == "numpy.polynomial":
        return "gap G-NUMPY-NAMESPACE (submodule, class or print setting)"
    basis = module.rsplit(".", 1)[1]
    prefix = {"polynomial": "poly", "chebyshev": "cheb", "legendre": "leg", "hermite": "herm",
              "hermite_e": "herme", "laguerre": "lag"}[basis]
    if name in ("Polynomial", "Chebyshev", "Legendre", "Hermite", "HermiteE", "Laguerre"):
        return COEFFS
    if name in (f"{prefix}2poly", f"poly2{prefix}"):
        return CONVERT
    return _basis_target(basis, name.removeprefix(prefix))


def _basis_target(basis: str, op: str) -> str:
    """Map one operation of a numpy.polynomial basis module, given without its prefix."""
    quadratic = basis in ("chebyshev", "legendre")
    if op == "vander" and basis != "polynomial":
        key = {"hermite_e": "hermitenorm", "chebyshev": "chebyt"}.get(basis, basis)
        return f"row {EVAL_ROWS[key]} (all-orders fill form)"
    direct = {"gauss": LEG_CHEB if quadratic else CLASSICAL, "pts1": LEG_CHEB,
              "val": SERIES if quadratic else OTHER_SERIES}
    if basis == "polynomial":
        direct = {"val": POWER, "valfromroots": POWER, "vander": POWER}
    groups = {
        ALGEBRA: "zero one x domain line add sub mulx mul div pow trim",
        CALCULUS: "der int", CONVERT: "fromroots", FIT: "fit interpolate pts2",
        ROOTS: "roots companion", MULTI: "val2d val3d grid2d grid3d vander2d vander3d",
        WEIGHT: "weight",
    }
    for target, ops in groups.items():
        direct.update(dict.fromkeys(ops.split(), target))
    return direct[op]


def _mpmath_target(name: str) -> str:
    """Map one selected mpmath name."""
    if name in ("legendre", "chebyt", "chebyu", "hermite", "laguerre", "gegenbauer", "jacobi"):
        return "row " + EVAL_ROWS["genlaguerre" if name == "laguerre" else name]
    if name == "gauss_quadrature":
        return f"{CLASSICAL}; {LEG_CHEB} (its legendre01 type: G-SHIFTED)"
    if name in ("legenp", "legenq", "spherharm"):
        return ASSOCIATED
    if name.startswith("quad"):
        return INTEGRATORS
    return {"chebyfit": FIT, "polyval": POWER, "polyroots": ROOTS}.get(name, UNRELATED)


def _scipy_names() -> list:
    """List the names of the scipy.special orthogonal polynomial index."""
    sp = importlib.import_module("scipy.special")
    doc = sp.__doc__ or ""
    index = doc.split("Orthogonal polynomials\n---")[1].split("Hypergeometric functions")[0]
    names = set(re.findall(r"^   (\w+) +--", index, re.MULTILINE)) | {"gammaln"}
    names |= {n for n in sp.__all__ if n.endswith("_roots")}
    return [("scipy.special", n, _scipy_target(n)) for n in sorted(names)]


def _numpy_names() -> list:
    """List the public names of numpy.polynomial and its six basis modules."""
    bases = ("polynomial", "chebyshev", "legendre", "hermite", "hermite_e", "laguerre")
    out = []
    for module in ("numpy.polynomial", *(f"numpy.polynomial.{b}" for b in bases)):
        public = importlib.import_module(module).__all__
        out += [(module, n, _numpy_target(module, n)) for n in sorted(public)]
    return out


def _mpmath_names() -> list:
    """List the mpmath names selected by name stem or documentation words."""
    words = re.compile("orthogonal|Legendre|Chebyshev|Hermite|Laguerre|Gegenbauer|Jacobi|"
                       "quadrature|polynomial|spherical harmonic", re.IGNORECASE)
    stems = re.compile("quad|poly|cheby|legen|herm|lague|gegen|jacobi|spher|pcf", re.IGNORECASE)
    out = []
    for name in sorted(dir(mpmath)):
        obj = getattr(mpmath, name)
        if name.startswith("_") or isinstance(obj, ModuleType):
            continue
        if stems.search(name) or words.search((obj.__doc__ or "")[:300]):
            out.append(("mpmath", name, _mpmath_target(name)))
    return out


def _upstream_names() -> list:
    """List (module, name, target) from the installed pinned documentation."""
    pins = {"mpmath": "1.3.0", "scipy": "1.16.3", "numpy": "2.3.5"}
    for lib, pin in pins.items():
        found = importlib.import_module(lib).__version__
        if found != pin:
            msg = f"{lib} {found} is not the pinned {pin}"
            raise SystemExit(msg)
    return [*_scipy_names(), *_numpy_names(), *_mpmath_names()]


def names_table() -> str:
    """Render the D1.28 name map, one line for each module and target."""
    groups = {}
    names = _upstream_names()
    for module, name, target in names:
        groups.setdefault((module, target), []).append(f"`{name}`")
    lines = [f"{len(names)} names, read {AUDIT_DATE}.", "",
             "| Module | Maps to | Names |", "|---|---|---|"]
    lines += [f"| {m} | {t} | {', '.join(n)} |" for (m, t), n in groups.items()]
    return "\n".join(lines)


def citations_table() -> str:
    """Render each DLMF or paper citation of the src/ doc comments; none is marked read."""
    pattern = re.compile(r"Table \d+\.\d+\.\d+|\b(?:3\.5|18\.\d+)\.\d+(?:\u20133\.5\.\d+)?|"
                         r"Golub[\u2013-]Welsch|Golub and Welsch \(1969\)|Gautschi \(2004\)|"
                         r"Gragg and Harrod \(1984\)|Clenshaw \(1955\)|no source text was read")
    found = {}
    for path in sorted((ROOT / "src").rglob("*.rs")):
        docs = [line.strip()[3:].strip() for line in path.read_text().splitlines()
                if line.strip().startswith(("///", "//!"))]
        for hit in pattern.findall(" ".join(docs)):
            found.setdefault(hit, set()).add(path.relative_to(ROOT / "src").as_posix())
    lines = ["| Citation in item docs | Files under src/ | Read in this audit |", "|---|---|---|"]
    for hit, files in sorted(found.items()):
        if hit.startswith(("Table", "3.", "18.")):
            state = "unread (no network in this run); spec author's read date 2026-11-29 only"
        elif hit.startswith("no source"):
            state = "unread: the docs name no source, locator missing"
        else:
            state = "unread (text not available); locator missing"
        lines.append(f"| {hit} | {', '.join(sorted(files))} | {state} |")
    return "\n".join(lines)


def audit(*, check: bool) -> None:
    """Print the D1.28 and D6.2 tables, or require that the report holds them unchanged."""
    tables_by_item = {"D1.28": names_table(), "D6.2": citations_table()}
    if not check:
        print("\n\n".join(tables_by_item.values()))
        return
    report = (ROOT / "docs" / "sverif" / "report.md").read_text()
    stale = [item for item, text in tables_by_item.items() if text not in report]
    if stale:
        msg = f"docs/sverif/report.md does not hold the current table for {stale}"
        raise SystemExit(msg)
    print("audit: report holds the current D1.28 name map and D6.2 citation table")


def main() -> None:
    """Write independent evaluation references using the repository oracle definitions."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true", help="verify retained rows without writing")
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--tables", action="store_true", help="print FRESH_TABLES rows")
    ap.add_argument("--audit", action="store_true",
                    help="print the report tables for D1.28 and D6.2 (with --check: verify them)")
    args = ap.parse_args()
    if args.audit:
        audit(check=args.check)
        return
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
