#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Public signatures, version, and isolated dependency contract."""

import ast
import inspect
import tomllib
import types
from pathlib import Path
from unittest import TestCase

import ricemath_orthopoly_pyo3 as op

equal = TestCase().assertEqual
contains = TestCase().assertIn
subset = TestCase().assertLessEqual
PACKAGE = Path(__file__).resolve().parents[1]


def test_public_stubs() -> None:
    """Given the stub, when inspected, then every public callable has matching names."""
    tree = ast.parse((PACKAGE / "ricemath_orthopoly_pyo3.pyi").read_text())
    declarations = {node.name: node for node in tree.body if hasattr(node, "name")}
    for name in (
        name
        for name in dir(op)
        if not name.startswith("_") and not isinstance(getattr(op, name), types.ModuleType)
    ):
        contains(name, declarations)
        if callable(value := getattr(op, name)) and not isinstance(value, type):
            equal(
                list(inspect.signature(value).parameters),
                [arg.arg for arg in declarations[name].args.args],
            )
    equal(op.__version__, tomllib.loads((PACKAGE / "Cargo.toml").read_text())["package"]["version"])
