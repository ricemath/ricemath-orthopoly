#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Public signatures, version, and isolated dependency contract."""

import ast
import inspect
import tomllib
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
    for name in (name for name in dir(op) if not name.startswith("_")):
        contains(name, declarations)
        if callable(value := getattr(op, name)) and not isinstance(value, type):
            equal(
                list(inspect.signature(value).parameters),
                [arg.arg for arg in declarations[name].args.args],
            )
    equal(op.__version__, tomllib.loads((PACKAGE / "Cargo.toml").read_text())["package"]["version"])


def test_lock_packages() -> None:
    """Given the isolated lock, when listed, then registry packages stay in the allowed set."""
    root = tomllib.loads((PACKAGE.parents[1] / "Cargo.lock").read_text())
    lock = tomllib.loads((PACKAGE / "Cargo.lock").read_text())
    extra = {
        "heck",
        "libc",
        "once_cell",
        "portable-atomic",
        "proc-macro2",
        "pyo3",
        "pyo3-build-config",
        "pyo3-ffi",
        "pyo3-macros",
        "pyo3-macros-backend",
        "quote",
        "syn",
        "target-lexicon",
        "unicode-ident",
    }
    allowed = {p["name"] for p in root["package"]} | set(extra)
    subset({p["name"] for p in lock["package"] if "source" in p}, allowed)
