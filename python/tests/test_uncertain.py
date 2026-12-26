# Copyright 2026 Kevin J. Rice
"""Measured scalar inputs in the Python binding (offline, no third-party uncertainty package)."""

import ast
import ctypes as ct
import inspect
import math
import sys
import warnings
from pathlib import Path
from types import SimpleNamespace
from typing import Any, cast

import pyrmathorthopoly as op
import pytest
from pyrmathorthopoly import _uncertain

ROOT = Path(__file__).resolve().parents[2]
REFERENCE = ROOT / "tests" / "data" / "uncertain_reference.tsv"
PACKAGE = Path(op.__file__).parent
if op.BACKEND != "ctypes":
    pytest.skip("measured inputs are in the ctypes layer only", allow_module_level=True)
STD = 1e-4


class Lin:
    """Linear measured number: terms maps a noise key to its coefficient (an offline stand-in)."""

    def __init__(self, nominal: float, std_dev: float, terms: dict | None = None) -> None:
        """Store the nominal, std_dev and noise terms."""
        self.nominal, self.std_dev = nominal, std_dev
        self.terms = {id(self): std_dev} if terms is None else terms

    def __sub__(self, other: float) -> "Lin":
        """Subtract an exact number."""
        return Lin(self.nominal - other, self.std_dev, dict(self.terms))

    def __rmul__(self, gain: float) -> "Lin":
        """Scale by an exact gain."""
        return Lin(
            gain * self.nominal,
            abs(gain) * self.std_dev,
            {k: gain * v for k, v in self.terms.items()},
        )

    def _add(self, other: object, sign: float) -> "Lin":
        terms = dict(self.terms)
        nominal = self.nominal
        if isinstance(other, Lin):
            nominal += sign * other.nominal
            for key, coeff in other.terms.items():
                terms[key] = terms.get(key, 0.0) + sign * coeff
        else:
            nominal += sign * other  # type: ignore[operator]
        return Lin(nominal, math.sqrt(sum(c * c for c in terms.values())), terms)

    __add__ = __radd__ = lambda self, other: self._add(other, 1.0)

    def sub_result(self, other: "Lin") -> "Lin":
        """Subtract another measured number, keeping correlations."""
        return self._add(other, -1.0)

    def covariance(self, other: "Lin") -> float:
        """Return the covariance with another measured number."""
        return sum(v * other.terms.get(k, 0.0) for k, v in self.terms.items())


def reference_rows() -> list[tuple[str, str, int, list[float], list[float]]]:
    """Read the reference rows."""
    rows = []
    for line in REFERENCE.read_text().splitlines():
        if line.startswith("#") or not line:
            continue
        if line.startswith("recurrence_"):
            continue
        name, output, n, inputs, grad = line.split("\t")
        rows.append(
            (
                name,
                output,
                int(n),
                [float(v) for v in inputs.split(",")],
                [float(v) for v in grad.split(",")],
            )
        )
    return rows


def test_plain_calls_unchanged() -> None:
    """Given plain numbers, when called, then types, bits and signatures are as before."""
    assert op.legendre_p(2, 0.3) == -0.365
    assert type(op.legendre_p(2, 0.3)) is float
    assert type(op.legendre_p_with_derivative(2, 0.3)) is tuple
    signature = inspect.signature(op.jacobi_p)
    assert list(signature.parameters) == ["n", "alpha", "beta", "x"]
    assert signature.return_annotation is float
    with pytest.raises(op.InvalidInputError):
        op.gen_laguerre_l(2, -1.0, 0.3)
    with pytest.raises(TypeError):
        op.legendre_p(2, "x")  # type: ignore[arg-type]
    sources = "".join(p.read_text() for p in PACKAGE.glob("*.py"))
    assert "import pyrmathuncertain" not in sources
    assert "pyrmathuncertain" not in sys.modules


def test_reference_gradients_and_bits() -> None:
    """Given the mpmath reference, when each input is measured, then bits and slopes agree."""
    checked = 0
    for name, output, n, inputs, grad in reference_rows():
        measured = [Lin(v, STD) for v in inputs]
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            try:
                if output == "value":
                    result = getattr(op, name)(n, *measured)
                    plain = getattr(op, name)(n, *inputs)
                else:
                    result = getattr(op, name + "_with_derivative")(n, *measured).derivative
                    plain = getattr(op, name + "_with_derivative")(n, *inputs)[1]
            except op.OrthopolyError:
                continue
        if result is None:
            continue
        assert result.nominal == plain
        for m, g in zip(measured, grad, strict=True):
            got = result.terms[id(m)] / STD
            assert got == pytest.approx(g, rel=1e-9, abs=1e-9), (name, output, n, inputs)
        checked += 1
    assert checked > 400


