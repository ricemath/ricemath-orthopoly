# Copyright 2026 Kevin J. Rice
"""Family of the package is one true IntEnum in the compiled form and in the ctypes form."""

import ast
import enum
import pathlib
import pickle
from unittest import TestCase

import pyrmathorthopoly as op
from pyrmathorthopoly import _ctypes_api

equal = TestCase().assertEqual
truth = TestCase().assertTrue


def test_compiled_family_has_name_and_value() -> None:
    """Given the compiled module, when Python reads Family.JACOBI.name, then it gets the name."""
    equal(op.BACKEND, "pyo3")
    equal((op.Family.JACOBI.name, op.Family.JACOBI.value), ("JACOBI", 7))
    truth(issubclass(op.Family, enum.IntEnum))
    truth(op.Family is _ctypes_api.Family)


def test_both_forms_agree() -> None:
    """Given both forms, when members, Family(1), ints and pickle are compared, then equal."""
    other = _ctypes_api.Family
    equal([(m.name, m.value) for m in op.Family], [(m.name, m.value) for m in other])
    equal(op.Family(1).name, other(1).name)
    for member in op.Family:
        truth(isinstance(member, int))
        equal(member, member.value)
        equal(hash(member), hash(member.value))
        equal(pickle.loads(pickle.dumps(member)), member)
        rebuild, args = member.__reduce_ex__(2)[:2]
        copy = rebuild(*args)
        equal(copy, member)
        truth(copy is member)
    equal(op.Family.JACOBI, 7)


def test_functions_take_member_or_int() -> None:
    """Given a member and its int, when a function runs, then the results are equal."""
    member = op.recurrence_coefficients(op.Family.LAGUERRE, 2, 0.5)
    integer = op.recurrence_coefficients(5, 2, 0.5)
    equal(member, integer)
    equal(tuple(value.hex() for value in member), tuple(value.hex() for value in integer))
    for function in (op.family_check, _ctypes_api.family_check):
        try:
            function(99)
        except op.UnknownFamilyError as error:
            equal(error.family, 99)
            equal(str(error), "unknown_family: family ")
        else:
            raise AssertionError("unknown family code was accepted")


def test_member_names_and_codes() -> None:
    """Given every named member, when the codes are read, then they are 0 to 7 in order."""
    members = [
        op.Family.LEGENDRE,
        op.Family.CHEBYSHEV_T,
        op.Family.CHEBYSHEV_U,
        op.Family.HERMITE_H,
        op.Family.HERMITE_HE,
        op.Family.LAGUERRE,
        op.Family.GEGENBAUER,
        op.Family.JACOBI,
    ]
    equal(members, list(op.Family))
    equal([int(m) for m in members], list(range(8)))


def _stub_missing(stub: str, package: object) -> list[str]:
    """List public stub names absent from package or missing class attributes."""
    tree = ast.parse(stub)
    missing: list[str] = []
    for node in tree.body:
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef, ast.AnnAssign)):
            name = node.name if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)) else (node.target.id if isinstance(node.target, ast.Name) else "")
            if name and not name.startswith("_"):
                actual = getattr(package, name, None)
                if actual is None:
                    missing.append(name)
                if isinstance(node, ast.ClassDef) and isinstance(actual, type):
                    for item in node.body:
                        attr = item.name if isinstance(item, (ast.FunctionDef, ast.AsyncFunctionDef)) else (item.target.id if isinstance(item, ast.AnnAssign) and isinstance(item.target, ast.Name) else "")
                        if attr and not attr.startswith("_") and not hasattr(actual, attr):
                            missing.append(f"{name}.{attr}")
                    if any(isinstance(base, ast.Attribute) and base.attr == "IntEnum" for base in node.bases):
                        for item in node.body:
                            if isinstance(item, ast.Assign) and isinstance(item.targets[0], ast.Name):
                                value = getattr(actual, item.targets[0].id, None)
                                if not isinstance(value, int):
                                    missing.append(f"{name}.{item.targets[0].id}:not-int")
    return missing


def test_built_package_matches_stub_and_detects_mutations() -> None:
    """Given the built package and stub, when stub declarations drift, then each drift is found."""
    stub_path = pathlib.Path(__file__).parents[2] / "pyrmathorthopoly" / "_native_pyo3.pyi"
    stub = stub_path.read_text(encoding="utf-8")
    equal(_stub_missing(stub, op._native_pyo3), [])
    missing_name = stub + "\ndef added_public_name() -> None: ...\n"
    missing_field = stub.replace("    LEGENDRE: Family\n", "    ADDED_MEMBER: Family\n")
    non_int_member = stub.replace("    LEGENDRE: Family\n", "    LEGENDRE: Family\n    ADDED_MEMBER = 99\n")
    truth(any("added_public_name" in item for item in _stub_missing(missing_name, op._native_pyo3)))
    truth(any("ADDED_MEMBER" in item for item in _stub_missing(missing_field, op._native_pyo3)))
    truth(any("not-int" in item for item in _stub_missing(non_int_member, op._native_pyo3)))
