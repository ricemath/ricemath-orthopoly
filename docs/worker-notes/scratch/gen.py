"""Scratch generator of python/README.md (not part of the product)."""

import ast
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
import check_pages as cp  # noqa: E402

BASE = cp.BASE
MD = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
STUB = ast.parse((ROOT / "python/pyrmathorthopoly/__init__.pyi").read_text(encoding="utf-8"))
ALIAS = {"_Pair": "tuple[float, float]", "_Lists": "tuple[list[float], list[float]]"}


def md_sections() -> dict[str, dict[str, str]]:
    out = {}
    for m in re.finditer(r"^### (.+?)\n(.*?)(?=^#{1,3} |\Z)", MD, re.MULTILINE | re.DOTALL):
        body = m.group(2)
        plain = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", body, re.DOTALL)
        meth = re.search(r"\*\*Method:\*\*(.*?)(?:\n\s*\n|\Z)", body, re.DOTALL)
        fails = re.search(r"\*\*It fails when:\*\*(.*?)\*\*Method", body, re.DOTALL)
        out[m.group(1).strip().strip("`")] = {
            "plain": " ".join(plain.group(1).split()),
            "method": " ".join(meth.group(1).split()) if meth else "",
            "fails": fails.group(1) if fails else "",
        }
    return out


SEC = md_sections()
SEC["max_order"] = {
    "plain": "Tells you the largest order, index or length that the library accepts: 1,048,576. Use it to check your input before a call.",
    "method": "It returns the constant 2^20.",
    "fails": "",
}


def stub_defs() -> dict[str, dict]:
    defs = {}
    for node in STUB.body:
        if isinstance(node, ast.FunctionDef):
            args = [a.arg for a in node.args.args]
            ann = [ast.unparse(a.annotation) for a in node.args.args]
            defaults = [None] * (len(args) - len(node.args.defaults)) + [
                ast.unparse(d) for d in node.args.defaults
            ]
            ret = ast.unparse(node.returns)
            sig = ", ".join(
                f"{n}: {t}" + (f" = {d}" if d is not None else "")
                for n, t, d in zip(args, ann, defaults)
            )
            defs[node.name] = {"args": args, "ann": ann, "ret": ret, "sig": sig}
    return defs


DEFS = stub_defs()


def alias(text: str) -> str:
    for k, v in ALIAS.items():
        text = text.replace(k, v)
    return text


ERRB = "of `OrthopolyError`, built-in base `Exception`"


def err(cls: str, cause: str, fix: str) -> str:
    return f"- `{cls}` (subclass {ERRB}): {cause} {fix}"


FAMS = {
    "legendre_p": ("Legendre", "", "(3, 0.5)", "Most uses take `x` from -1 to 1."),
    "chebyshev_t": ("Chebyshev (first kind)", "", "(4, 0.5)", "Most uses take `x` from -1 to 1."),
    "chebyshev_u": ("Chebyshev (second kind)", "", "(4, 0.5)", "Most uses take `x` from -1 to 1."),
    "hermite_h": ("Hermite (physicists')", "", "(3, 0.5)", "Any finite number is allowed."),
    "hermite_he": ("Hermite (probabilists')", "", "(3, 0.5)", "Any finite number is allowed."),
    "laguerre_l": ("Laguerre", "", "(3, 1.0)", "Most uses take `x` of 0 or more."),
    "gen_laguerre_l": ("generalized Laguerre", "alpha", "(3, 0.5, 1.0)", "Most uses take `x` of 0 or more."),
    "gegenbauer_c": ("Gegenbauer", "lam", "(3, 1.5, 0.5)", "Most uses take `x` from -1 to 1."),
    "jacobi_p": ("Jacobi", "alpha beta", "(3, 0.5, 1.5, 0.25)", "Most uses take `x` from -1 to 1."),
}
SHAPE = {
    "alpha": "Finite and greater than -1.",
    "beta": "Finite and greater than -1.",
    "lam": "Finite, greater than -1/2 and not 0.",
}
SHAPE_MEAN = {
    "alpha": "The first shape parameter (the only one for Laguerre).",
    "beta": "The second shape parameter.",
    "lam": "The shape parameter.",
}


