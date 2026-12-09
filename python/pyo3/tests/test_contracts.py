# Copyright 2026 Kevin J. Rice
# pyright: reportMissingModuleSource=false
"""SVERIF D5: the shared Python contracts against the compiled PyO3 module."""

import importlib.util
from pathlib import Path
from unittest import TestCase

import pyrmathorthopoly as package

equal = TestCase().assertEqual

HELPER = Path(__file__).resolve().parents[2] / "tests" / "test_contracts.py"
SPEC = importlib.util.spec_from_file_location("_pyo3_contracts", HELPER)
if SPEC is None or SPEC.loader is None:
    message = "could not load the shared contract checks"
    raise ImportError(message)
SHARED = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(SHARED)


def test_pyo3_utility_shapes() -> None:
    """Prove D5 utility shapes on the compiled module."""
    equal(package.BACKEND, "pyo3")
    SHARED.check_utility_shapes(package)


def test_pyo3_error_payloads() -> None:
    """Prove D5 error payloads on the compiled module."""
    SHARED.check_error_payloads(package)
