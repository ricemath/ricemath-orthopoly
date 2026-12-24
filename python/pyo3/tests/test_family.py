# Copyright 2026 Kevin J. Rice
"""Family of the package is one true IntEnum in the compiled form and in the ctypes form."""

import enum
import pickle
from unittest import TestCase

import pyrmathorthopoly as op
from pyrmathorthopoly import _ctypes_api, _native_pyo3

equal = TestCase().assertEqual
truth = TestCase().assertTrue


def test_compiled_family_has_name_and_value() -> None:
    """Given the compiled module, when Python reads Family.JACOBI.name, then it gets the name."""
    equal(op.BACKEND, "pyo3")
    equal((op.Family.JACOBI.name, op.Family.JACOBI.value), ("JACOBI", 7))
    truth(issubclass(op.Family, enum.IntEnum))


def test_both_forms_agree() -> None:
    """Given both forms, when members, Family(1), ints and pickle are compared, then equal."""
    other = _ctypes_api.Family
    equal([(m.name, m.value) for m in op.Family], [(m.name, m.value) for m in other])
    equal(op.Family(1).name, other(1).name)
    for member in op.Family:
        truth(isinstance(member, int))
        equal(member, member.value)
        equal(hash(member), hash(member.value))
        copy = pickle.loads(pickle.dumps(member))  # noqa: S301
        equal(copy, member)
        truth(copy is member)
    equal(_native_pyo3.Family.JACOBI, 7)


def test_functions_take_member_or_int() -> None:
    """Given a member and its int, when a function runs, then the results are equal."""
    equal(
        op.recurrence_coefficients(op.Family.LAGUERRE, 2, 0.5),
        op.recurrence_coefficients(5, 2, 0.5),
    )
