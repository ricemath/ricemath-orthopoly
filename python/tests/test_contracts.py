# Copyright 2026 Kevin J. Rice
"""SVERIF D5: error payloads, utility result shapes and independent calls."""

import math
from types import ModuleType
from unittest import TestCase

import pytest

import pyrmathorthopoly as op

equal = TestCase().assertEqual


def check_utility_shapes(module: ModuleType) -> None:
    """Given the utility calls, when both types run, then result types are exact."""
    equal((type(module.max_order()), module.max_order()), (int, 1048576))
    equal(type(module.__version__), str)
    for suffix in ("", "_f32"):
        support = getattr(module, "family_support" + suffix)(0)
        equal((type(support), support), (tuple, (-1.0, 1.0)))
        equal(getattr(module, "family_is_symmetric" + suffix)(0), second=True)
        equal(getattr(module, "family_check" + suffix)(0), None)


def check_error_payloads(module: ModuleType) -> None:
    """Given each reachable status, when raised, then payload fields and later calls hold."""
    over = module.max_order() + 1
    for suffix in ("", "_f32"):
        scalar = getattr(module, "legendre_p" + suffix)
        series = getattr(module, "legendre_p_all" + suffix)
        discrete = getattr(module, "stieltjes" + suffix)
        family = getattr(module, "family_check" + suffix)
        cases = (
            (scalar, (2, math.nan), "InvalidInput", 1, "invalid_input", "x"),
            (scalar, (over, 0.5), "OrderTooLarge", 2, "order_too_large", "n"),
            (discrete, ([1.0], [1.0], 0), "LengthMismatch", 3, "length_mismatch", "alpha"),
            (series, (0.5, 0), "EmptySlice", 4, "empty_slice", "out"),
            (family, (99,), "UnknownFamily", 9, "unknown_family", "family"),
        )
        before = scalar(2, 0.5)
        for function, args, kind, status, status_name, name in cases:
            with pytest.raises(getattr(module, kind + "Error")) as caught:
                function(*args)
            error = caught.value
            equal(isinstance(error, module.OrthopolyError), second=True)
            equal((error.status, error.status_name, error.name), (status, status_name, name))
            equal(bool(error.reason), status == 1)
            equal((error.found, error.expected), (error.value, error.limit))
            if status == 2:
                equal((error.value, error.limit), (over, over - 1))
            if status in (1, 4):
                equal((error.value, error.limit), (0, 0))
            if status == 3:
                equal(error.value == error.limit, second=False)
            if status == 9:
                equal(error.value, 99)
            equal(scalar(2, 0.5), before)
        with pytest.raises(module.NoConvergenceError) as stalled:
            discrete([0.0, 0.0], [1.0, 1.0], 2)
        error = stalled.value
        equal((error.status, error.status_name), (5, "no_convergence"))
        equal(bool(error.reason), second=True)
        equal(scalar(2, 0.5), before)


def test_utility_shapes() -> None:
    """Prove D5 utility shapes on the selected backend."""
    check_utility_shapes(op)


def test_error_payloads() -> None:
    """Prove D5 error payloads on the selected backend."""
    check_error_payloads(op)