def row(fn: str, arg: str, typ: str, kind: str, famhint: str) -> tuple[str, str, str, str]:
    """Return unit, meaning, limits for one argument."""
    if arg == "n":
        if kind == "gauss":
            lim = "2 to 1,048,576." if "lobatto" in fn else "1 to 1,048,576."
            return "none", "The number of nodes.", lim
        return "none", "The order of the polynomial.", "0 to 1,048,576 (`max_order()`)."
    if arg == "x":
        word = "sum" if kind == "series" else "value" if not fn.endswith("_all") else "values"
        if kind == "series":
            return "none", f"The point where you want the {word}.", "Finite (not NaN, not infinite)."
        return "none", f"The point where you want the {word}.", f"Finite (not NaN, not infinite). {famhint}"
    if arg == "length":
        if kind == "table":
            return "none", "The number of steps in the table.", "1 to 1,048,576."
        return "none", "The number of orders. The list holds orders 0 to `length - 1`.", "1 to 1,048,577."
    if arg in SHAPE:
        mean = SHAPE_MEAN[arg]
        if fn.startswith("gen_laguerre") or fn.startswith("gauss_gen_laguerre"):
            mean = "The shape parameter. The value 0 gives the plain Laguerre polynomial."
        if "jacobi" in fn:
            mean = SHAPE_MEAN[arg].replace(" (the only one for Laguerre)", "")
        if fn.startswith("gauss_gegenbauer") or fn.startswith("gegenbauer"):
            mean = "The shape parameter."
        return "none", mean, SHAPE[arg]
    if arg == "family":
        return "none", "The family: a `Family` member or its integer code (0 to 7).", "A known family."
    if arg == "a":
        return "none", "The first shape parameter: `alpha` for Laguerre and Jacobi, `lam` for Gegenbauer. Other families ignore it.", "Finite, in the range of the family (see `family_check`)."
    if arg == "b":
        return "none", "The second shape parameter: `beta` for Jacobi. Other families ignore it.", "Finite and greater than -1 for Jacobi."
    if arg == "k":
        return "none", "The step: you get the coefficient pair of step `k`.", "0 to 1,048,576."
    if arg == "coeffs":
        return "unit of the curve", "The factor of each polynomial. Entry `k` goes with order `k`.", "1 or more entries; each finite."
    if arg == "alpha":
        return "unit of your variable", "The first number of each recurrence pair.", "Each finite."
    if arg == "nodes":
        return "unit of your variable", "The points of the measure.", "1 or more entries; each finite."
    if arg == "weights":
        return "mass", "The mass of each point.", "Same length as `nodes`; each finite and greater than 0."
    if arg == "m":
        return "none", "The number of coefficient pairs you want.", "1 up to the number of nodes."
    raise KeyError(arg)


def kind_of(fn: str) -> str:
    if fn.startswith("gauss_"):
        return "gauss"
    if fn.endswith("_series"):
        return "series"
    if fn == "recurrence_table":
        return "table"
    if fn in ("stieltjes", "lanczos"):
        return "measure"
    return "other"


