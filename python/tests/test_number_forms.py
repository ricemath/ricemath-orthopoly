# Copyright 2027 Kevin J. Rice
"""Catalog-driven number dispatch and checked conversion contracts."""

import csv
import inspect
import os
import subprocess
import sys
from fractions import Fraction
from operator import itemgetter
from pathlib import Path
from typing import SupportsFloat, cast

import pyrmathorthopoly as op
import pytest
from pyrmathorthopoly._number_catalog import CATALOG
from pyrmathorthopoly._number_forms import _wrap


def test_integer_loss_is_an_error() -> None:
    """Given an inexact integer, when a rounded form gets it, then it fails."""
    with pytest.raises((ValueError, op.InvalidInputError)):
        op.legendre_p(1, 2**53 + 1)


def test_fraction_dispatch() -> None:
    """Given a Fraction, when evaluated, then its rounded form agrees with plain."""
    assert op.legendre_p(2, Fraction(1, 2)) == op.legendre_p(2, 0.5)


ROOT = Path(__file__).resolve().parents[2]
with (ROOT / "docs/number-forms.tsv").open() as _stream:
    ROWS = list(csv.DictReader(_stream, delimiter="\t"))
SCALARS = [row for row in ROWS if CATALOG.get(row["function"], {}).get("ratio")]


def _example(row: dict[str, str]) -> list:
    """Read the shared scalar example without manufacturing reference values."""
    enums = {
        "Phase::CondonShortley": 0,
        "Phase::Omitted": 1,
        "Normalisation::Unit": 0,
        "Normalisation::Orthonormal": 1,
    }
    entry = CATALOG[row["function"]]
    inputs = [(t, n) for t, n in entry["params"] if "*" not in t]
    tokens = row["example"].replace("_f64", "").split(",")
    assert len(tokens) == len(inputs)
    return [
        float(token)
        if kind == "double"
        else enums.get(token.strip())
        if "::" in token
        else int(token)
        for (kind, _), token in zip(inputs, tokens, strict=True)
    ]


@pytest.mark.parametrize("row", SCALARS, ids=itemgetter("function"))
def test_each_scalar_form(row: dict[str, str]) -> None:
    """Given each catalog example, when forms run, then rounded values agree."""
    name, args = row["function"], _example(row)
    inputs = [t for t, _ in CATALOG[name]["params"] if "*" not in t]
    plain = getattr(op, name)(*args)
    ratios = [Fraction(str(v)) if t == "double" else v for t, v in zip(inputs, args, strict=True)]
    assert getattr(op, name)(*ratios) == plain
    integers = [int(v) if t == "double" else v for t, v in zip(inputs, args, strict=True)]
    # Gegenbauer lambda must be nonzero; preserve this domain for the integer example.
    if "gegenbauer" in name and integers[1] == 0:
        integers[1] = 1
    floats = [float(v) if t == "double" else v for t, v in zip(inputs, integers, strict=True)]
    assert getattr(op, name)(*integers) == getattr(op, name)(*floats)
    numpy = pytest.importorskip("numpy")
    singles = [numpy.float32(v) if t == "double" else v for t, v in zip(inputs, args, strict=True)]
    assert getattr(op, name)(*singles) == getattr(op, name + "_f32")(*args)
    assert getattr(op, name + "_f32")(*args) == pytest.approx(plain, rel=2e-5, abs=2e-6)
    for index, kind in enumerate(inputs):
        if kind == "double":
            bad = ratios.copy()
            bad[index] = 2**53 + 1
            with pytest.raises((ValueError, op.InvalidInputError)):
                getattr(op, name)(*bad)
            bad[index] = True
            with pytest.raises(TypeError):
                getattr(op, name)(*bad)


def test_catalog_coverage() -> None:
    """Given all catalog forms, when inventoried, then each exists or has a page reason."""
    page = (ROOT / "python/README.md").read_text()
    aliases = {
        "osa_to_nm": "zernike_osa_to_nm",
        "nm_to_osa": "zernike_nm_to_osa",
        "noll_to_nm": "zernike_noll_to_nm",
        "nm_to_noll": "zernike_nm_to_noll",
    }
    for row in ROWS:
        name = aliases.get(row["function"], row["function"])
        assert name in CATALOG
        entry = CATALOG[name]
        for form in ("f32", "ratio", "integer"):
            exists = entry["ratio" if form == "integer" else form]
            if exists:
                assert callable(getattr(op, name))
                if form == "f32":
                    assert callable(getattr(op, name + "_f32"))
            else:
                assert f"| `{name}` | {form} |" in page
            if row[form] == "-":
                assert not exists


