"""Generate the uncertainty inventory and seam measurements; never call the Rust crate.

Run: nice -n 10 python3 tools/oracle/gen_uncertainty_scope.py
Definitions: families.py, evaluated with mpmath at 50 decimal digits.
"""

import re
from collections.abc import Callable
from pathlib import Path

import families
import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]


def public_functions() -> list[tuple[str, str]]:
    """Read declarations in public modules, Family and the public Float trait."""
    lib = (ROOT / "src/lib.rs").read_text()
    modules = [*re.findall(r"^pub mod (\w+);", lib, re.MULTILINE), "family"]
    result = []
    for module in modules:
        source = (ROOT / f"src/{module}.rs").read_text()
        result.extend(
            (f"{module}::{name}", signature)
            for name, signature in re.findall(
                r"pub fn (\w+)([^{}]*?)\{",
                source,
            )
        )
    source = (ROOT / "src/float.rs").read_text().split("pub trait Float:")[1].split("\n}")[0]
    result.extend((f"Float::{name}", "helper") for name in re.findall(r"\bfn (\w+)\(", source))
    return sorted(result)


def disposition(name: str, signature: str) -> tuple[str, str, str]:
    """Classify each declaration by its input/output shape and source domain."""
    short = name.rsplit("::", maxsplit=1)[-1]
    fixed = {
        "Float::": ("out: numeric trait helper", "primitive operation", "helper"),
        "family::": ("out: family metadata or validation helper", "Family parameters", "helper"),
        "assoc_legendre::": (
            "out: uncertainty form deferred; see docs/expansion/associated-legendre-rs.md",
            "l, m, x or theta, phi, phase",
            "deferred",
        ),
        "zernike::": (
            "out: uncertainty form deferred; see docs/expansion/zernike-polynomials-rs.md",
            "n, m, rho, theta or x, y, coefficients",
            "deferred",
        ),
    }
    for prefix, row in fixed.items():
        if name.startswith(prefix):
            return row
    if "batch" in name:
        return "out: batch/SIMD or kernel selection helper", "slices or metadata", "batch"
    if "[T]" in signature:
        return "out: array input or output", "caller slices", "array"
    limits = "n in 0..=MAX_ORDER; finite x"
    seams = "E: smooth finite recurrence; O: overflow"
    if short == "recurrence_coefficients":
        return (
            "in scope",
            "k in 0..=MAX_ORDER; finite alpha,beta > -1; finite lambda > -0.5 and != 0",
            "R: k=0/1/general; J: alpha=beta; G: lambda=0; B/O",
        )
    if short.startswith("gen_laguerre"):
        limits += "; finite alpha > -1"
        seams += "; B: alpha=-1"
    elif short.startswith("gegenbauer"):
        limits += "; finite lambda > -0.5 and != 0"
        seams += "; G: lambda=0; B: lambda=-0.5"
    elif short.startswith("jacobi"):
        limits += "; finite alpha,beta > -1"
        seams += "; B: alpha=-1 or beta=-1"
    return "in scope", limits, seams


def seam_row(label: str, function: Callable[[families.Num], families.Num], at: families.Num) -> str:
    """Measure analytic one-sided limits and derivatives at a removable seam."""
    # A nonzero distance avoids evaluation at the excluded input itself.
    h = mp.mpf("1e-20")
    left, right = function(at - h), function(at + h)
    sl, sr = mp.diff(function, at - h), mp.diff(function, at + h)
    # Remove the first-order displacement to estimate the limits at the seam.
    step = (right - h * sr) - (left + h * sl)
    classification = "corner (smooth)" if abs(step) <= mp.mpf("1e-8") else "jump"
    values = [str(mp.nstr(v, 18)) for v in (step, sl, sr)]
    return f"| {label} | {' | '.join(values)} | {classification} |"


def measurements() -> list[str]:
    """Calculate the real-input branches present in the scalar source routines."""
    one, zero, x = mp.mpf(1), mp.mpf(0), mp.mpf("0.25")
    rows = []
    for component, label in ((0, "value"), (1, "x derivative")):

        def value(a: families.Num, component: int = component) -> families.Num:
            return families.run("gegenbauer", 4, x, a, zero, one)[component][-1]

        rows.append(seam_row(f"G: gegenbauer_c {label}, n=4, x=0.25, lambda=0", value, zero))
    for k in (0, 1, 2):
        for component, label in ((0, "alpha_k"), (1, "beta_k")):

            def jacobi(a: families.Num, k: int = k, component: int = component) -> families.Num:
                return families.monic("jacobi", k, a, x, one)[component]

            rows.append(seam_row(f"J: Jacobi {label}, k={k}, beta=0.25, alpha=0.25", jacobi, x))

            def gegenbauer(a: families.Num, k: int = k, component: int = component) -> families.Num:
                if k == 1:
                    return zero if component == 0 else one / (2 * (a + 1))
                return families.monic("gegenbauer", k, a, zero, one)[component]

            rows.append(seam_row(f"G: Gegenbauer {label}, k={k}, lambda=0", gegenbauer, zero))
    return rows