def errors(fn: str, d: dict, md_key: str) -> list[str]:
    args = d["args"]
    kind = kind_of(fn)
    out: list[str] = []
    fails = SEC[md_key]["fails"]
    if fn in ("family_support", "family_is_symmetric"):
        out.append(err("UnknownFamilyError", "`family` is not a known family code.", "Pass a `Family` member or a code from 0 to 7."))
        return out + ["- `TypeError` (built-in): `family` is not a number. Pass a `Family` member or an integer."]
    if fn == "max_order":
        return ["- None. This function does not fail."]
    if "x" in args:
        out.append(err("InvalidInputError", "`x` is NaN or infinite.", "Pass a finite `x`."))
    if "family" in args:
        out.append(err("UnknownFamilyError", "`family` is not a known family code.", "Pass a `Family` member or a code from 0 to 7."))
    shapes = [a for a in args if a in SHAPE or a in ("a", "b")]
    if shapes:
        out.append(err("InvalidInputError", "a shape parameter is NaN, infinite or outside its range (the exception `reason` names it).", "Use a value in the range of the family: Laguerre and Jacobi need `alpha > -1`, Jacobi needs `beta > -1`, Gegenbauer needs `lam > -1/2` and not 0."))
    if kind == "gauss" and "lobatto" in fn:
        out.append(err("InvalidInputError", "`n` is less than 2.", "Pass `n` of 2 or more."))
    if "n" in args and kind != "gauss" or "k" in args:
        name = "n" if "n" in args else "k"
        out.append(err("OrderTooLargeError", f"`{name}` is above 1,048,576.", f"Pass a smaller `{name}`."))
    if "n" in args and kind == "gauss":
        out.append(err("EmptySliceError", "`n` is 0.", "Pass `n` of 1 or more."))
        out.append(err("OrderTooLargeError", "`n` is above 1,048,576.", "Pass a smaller `n`."))
    if "length" in args:
        out.append(err("EmptySliceError", "`length` is 0.", "Pass `length` of 1 or more."))
        out.append(err("OrderTooLargeError", "`length` is above 1,048,577 (1,048,576 for a table).", "Pass a smaller `length`."))
    if fn in ("chebyshev_series", "legendre_series"):
        out.append(err("EmptySliceError", "`coeffs` has no entry.", "Pass at least 1 coefficient."))
        out.append(err("InvalidInputError", "a coefficient is NaN or infinite.", "Pass finite coefficients."))
    if fn == "gauss_from_recurrence":
        out.append(err("EmptySliceError", "`alpha` is empty.", "Pass at least 1 entry."))
        out.append(err("LengthMismatchError", "`alpha` and `beta` have different lengths.", "Pass two lists of the same length."))
        out.append(err("InvalidInputError", "an entry is NaN or infinite, or an entry of `beta` is 0 or less.", "Pass finite `alpha` and positive `beta`."))
    if kind == "measure":
        out.append(err("EmptySliceError", "`nodes` or `weights` is empty.", "Pass at least 1 point."))
        out.append(err("LengthMismatchError", "`nodes` and `weights` differ in length, or `m` is 0 or more than the number of nodes.", "Pass equal lengths and `m` from 1 to the number of nodes."))
        out.append(err("InvalidInputError", "a node is NaN or infinite, or a weight is not finite and above 0.", "Pass finite nodes and positive weights."))
    if kind == "table":
        pass
    if "sweeps" in fails or "overflow" in fails or "converge" in fails:
        out.append(err("NoConvergenceError", "the method does not converge, or a value overflows.", "Use a smaller size or other parameters."))
    ints = [a for a in args if a in ("n", "k", "length", "m")]
    if ints:
        out.append("- `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.")
    out.append("- `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.")
    return out


