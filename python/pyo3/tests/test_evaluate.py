#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
# pyright: reportMissingModuleSource=false
"""Bit parity and error contracts for the compiled evaluation API."""

import struct
from unittest import TestCase

import pyrmathorthopoly as reference
import pytest
from pyrmathorthopoly import _ctypes_api
from pyrmathorthopoly import _native_pyo3 as op
from pyrmathorthopoly._evaluate import FUNCTIONS

equal = TestCase().assertEqual


@pytest.mark.parametrize("name", FUNCTIONS)
def test_evaluation_bits(name: str) -> None:
    """Given each evaluation, when called on the grid, then ctypes bits agree."""
    params = (
        (0.5, -0.25)
        if name.startswith("jacobi")
        else ((0.5,) if name.startswith(("gen_laguerre", "gegenbauer")) else ())
    )
    for n in (0, 1, 2, 7, 60):
        # Float real inputs select the plain form; list calls have no ratio form.
        for x in (-1.0, -0.3, 0.0, 0.5, 1.0, 3.0):
            args = (*params, x, n + 1) if "_all" in name else (n, *params, x)
            actual, expected = getattr(op, name)(*args), getattr(reference, name)(*args)
            equal(expected, getattr(_ctypes_api, name)(*args))
            if not isinstance(actual, list | tuple):
                actual, expected = [actual], [expected]
            equal([struct.pack("d", v) for v in actual], [struct.pack("d", v) for v in expected])


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors(suffix: str) -> None:
    """Given invalid arguments, when evaluated, then exception fields match ctypes."""
    cases = [
        ("legendre_p", (n, x))
        for n, x in (
            (2, float("nan")),
            (2, float("inf")),
            (op.max_order() + 1, 0.5),
            (-1, 0.5),
            (1.5, 0.5),
            ("2", 0.5),
            (2**100, 0.5),
        )
    ]
    cases += [("legendre_p_all", (0.5, n)) for n in (0, -1, 1.5, "2", op.max_order() + 2)]
    cases += [("gen_laguerre_l", (2, -1.0, 0.5))]
    for name, args in cases:
        with pytest.raises(Exception, match=r".*") as expected:
            getattr(reference, name + suffix)(*args)
        with pytest.raises(Exception, match=r".*") as actual:
            getattr(op, name + suffix)(*args)
        equal(type(actual.value).__name__, type(expected.value).__name__)
        equal(vars(actual.value), vars(expected.value))
    equal(getattr(op, "chebyshev_t" + suffix)(2000, 3.0), float("inf"))
