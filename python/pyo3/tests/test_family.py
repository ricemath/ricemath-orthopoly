# Copyright 2026 Kevin J. Rice
"""Family of the package is one true IntEnum in the compiled form and in the ctypes form."""

import ast
import enum
import pathlib
from types import SimpleNamespace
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
    for function in (op.family_check,):
        try:
            function(99)
        except op.UnknownFamilyError as error:
            equal(error.family, 99)
        else:
            message = "unknown family code was accepted"
            raise AssertionError(message)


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
    """List public stub names absent from package, including class attributes."""
    return _missing_nodes(ast.parse(stub).body, package)


def _is_exception(obj: object) -> bool:
    return isinstance(obj, type) and issubclass(obj, BaseException)


def _missing_nodes(nodes: list[ast.stmt], package: object, prefix: str = "") -> list[str]:
    missing: list[str] = []
    for node in nodes:
        name = _node_name(node)
        if not name or name.startswith("_"):
            continue
        path = f"{prefix}{name}"
        # A bare annotation on an exception class is an instance field that Rust sets at raise time
        # (checked by test_contracts.py), so the class itself does not hold it.
        if isinstance(node, ast.AnnAssign) and node.value is None and _is_exception(package):
            continue
        actual = getattr(package, name, None)
        if actual is None:
            missing.append(path)
        elif isinstance(node, ast.ClassDef) and isinstance(actual, type):
            if _int_enum_node(node):
                missing.extend(_bad_enum_members(node, actual, path))
            missing.extend(_missing_nodes(node.body, actual, path + "."))
        elif prefix and not hasattr(package, name):
            missing.append(path)
    return missing


def _node_name(node: ast.stmt) -> str:
    if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
        return node.name
    if isinstance(node, (ast.AnnAssign, ast.Assign)):
        target = node.target if isinstance(node, ast.AnnAssign) else node.targets[0]
        return target.id if isinstance(target, ast.Name) else ""
    return ""


def _int_enum_node(node: ast.ClassDef) -> bool:
    return any(isinstance(base, ast.Attribute) and base.attr == "IntEnum" for base in node.bases)


def _bad_enum_members(node: ast.ClassDef, actual: type, path: str) -> list[str]:
    bad: list[str] = []
    for item in node.body:
        if isinstance(item, ast.Assign) and isinstance(item.targets[0], ast.Name):
            name = item.targets[0].id
            if not isinstance(getattr(actual, name, None), int):
                bad.append(f"{path}.{name}:not-int")
    return bad


def test_built_package_matches_stub_and_detects_mutations() -> None:
    """Given built package and stub, when declarations drift, then checker finds each drift."""
    stub_path = pathlib.Path(__file__).parents[2] / "pyrmathorthopoly" / "_native_pyo3.pyi"
    stub = stub_path.read_text(encoding="utf-8")
    native = SimpleNamespace(**vars(__import__("pyrmathorthopoly._native_pyo3", fromlist=["*"])))
    equal(_stub_missing(stub, native), [])
    missing_name = stub + "\ndef added_public_name() -> None: ...\n"
    missing_member = stub.replace("    LEGENDRE: Family\n", "    ADDED_MEMBER: Family\n")
    non_int_member = stub.replace(
        "    LEGENDRE: Family\n", "    LEGENDRE: Family\n    ADDED_MEMBER = 99\n"
    )
    truth(any("added_public_name" in item for item in _stub_missing(missing_name, native)))
    truth(any("Family.ADDED_MEMBER" in item for item in _stub_missing(missing_member, native)))
    truth(any("not-int" in item for item in _stub_missing(non_int_member, native)))