def test_mixed_inputs_and_bounds() -> None:
    """Given mixed types or invalid bounds, when dispatched, then checks precede rounding."""
    assert op.jacobi_p(1, Fraction(1, 2), 0.0, 0) == op.jacobi_p(1, 0.5, 0.0, 0.0)
    with pytest.raises(ValueError, match="representable"):
        op.jacobi_p(1, 2**53 + 1, 0.0, 0.5)
    with pytest.raises(ZeroDivisionError):
        op.legendre_p(1, Fraction(1, 0))
    with pytest.raises(ValueError, match="f32"):
        op.legendre_p_f32(1, 1e100)
    with pytest.raises(ValueError, match="64-bit"):
        op.legendre_p(1, Fraction(1, 2**70))
    assert list(inspect.signature(op.legendre_p).parameters) == ["n", "x"]
    assert op.legendre_p(n=2, x=Fraction(1, 2)) == -0.125


def test_no_numpy_import() -> None:
    """Given a clean interpreter, when the package loads, then numpy stays unloaded."""
    output = subprocess.check_output(
        [
            sys.executable,
            "-c",
            "import sys; import pyrmathorthopoly; print('numpy' in sys.modules)",
        ],
        env=os.environ | {"PYTHONPATH": str(ROOT / "python")},
        text=True,
        timeout=10,
    )
    assert output.strip() == "False"


def test_plain_route_preserves_backend() -> None:
    """Given float inputs, when dispatched, then the original backend runs unchanged."""
    seen = []

    def original(n: int, x: float) -> object:
        seen.append((n, x))
        return seen

    wrapped = _wrap("legendre_p", original, {}, CATALOG["legendre_p"])
    assert wrapped(2, 0.5) is seen
    assert seen == [(2, 0.5)]


def _tokens(text: str) -> list[str]:
    """Split the Rust example at top-level commas only."""
    parts, depth = [""], 0
    for char in text:
        depth += (char in "[({") - (char in "])}")
        if char == "," and depth == 0:
            parts.append("")
        else:
            parts[-1] += char
    return [part.strip() for part in parts if part.strip()]


def _value(text: str) -> float | list[float]:
    """Translate a catalog input or output buffer into a Python input."""
    text = text.replace("_f64", "")
    if text.startswith("&"):
        inner = text[text.index("[") + 1 : text.rindex("]")]
        if ";" in inner:
            item, count = inner.split(";")
            return [float(item)] * int(count)
        return [float(item) for item in inner.split(",")]
    if "::" in text:
        return {
            "Phase::Omitted": 1,
            "Phase::CondonShortley": 0,
            "IndexOrder::Osa": 0,
            "IndexOrder::Noll": 1,
            "Normalisation::Unit": 0,
            "Normalisation::Orthonormal": 1,
        }[text]
    return float(text) if "." in text else int(text)


def _list_example(row: dict[str, str]) -> list:
    """Adapt the shared caller-output example to the existing Python signature."""
    name = row["function"]
    tokens = _tokens(row["example"])
    args = [_value(token) for token in tokens]
    if name.startswith("recurrence_"):
        return [op.Family.LEGENDRE, 2, 0.0, 0.0]
    if name in {"gauss_from_recurrence", "stieltjes", "lanczos"}:
        return args[:2] + (
            [len(cast("list[float]", args[2]))] if name != "gauss_from_recurrence" else []
        )
    if name == "zernike_fit":
        return [*args[:5], len(cast("list[float]", args[5]))]
    inputs = [a for t, a in zip(tokens, args, strict=True) if not t.startswith("&mut")]
    outputs = [a for t, a in zip(tokens, args, strict=True) if t.startswith("&mut")]
    if name.startswith("gauss_"):
        return [*inputs, len(cast("list[float]", outputs[0])) if outputs else 2]
    if name.endswith("_all") and not name.startswith("assoc_"):
        return [*inputs, len(cast("list[float]", outputs[0]))]
    return inputs


def _flatten(value: object) -> list[float]:
    """Flatten a binding's tuple of arrays for numeric comparisons."""
    if isinstance(value, list | tuple):
        return [v for item in value for v in _flatten(item)]
    return [float(cast("SupportsFloat", value))]


@pytest.mark.parametrize(
    "row",
    [
        row
        for row in ROWS
        if CATALOG.get(row["function"], {}).get("f32") and not CATALOG[row["function"]]["ratio"]
    ],
    ids=itemgetter("function"),
)
def test_each_list_and_rule_form(row: dict[str, str]) -> None:
    """Given each list or rule example, when f32 runs, then it agrees with plain."""
    name, args = row["function"], _list_example(row)
    plain = getattr(op, name)(*args)
    single = getattr(op, name + "_f32")(*args)
    assert _flatten(single) == pytest.approx(_flatten(plain), rel=2e-5, abs=2e-6)
    numpy = pytest.importorskip("numpy")
    sig = inspect.signature(getattr(op, name))
    reals = {"lam" if n == "lambda" else n for n in CATALOG[name]["reals"]}
    lists = set(CATALOG[name]["lists"])
    singles = [
        numpy.float32(a) if n in reals else [numpy.float32(v) for v in a] if n in lists else a
        for n, a in zip(sig.parameters, args, strict=True)
    ]
    if reals or lists:
        assert getattr(op, name)(*singles) == single