def main() -> None:
    """Write the complete table and reproducible measurement report."""
    lines = [
        "# Uncertainty scope of the plain API",
        "",
        "Generated by `tools/oracle/gen_uncertainty_scope.py`; rerun with",
        "",
        "```sh",
        "nice -n 10 python3 tools/oracle/gen_uncertainty_scope.py",
        "```",
        "",
        (
            "This is an inventory for adding uncertainty later. Plain calls retain their "
            "existing signatures and result bits."
        ),
        "",
        (
            "All generic real arguments and results support f64 and f32. MAX_ORDER is "
            "1048576. Orders and family tags stay exact."
        ),
        (
            "A scalar real input and a scalar or pair result are in scope. Arrays, "
            "batch/SIMD calls and helpers are excluded."
        ),
        (
            "Root re-exports are aliases of the module functions below. C functions "
            "mirror these routines with f64/f32 suffix variants; their declarations are "
            "pinned separately."
        ),
        "",
        "| Public function | Disposition | Input limits | Seams or exclusion |",
        "|---|---|---|---|",
    ]
    for name, signature in public_functions():
        status, limits, seams = disposition(name, signature)
        lines.append(f"| `{name}` | {status} | {limits} | {seams} |")
    lines.extend(
        [
            "",
            "## Reading the seams",
            "",
            (
                "Source inspection: src/legendre.rs, chebyshev.rs, hermite.rs, laguerre.rs, "
                "gegenbauer.rs and jacobi.rs call the same forward recurrence in "
                "src/recur.rs."
            ),
            (
                "E: within finite arithmetic there are no real-input formula switches, tables"
                " or clamps in these evaluators. Zeros and x=-1,0,1 are smooth polynomial "
                "points. The derivative variants return both the value and the x slope; their"
                " uncertainty Jacobian also needs second and parameter derivatives."
            ),
            (
                "R: src/recurrence.rs selects k=0 (weight integral), k=1 (cancelled form for "
                "Chebyshev T, Gegenbauer and Jacobi) and the general formula. Legendre, "
                "Chebyshev U, Hermite H/He and Laguerre also distinguish k=0. These are exact"
                " integer regimes: no real-input left/right slope across k is defined. Do not"
                " propagate uncertainty through k or family tags."
            ),
            (
                "J: src/recurrence.rs sets Jacobi alpha_k to exactly zero when alpha=beta. "
                "The two real-input limits match the rational expression. The limiting alpha "
                "derivative is generally nonzero: differentiating only the equality branch "
                "would lose it. Each k regime is sampled below; beta_k has no equality branch"
                " but is included as the second output."
            ),
            (
                "G: src/family.rs rejects lambda=0 even though both real-input sides are "
                "valid. Polynomial and monic-coefficient continuations are smooth through "
                "that hole. The table measures both components, with x fixed for polynomial "
                "values. At other n and x the polynomial continuation remains smooth; slopes "
                "vary with those inputs."
            ),
            (
                "B: alpha=-1, beta=-1, lambda=-0.5 and nonfinite inputs are validation "
                "boundaries. There is no valid other side and hence no numerical step or two-"
                "sided slope to classify. Reject an uncertainty interval that reaches such a "
                "boundary; do not treat an error as a numeric value. A Gegenbauer interval "
                "containing zero also intersects an excluded point despite its smooth "
                "continuation."
            ),
            (
                "O: src/recur.rs switches from finite recurrence to signed infinity on a "
                "nonfinite intermediate; derivative variants can switch independently for "
                "either component and finish the value alone. src/recurrence.rs uses unscaled"
                " arithmetic and log-gamma/exp for weight integrals, so extreme finite "
                "parameters can also cause nonfinite results. These overflow surfaces depend "
                "on order, parameters and precision. A finite-to-infinity transition is a "
                "jump of unbounded size, with a finite-side mathematical slope and an "
                "undefined infinite-side slope. Intermediate overflow can precede "
                "mathematical overflow; these are not safe corners. Stay within a finite "
                "neighborhood in the working precision. mpmath models the finite mathematical"
                " continuation, not the IEEE overflow threshold."
            ),
            (
                "No callback or exact-only scalar numerical function is present. Float "
                "methods and Family metadata are listed as helpers; their internal libm "
                "regimes are outside this uncertainty surface."
            ),
            "",
            "## Measured removable seams",
            "",
            (
                f"Calculated independently with families.py and mpmath {mp.__version__}, "
                "50 decimal digits. No library calls."
            ),
            (
                "The step is right limit minus left limit. At distance h=1e-20 on each side, "
                "the generator subtracts the first-order displacement and differentiates with"
                " mpmath. Values below are rounded to 18 significant digits. Residual steps "
                "are numerical limit-estimation error, not a claimed exact jump."
            ),
            (
                "For a typical expected output std_dev of 1e-6 (dimensionless), the owner's "
                "corner threshold is 1e-8. A step at most that threshold is called corner "
                "here, including a smooth join; a larger step is a jump. This std_dev is "
                "illustrative, not a guaranteed caller uncertainty. Slopes are with respect "
                "to the varied parameter. For pairs the rule applies component by component."
            ),
            "",
            "| Seam and component | Step | Left slope | Right slope | Result |",
            "|---|---|---|---|---|",
            *measurements(),
            "",
            "## Release notes",
            "",
            (
                "Added a complete plain Rust function inventory and a reproducible seam "
                "survey for the uncertainty extension."
            ),
            "",
        ]
    )
    (ROOT / "docs/uncertainty-scope.md").write_text("\n".join(lines))


if __name__ == "__main__":
    with mp.workdps(50):
        main()