def example(fn: str) -> str:
    imp = "import pyrmathorthopoly as op\n\n"
    m = re.fullmatch(r"(.+?)(_with_derivative|_all)?", fn)
    base, suf = m.group(1), m.group(2)
    if base in FAMS:
        _, ps, args, _ = FAMS[base]
        a = args.strip("()").split(", ")
        n, rest = a[0], a[1:]
        if suf is None:
            return imp + f"print(f\"{{op.{fn}({', '.join(a)}):.6f}}\")\n"
        if suf == "_with_derivative":
            return imp + f"value, slope = op.{fn}({', '.join(a)})\nprint(f\"value = {{value:.6f}}, slope = {{slope:.6f}}\")\n"
        return imp + f"values = op.{fn}({', '.join(rest + ['4'])})\nprint([round(v, 6) for v in values])\n"
    table = {
        "recurrence_coefficients": "alpha, beta = op.recurrence_coefficients(op.Family.LEGENDRE, 2)\nprint(f\"alpha = {alpha:.6f}, beta = {beta:.6f}\")\n",
        "recurrence_table": "alpha, beta = op.recurrence_table(op.Family.LEGENDRE, 3)\nprint([round(v, 6) for v in alpha])\nprint([round(v, 6) for v in beta])\n",
        "chebyshev_series": "print(f\"{op.chebyshev_series([1.0, 2.0, 3.0], 0.5):.6f}\")\n",
        "legendre_series": "print(f\"{op.legendre_series([1.0, 2.0, 3.0], 0.5):.6f}\")\n",
        "stieltjes": "alpha, beta = op.stieltjes([-1.0, 0.0, 1.0], [1.0, 1.0, 1.0], 3)\nprint([round(v, 6) for v in alpha])\nprint([round(v, 6) for v in beta])\n",
        "lanczos": "alpha, beta = op.lanczos([-1.0, 0.0, 1.0], [1.0, 1.0, 1.0], 3)\nprint([round(v, 6) for v in alpha])\nprint([round(v, 6) for v in beta])\n",
        "gauss_from_recurrence": "alpha, beta = op.recurrence_table(op.Family.LEGENDRE, 3)\nnodes, weights = op.gauss_from_recurrence(alpha, beta)\nprint([round(v, 6) for v in nodes])\nprint([round(v, 6) for v in weights])\n",
        "family_check": "print(op.family_check(op.Family.JACOBI, 0.5, 1.5))\n",
        "family_support": "print(op.family_support(op.Family.LAGUERRE, 0.5))\n",
        "family_is_symmetric": "print(op.family_is_symmetric(op.Family.HERMITE_H))\n",
        "max_order": "print(op.max_order())\n",
    }
    if fn in table:
        return imp + table[fn]
    gargs = {"gauss_gen_laguerre": "0.5, 3", "gauss_gegenbauer": "1.5, 3", "gauss_jacobi": "0.5, 1.5, 3"}.get(fn, "3")
    return imp + f"nodes, weights = op.{fn}({gargs})\nprint([round(v, 6) for v in nodes])\nprint([round(v, 6) for v in weights])\n"


def run(code: str) -> str:
    env = dict(os.environ, PYTHONPATH=str(ROOT / "python"))
    return subprocess.run([sys.executable, "-"], input=code, capture_output=True, text=True, env=env, check=True, timeout=60).stdout


def block(code: str, indent: str = "") -> str:
    out = run(code)
    lines = ["```python"] + code.rstrip("\n").split("\n") + ["```", "", "Output:", "", "```text"] + out.rstrip("\n").split("\n") + ["```"]
    return "\n".join((indent + l) if l else "" for l in lines)


def result_text(ret: str, fn: str) -> str:
    r = alias(ret)
    if r == "float":
        return "`float`. No unit. The value of the polynomial or of the sum." if "series" not in fn else "`float`. The value of the sum, in the unit of the curve."
    if r == "None":
        return "`None`. The call returns nothing when the parameters are allowed."
    if r == "bool":
        return "`bool`. `True` when the polynomials are mirror images about zero, `False` when not."
    if fn.endswith("_with_derivative"):
        return "`tuple[float, float]`. The value and the slope, in this order."
    if fn.endswith("_all"):
        return "`list[float]`. Entry `k` is the value for order `k`. The list has `length` entries."
    if fn == "family_support":
        return "`tuple[float, float]`. The low end and the high end of the range. An end can be `inf`."
    if fn == "recurrence_coefficients":
        return "`tuple[float, float]`. The pair `(alpha, beta)` of step `k` (monic form)."
    if fn == "recurrence_table":
        return "`tuple[list[float], list[float]]`. The lists `alpha` and `beta`, with `length` entries each. `beta[0]` is the total mass."
    if fn in ("stieltjes", "lanczos"):
        return "`tuple[list[float], list[float]]`. The lists `alpha` and `beta`, with `m` entries each. `beta[0]` is the total mass."
    return "`tuple[list[float], list[float]]`. The lists `nodes` and `weights`. The nodes are in increasing order. Both lists have the same length."


