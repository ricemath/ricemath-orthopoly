#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
# pyright: reportMissingModuleSource=false
"""The pyo3 module and the ctypes layer expose the same public names, signatures and errors."""

import inspect
import struct
from collections.abc import Callable
from unittest import TestCase

import pyrmathorthopoly
from pyrmathorthopoly import _ctypes_api, _native_pyo3, _special

equal = TestCase().assertEqual
# The Legendre and Zernike functions are in the ctypes layer only.
# The pyo3 module has no binding for them yet.
# The measured recurrence forms take measured objects and are in the ctypes layer only.
_CTYPES_ONLY = {
    *_special.FUNCTIONS,
    "Phase",
    "Norm",
    "Order",
    "RecurrencePropagated",
    "recurrence_coefficients_u",
    "recurrence_coefficients_u_f32",
    "recurrence_coefficients_propagate",
    "recurrence_coefficients_propagate_f32",
}
_SHARED = [name for name in _ctypes_api.__all__ if name not in _CTYPES_ONLY]


def _shape(function: Callable[..., object]) -> list[tuple[str, object, object]]:
    """Return name, kind and default of each parameter."""
    return [(p.name, p.kind, p.default) for p in inspect.signature(function).parameters.values()]


def _lineage(cls: type) -> list[str]:
    """Return the class names of the error lineage up to the first builtin class."""
    return [base.__name__ for base in cls.__mro__ if base.__module__ != "builtins"] + [
        next(base.__name__ for base in cls.__mro__ if base.__module__ == "builtins")
    ]


def test_every_ctypes_name_exists_in_pyo3() -> None:
    """Given the ctypes layer, when its public names are listed, then pyo3 has each one."""
    missing = [name for name in _SHARED if not hasattr(_native_pyo3, name)]
    equal(missing, [])


def test_signatures_are_equal() -> None:
    """Given a public function of both, when inspected, then the parameters are equal."""
    checked = 0
    for name in _SHARED:
        ctypes_value = getattr(_ctypes_api, name)
        if isinstance(ctypes_value, type) or not callable(ctypes_value):
            continue
        equal(_shape(getattr(_native_pyo3, name)), _shape(ctypes_value), name)
        checked += 1
    equal(checked > 0, second=True)


def test_error_classes_are_equal() -> None:
    """Given a public error class of both, when its lineage is read, then the names agree."""
    errors = [
        name
        for name in _SHARED
        if isinstance(getattr(_ctypes_api, name), type)
        and issubclass(getattr(_ctypes_api, name), BaseException)
    ]
    equal("OrthopolyError" in errors and "LibraryNotFoundError" in errors, second=True)
    for name in errors:
        equal(_lineage(getattr(_native_pyo3, name)), _lineage(getattr(_ctypes_api, name)), name)


def test_family_members_are_equal() -> None:
    """Given Family in both, when its members are read, then names and values agree."""
    members = {member.name: int(member) for member in _ctypes_api.Family}
    equal({name: int(getattr(_native_pyo3.Family, name)) for name in members}, members)


def test_package_uses_the_compiled_module() -> None:
    """Given the compiled module is importable, when the package is imported, then it is used."""
    equal(pyrmathorthopoly.BACKEND, "pyo3")
    # Number dispatch wraps the compiled function while retaining it as the plain target.
    equal(inspect.unwrap(pyrmathorthopoly.legendre_p) is _native_pyo3.legendre_p, second=True)
    for x in (-1.0, -0.3, 0.0, 0.5, 1.0, 3.0):
        equal(
            struct.pack("d", pyrmathorthopoly.legendre_p(7, x)),
            struct.pack("d", _native_pyo3.legendre_p(7, x)),
        )
    equal(pyrmathorthopoly.OrthopolyError is _native_pyo3.OrthopolyError, second=True)
