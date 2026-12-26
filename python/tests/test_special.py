# Copyright 2026 Kevin J. Rice
# pyright: reportAttributeAccessIssue=false
"""Associated Legendre and Zernike functions against the reference files of tests/fixtures."""

import math
from pathlib import Path

import pyrmathorthopoly as op
import pytest

FIXTURES = Path(__file__).resolve().parents[2] / "tests" / "fixtures"


def rows(name: str) -> list[list[str]]:
    """Read the data rows of a reference file."""
    lines = (FIXTURES / name).read_text().splitlines()
    return [line.split("\t") for line in lines if line and line[0] != "#"][1:]


def near(got: float, want: str, rel: float, absolute: float) -> bool:
    """Compare with the tolerance of the Rust test; NA means beyond the range."""
    return want == "NA" or abs(got - float(want)) <= rel * abs(float(want)) + absolute


def test_assoc_legendre_matches_reference() -> None:
    """Given the reference file, each normalisation matches within 2e-11 relative."""
    funcs = (op.assoc_legendre_p, op.assoc_legendre_p_orthonormal, op.assoc_legendre_p_schmidt)
    derivs = (
        op.assoc_legendre_p_with_dtheta,
        op.assoc_legendre_p_orthonormal_with_dtheta,
        op.assoc_legendre_p_schmidt_with_dtheta,
    )
    for kind, ell, m, arg, *want in rows("assoc_legendre.tsv"):
        a = math.pi if arg == "pi" else float(arg)
        slack = 50 if int(ell) >= 200 and (kind == "dth" or abs(a) > 0.99) else 1
        for i, w in enumerate(want):
            if kind == "dth":
                got = derivs[i](int(ell), int(m), a, op.Phase.CONDON_SHORTLEY)[1]
            else:
                got = funcs[i](int(ell), int(m), a, op.Phase.CONDON_SHORTLEY)
            assert near(got, w, 2e-11 * slack, 1e-14 * slack), (kind, ell, m, arg, i)


def test_zernike_matches_reference() -> None:
    """Given the reference file, radial, value and gradient match within 1e-10 relative."""
    for kind, n, m, x, y, *v in rows("zernike.tsv"):
        if kind == "rad":
            value, slope = op.zernike_radial_with_derivative(int(n), int(m), float(x))
            assert near(value, y, 1e-10, 1e-12)
            assert near(slope, v[0], 1e-10, 1e-12)
        elif kind == "xy":
            for norm in (op.Norm.UNIT, op.Norm.ORTHONORMAL):
                got = op.zernike_with_gradient(int(n), int(m), float(x), float(y), norm)
                for g, w in zip(got, v[3 * norm : 3 * norm + 3], strict=True):
                    assert near(g, w, 1e-10, 1e-12)


def test_index_round_trip_and_fit() -> None:
    """Given an index, the pair and the index map back; a fit recovers coefficients."""
    for j in range(15):
        n, m = op.zernike_osa_to_nm(j)
        assert op.zernike_nm_to_osa(n, m) == j
    xs = [i / 10 - 0.45 for i in range(10)]
    ys = [0.3 * math.sin(2.3 * i) for i in range(10)]
    coeffs = [0.1, 0.2, -0.3, 0.05]
    values = [
        sum(
            c * op.zernike(*op.zernike_osa_to_nm(j), math.hypot(x, y), math.atan2(y, x), 0)
            for j, c in enumerate(coeffs)
        )
        for x, y in zip(xs, ys, strict=True)
    ]
    got = op.zernike_fit(op.Order.OSA, op.Norm.UNIT, xs, ys, values, 4)
    assert got == pytest.approx(coeffs, abs=1e-9)


def test_invalid_input_raises() -> None:
    """Given m above l, or n - |m| odd, the call raises InvalidInputError."""
    with pytest.raises(op.InvalidInputError):
        op.assoc_legendre_p(2, 3, 0.5, op.Phase.OMITTED)
    with pytest.raises(op.InvalidInputError):
        op.zernike_radial(3, 0, 0.5)


def test_order_values() -> None:
    """Given the Order enum, OSA is 0 and NOLL is 1 as in the C header."""
    assert (op.Order.OSA, op.Order.NOLL) == (0, 1)