def section(fn: str, d: dict) -> str:
    base = re.sub(r"_f32$", "", fn)
    md_key = {"family_check": "Family::check", "family_support": "Family::support", "family_is_symmetric": "Family::is_symmetric"}.get(base, base)
    if md_key not in SEC:
        raise KeyError(md_key)
    s = SEC[md_key]
    kind = kind_of(base)
    root = re.sub(r"(_with_derivative|_all)$", "", base)
    famhint = FAMS[root][3] if root in FAMS else ""
    L = [f"### `{base}`", "", f"- **In plain words:** {s['plain']}", ""]
    L += [f"- **Call:** `def {base}({alias(d['sig'])}) -> {alias(d['ret'])}`. The form `{base}_f32` has the same arguments. It rounds the inputs and the result to f32.", ""]
    if d["args"]:
        L += ["- **Inputs:**", "", "  | Name | Type | Unit | Meaning | Limits |", "  | --- | --- | --- | --- | --- |"]
        for a, t in zip(d["args"], d["ann"]):
            unit, mean, lim = row(base, a, t, kind, famhint)
            L.append(f"  | `{a}` | `{alias(t)}` | {unit} | {mean} | {lim} |")
        L.append("")
    else:
        L += ["- **Inputs:** None.", ""]
    L += [f"- **Result:** {result_text(d['ret'], base)}", ""]
    L += ["- **Errors:**", ""] + ["  " + e for e in errors(base, d, md_key)] + [""]
    L += ["- **Example:**", "", block(example(base), "  "), ""]
    L += [f"- **Method:** {s['method']}" if s["method"] else "- **Method:** It reads the answer from a table of families.", ""]
    return "\n".join(L)


def intro_words() -> tuple[str, str]:
    m = re.search(r"## In plain words\n\n(.*?)\n\n## Words to know\n\n(.*?)\n\n## ", MD, re.DOTALL)
    words = [l for l in m.group(2).split("\n") if not re.match(r"- \*\*(slice|`f32` and `f64`|`MAX_ORDER`)", l)]
    return " ".join(m.group(1).split()), "\n".join(words)