def test_mixed_plain_and_exact_inputs() -> None:
    """Given a plain parameter and a zero-uncertainty x, when called, then the std_dev is zero."""
    result = op.jacobi_p(3, 0.5, 1.0, Lin(0.2, 0.0))
    assert result.nominal == op.jacobi_p(3, 0.5, 1.0, 0.2)
    assert result.std_dev == 0.0
    f32 = op.legendre_p_f32(2, Lin(0.25, 0.01))
    assert f32.nominal == op.legendre_p_f32(2, 0.25)


def test_correlations_across_calls() -> None:
    """Given a shared input in two calls, when subtracted, then the std_dev follows the slopes."""
    x = Lin(0.3, 0.01)
    a, b = cast("Any", op.legendre_p(3, x)), cast("Any", op.chebyshev_t(3, x))
    assert a.sub_result(a).std_dev == 0.0
    slope = (7.5 * 0.09 - 1.5) - (12 * 0.09 - 3)
    assert a.sub_result(b).std_dev == pytest.approx(abs(slope) * 0.01, rel=1e-9)
    y = Lin(0.5, 0.02, dict(x.terms))
    linked = op.gen_laguerre_l(2, y, x)
    assert linked.nominal == op.gen_laguerre_l(2, 0.5, 0.3)


def test_bad_correlation_is_named() -> None:
    """Given an impossible covariance, when called, then BadCorrelationError is raised."""

    class Wild(Lin):
        def covariance(self, other: Lin) -> float:
            return 5.0 * self.std_dev * other.std_dev

    with pytest.raises(op.BadCorrelationError):
        op.gen_laguerre_l(2, Wild(0.5, 0.1), Wild(0.3, 0.1))


@pytest.mark.parametrize("bad", [-1.0, math.inf, math.nan])
def test_bad_std_dev(bad: float) -> None:
    """Given a bad std_dev, when called, then BadStdDevError names std_dev."""
    with pytest.raises(op.BadStdDevError) as caught:
        op.legendre_p(2, Lin(0.3, bad))
    assert caught.value.name == "std_dev"
    assert caught.value.status_name == "bad_std_dev"


def test_invalid_inputs_and_batch() -> None:
    """Given invalid nominals, objects or batch use, then the errors are clear."""
    with pytest.raises(op.InvalidInputError) as caught:
        op.gen_laguerre_l(2, Lin(-2.0, 0.1), 0.3)
    assert caught.value.name == "alpha"
    with pytest.raises(TypeError, match="batch"):
        op.legendre_p_all(cast("Any", Lin(0.3, 0.1)), 3)
    with pytest.raises(TypeError, match="nominal"):
        op.legendre_p(2, cast("Any", SimpleNamespace(nominal="a", std_dev=1.0)))
    with pytest.raises(ValueError, match="nonnegative integers"):
        op.legendre_p(Lin(2.0, 0.1), 0.3)  # type: ignore[arg-type]


def test_near_limit_warning_names_input() -> None:
    """Given an interval that reaches a limit, when called, then a UserWarning names the input."""
    with pytest.warns(op.NearLimitWarning, match="alpha") as record:
        result = op.gen_laguerre_l(2, Lin(-0.95, 0.1), 0.3)
    assert issubclass(op.NearLimitWarning, UserWarning)
    assert len(record) == 1
    assert result.nominal == op.gen_laguerre_l(2, -0.95, 0.3)
    with pytest.warns(op.NearLimitWarning, match="lam"):
        op.gegenbauer_c_with_derivative(2, Lin(0.01, 0.02), 0.3)


def test_unavailable_outputs() -> None:
    """Given overflow, when called, then a sole or last unavailable output raises its name."""
    with pytest.raises(op.UnavailableError) as caught:
        op.legendre_p(2000, Lin(1e300, 1.0))
    assert caught.value.name == "value"
    with pytest.raises(op.UnavailableError) as caught:
        op.legendre_p_with_derivative(2000, Lin(1e300, 1.0))
    assert caught.value.name == "derivative"


