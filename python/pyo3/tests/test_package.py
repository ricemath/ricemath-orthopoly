#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
# pyright: reportMissingModuleSource=false
"""Public signatures and version of the compiled package."""

import ast
import inspect
import tomllib
from pathlib import Path
from unittest import TestCase

from pyrmathorthopoly import _native_pyo3 as op

PACKAGE = Path(__file__).resolve().parents[1]
equal = TestCase().assertEqual


def test_public_stubs() -> None:
    """Given the stub, when inspected, then public callables have matching names."""
    tree = ast.parse((PACKAGE.parent / "pyrmathorthopoly" / "_native_pyo3.pyi").read_text())
    stubs = {node.name: node for node in tree.body if hasattr(node, "name")}
    for name, value in vars(op).items():
        if name.startswith("_") or inspect.ismodule(value):
            continue
        node = stubs[name]
        if callable(value) and not isinstance(value, type):
            equal(list(inspect.signature(value).parameters), [arg.arg for arg in node.args.args])
    equal(op.__version__, tomllib.loads((PACKAGE / "Cargo.toml").read_text())["package"]["version"])
