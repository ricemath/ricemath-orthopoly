#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Rule and error parity with the ctypes package."""

import runpy
import struct
from pathlib import Path
from unittest import TestCase

import pytest
import ricemath_orthopoly as reference
import ricemath_orthopoly_pyo3 as op

SOURCE = runpy.run_path(str(Path(__file__).resolve().parents[2] / "tests/test_rules.py"))
equal = TestCase().assertEqual


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_rules(suffix: str) -> None:
    """Given the ctypes calls, when bound, then all 42 functions preserve bits."""
    for name, args in SOURCE["CALLS"].items():
        actual, expected = (
            getattr(op, name + suffix)(*args),
            getattr(reference, name + suffix)(*args),
        )
        if actual is None:
            equal(actual, expected)
        else:
            equal(
                [struct.pack("d", v) for v in SOURCE["flat"](actual)],
                [struct.pack("d", v) for v in SOURCE["flat"](expected)],
            )
    for code, name in enumerate(reference.Family.__members__):
        family = getattr(op.Family, name)
        equal(family == code, second=True)
        equal(op.family_support(family), reference.family_support(code))


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors(suffix: str) -> None:
    """Given invalid inputs, when bound, then error classes and fields match."""
    cases = [(f.__name__, args) for f, args, *_ in SOURCE["ERRORS"]]
    cases += [
        ("family_support", (99,)),
        ("family_check", (-1,)),
        ("family_check", (6, 0.0)),
        ("recurrence_coefficients", (7, 2, -1.0)),
        ("family_is_symmetric", (99,)),
        ("gauss_from_recurrence", ([1.0], [1.0, 2.0])),
        ("stieltjes", ([1.0], [1.0], 2)),
        ("stieltjes", ([1.0], [], 1)),
    ]
    cases += [("gauss_hermite", (n,)) for n in (-1, 1.5, 2**100, op.max_order() + 2)]
    for name, args in cases:
        with pytest.raises(Exception, match=r".*") as expected:
            getattr(reference, name + suffix)(*args)
        with pytest.raises(Exception, match=r".*") as actual:
            getattr(op, name + suffix)(*args)
        equal(type(actual.value).__name__, type(expected.value).__name__)
        equal(vars(actual.value), vars(expected.value))
