#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Package surface, metadata, and loader contract."""

import ast
import inspect
import os
import subprocess
import sys
from pathlib import Path
from unittest import TestCase

import pytest
import ricemath_orthopoly as op

equal = TestCase().assertEqual


def test_surface() -> None:
    """Given exports, when parsed, then stubs and metadata agree."""
    stub = ast.parse(Path(op.__file__).with_suffix(".pyi").read_text())
    names = {
        node.name: node for node in stub.body if isinstance(node, ast.FunctionDef | ast.ClassDef)
    }
    for name in op.__all__:
        equal(name in names or name == "__version__", second=True)
        if isinstance(names.get(name), ast.FunctionDef):
            equal(
                list(inspect.signature(getattr(op, name)).parameters),
                [arg.arg for arg in names[name].args.args],
            )
    manifest = Path(__file__).resolve().parents[2] / "Cargo.toml"
    equal(f'version = "{op.__version__}"' in manifest.read_text(), second=True)


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing override, when imported, then both locations are named."""
    missing = str(tmp_path / "absent.so")
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_orthopoly"],
        env={**os.environ, "RICEMATH_ORTHOPOLY_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    equal(result.returncode != 0, second=True)
    equal("LibraryNotFoundError" in result.stderr, second=True)
    equal(missing in result.stderr, second=True)
    equal("target/release" in result.stderr, second=True)


if __name__ == "__main__":
    raise SystemExit(pytest.main([__file__]))