def test_partial_unavailable_result_prints() -> None:
    """Given one unavailable field from C, when built, then it is None with a printable reason."""

    def fake(*args: list[float]) -> int:
        out_v, out_note, out_g = args[4], args[6], args[7]
        out_v[0], out_v[1] = 2.0, 3.0
        out_note[0], out_note[1] = 0, 2 | (1 << 8)
        out_g[0] = 1.0
        return 0

    stub = SimpleNamespace(
        rm_orthopoly_legendre_p_with_derivative_propagate=fake,
        rm_orthopoly_note_text=lambda _note: b"unavailable: no valid std_dev",
    )
    original = _uncertain.LIB
    _uncertain.LIB = stub  # type: ignore[assignment]
    try:
        result: Any = _uncertain.propagate(
            "legendre_p_with_derivative",
            "_with_derivative",
            ct.c_double,
            (1, ("x",)),
            [Lin(0.5, 0.1)],
        )
    finally:
        _uncertain.LIB = original
    assert result.derivative is None
    assert result.value.nominal == pytest.approx(2.0)
    assert result.unavailable == {"derivative": "unavailable: no valid std_dev"}
    assert "unavailable" in repr(result)


def test_stub_lists_plain_overload_first() -> None:
    """Given the stub, when overloads are read, then the plain one comes first."""
    tree = ast.parse((PACKAGE / "__init__.pyi").read_text())
    seen: dict[str, list[str]] = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef) and any(
            getattr(d, "id", "") == "overload" for d in node.decorator_list
        ):
            seen.setdefault(node.name, []).append(ast.unparse(node.args))
    assert "legendre_p" in seen
    for name, signatures in seen.items():
        assert len(signatures) == 2, name
        assert "_M" not in signatures[0], name
        assert "_M" in signatures[1], name
    assert "pyrmathuncertain" not in (PACKAGE / "__init__.pyi").read_text()


def test_recurrence_rows_replay() -> None:
    """Given each recurrence row of the reference, when propagated, then value and slopes agree."""
    rows = 0
    families = {"laguerre": op.Family.LAGUERRE, "gegenbauer": op.Family.GEGENBAUER}
    families["jacobi"] = op.Family.JACOBI
    for line in REFERENCE.read_text().splitlines():
        if not line.startswith("recurrence_"):
            continue
        name, output, k, params, want = line.split("\t")
        p = [float(v) for v in params.split(",")] + [0.0, 0.0]
        w = [float(v) for v in want.split(",")]
        _, family, which = name.split("_")
        alpha, beta = op.recurrence_coefficients_propagate(families[family], int(k), p[0], p[1])
        got = alpha if which == "alpha" else beta
        assert got is not None
        if output == "value":
            assert got.value == pytest.approx(w[0], rel=1e-9, abs=1e-9), line
        else:
            for i, expected in enumerate(w):
                assert got.gradient[i] == pytest.approx(expected, rel=1e-9, abs=1e-9), line
        rows += 1
    assert rows == 198


def test_recurrence_u_measured_and_plain_bits() -> None:
    """Given measured parameters, when called, then nominals have the plain bits and std_dev follows."""
    x = Lin(0.5, 0.01)
    alpha, beta = cast("Any", op.recurrence_coefficients_u(op.Family.LAGUERRE, 3, x))
    plain = op.recurrence_coefficients(op.Family.LAGUERRE, 3, 0.5)
    assert (alpha.nominal, beta.nominal) == plain
    assert alpha.std_dev == pytest.approx(0.01)
    exact = op.recurrence_coefficients_u(op.Family.LAGUERRE, 3, 0.5)
    assert tuple(exact) == plain


def test_recurrence_invalid_input_is_named() -> None:
    """Given an invalid parameter or family, when called, then the usual error is raised."""
    with pytest.raises(op.InvalidInputError):
        op.recurrence_coefficients_u(op.Family.JACOBI, 2, Lin(-2.0, 0.1), 0.5)
    with pytest.raises(op.InvalidInputError):
        op.recurrence_coefficients_propagate(op.Family.GEGENBAUER, 2, 0.0)
    with pytest.raises(op.OrthopolyError):
        op.recurrence_coefficients_propagate(99, 2)