def main() -> None:
    bases = [n for n in DEFS if not n.endswith("_f32")]
    groups = [
        ("Polynomial values", [b for b in bases if re.match(r"(legendre_p|chebyshev_[tu]|hermite_he?|laguerre_l|gen_laguerre_l|gegenbauer_c|jacobi_p)(_with_derivative|_all)?$", b)]),
        ("Recurrence coefficients and families", ["recurrence_coefficients", "recurrence_table", "stieltjes", "lanczos", "family_check", "family_support", "family_is_symmetric"]),
        ("Gauss rules", [b for b in bases if b.startswith("gauss_")]),
        ("Series sums", ["chebyshev_series", "legendre_series"]),
        ("Limits", ["max_order"]),
    ]
    plain, words = intro_words()
    first = lambda fn: re.sub(r"(?<=[.])\s.*", "", SEC[{"family_check": "Family::check", "family_support": "Family::support", "family_is_symmetric": "Family::is_symmetric"}.get(fn, fn)]["plain"]) if fn != "max_order" else "Tells you the largest order that the library accepts."
    P = []
    P += ["# pyrmathorthopoly", "", cp.LANGUAGES, "", plain, "", "Words to know:", "", words, "", "- **`float`**: a Python decimal number.", "- **`NaN`**: A value that means 'not a number'.", ""]
    P += ["## Install", "", "```sh", "pip install pyrmathorthopoly", "```", "",
          "You need Python 3.11 or newer.", "Wheels are built for these platforms:", "",
          "- Linux x86_64 (manylinux and musllinux).", "- Linux aarch64 (manylinux).", "- macOS x86_64 and arm64.", "- Windows x64.", "",
          "A wheel has no runtime dependency, and you do not need Rust.", "Use this line to import the package:", "", "```python", "import pyrmathorthopoly as op", "```", "",
          f"For more, read the [install guide]({BASE}docs/python-install.md) the [wheel notes]({BASE}docs/python-wheels.md) and the [Python notes]({BASE}docs/python-notes.md).", ""]
    q1 = ("import pyrmathorthopoly as op\n\nvalue, slope = op.legendre_p_with_derivative(3, 0.5)\n"
          "print(f\"P_3(0.5) = {value}, slope = {slope:.4f}\")\n\nnodes, weights = op.gauss_legendre(3)\n"
          "integral = sum(w * x * x for x, w in zip(nodes, weights))\nprint(f\"Integral of x^2 = {integral:.12f}\")\n")
    q2 = ("import pyrmathorthopoly as op\n\ntry:\n    op.gegenbauer_c(2, 0.0, 0.5)\nexcept op.InvalidInputError as error:\n"
          "    print(f\"Invalid parameter: {error.name}\")\n    print(error)\n")
    P += ["## Quick start", "", "This program gets the value and the slope of a Legendre polynomial.", "Then it finds the area under `x**2` from -1 to 1 with a 3-node Gauss-Legendre rule.", "",
          block(q1), "", "This program shows an error. The parameter `lam` of a Gegenbauer polynomial cannot be 0.", "", block(q2), ""]
    P += ["## Functions", "", "Each function has an `_f32` form, for example `legendre_p_f32`. It rounds inputs and results to f32.", "The sections that follow explain each function.", ""]
    for title, names in groups:
        P += [f"**{title}:**", ""] + [f"- [`{n}`](#{n}): {first(n)}" for n in names] + [""]
    for title, names in groups:
        P += [f"### {title}".replace("### ", "<!-- group: ") + " -->", ""]
        for n in names:
            P += [section(n, DEFS[n])]
    ex = ("import pyrmathorthopoly as op\n\ntry:\n    op.legendre_p(2**21, 0.5)\nexcept op.OrthopolyError as error:\n"
          "    print(type(error).__name__, error.status_name)\n    print(error.name, error.value, error.limit)\n")
    P += ["## Errors", "", "The library errors are subclasses of `OrthopolyError`, which is a subclass of the built-in `Exception`.", "An `OrthopolyError` has these attributes: `status`, `status_name`, `name` (the argument at fault), `reason`, `value`, `limit`, `found`, `expected` and `family`.", "", block(ex), "",
          "- `InvalidInputError`: an input is not finite or not in its range.", "- `OrderTooLargeError`: an order, index or length is more than 1,048,576.", "- `LengthMismatchError`: paired lengths do not agree.", "- `EmptySliceError`: a necessary list is empty.", "- `NoConvergenceError`: an iteration or numerical result fails.", "- `UnknownFamilyError`: a family code is not known.", "",
          "These errors are not subclasses of `OrthopolyError`:", "", "- `ValueError` (built-in): a count is negative or not a whole number.", "- `TypeError` (built-in): an argument has an incorrect type.", "- `LibraryNotFoundError` (a built-in `OSError`): the C library of a source checkout does not load.", "",
          f"How the package finds its library is in the [Python guide]({BASE}docs/python.md).", ""]
    P += ["## Number types", "", "- Pass Python numbers, and lists or sequences of numbers.", "- Pass a `Family` member or its integer code (0 to 7) as a family.", "- A function without a suffix calculates in f64 (about 16 digits).", "- A function with `_f32` rounds inputs and results to f32 (about 7 digits).", "- Both forms return Python `float` values, `tuple` values and `list` values. No function returns a class with fields.", "- `Family` is an `enum.IntEnum`: `LEGENDRE` 0, `CHEBYSHEV_T` 1, `CHEBYSHEV_U` 2, `HERMITE_H` 3, `HERMITE_HE` 4, `LAGUERRE` 5, `GEGENBAUER` 6, `JACOBI` 7.", ""]
    P += ["## Accuracy", "", "The results are compared with reference values that were found in two other ways: by high-precision numbers (60 digits) and by a second formula.",
          f"The [validation report]({BASE}docs/validation-report.json) records 45 routines for each of f64 and f32.", "Its largest errors are scaled errors, so do not compare them as absolute errors.", "A measured error is not a promise for each accepted input.", ""]
    P += ["## Release notes", "", "Newest first. The [full changelog](" + BASE + "CHANGELOG.md) lists all changes.", "",
          "**Python 0.1.1 (2026-12-13)**", "", "- First Python release: the package `pyrmathorthopoly` on PyPI.", "- It calls the Rust core, so it gives the same results as the Rust crate.", "- It has the 45 functions of this page, each with an `_f32` form.", ""]
    P += ["## Help", "", f"Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-orthopoly/issues).", "", cp.FOOTER, ""]
    text = "\n".join(P)
    text = re.sub(r"<!-- group: .*? -->\n\n", "", text)
    (ROOT / "python/README.md").write_text(text, encoding="utf-8")


main()
