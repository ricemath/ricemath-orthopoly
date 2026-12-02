#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check the runnable example and the documented public API."""

import re
import subprocess
import sys
from pathlib import Path
from unittest import TestCase

import ricemath_orthopoly as op

equal = TestCase().assertEqual
contains = TestCase().assertIn
truth = TestCase().assertTrue
ROOT = Path(__file__).resolve().parents[2]


def expected_output(path: Path, example: str) -> str:
    """Read a nonempty text block after the example's marker."""
    tail = path.read_text().split(f"<!-- expected output of {example} -->", 1)[1]
    match = re.match(r"\s*```text\n(.+?)```", tail, re.DOTALL)
    if match is None:
        message = "Expected a nonempty text block after the example marker"
        raise AssertionError(message)
    output = match[1]
    truth(output.strip())
    return output


def test_example() -> None:
    """Given the example, when run, then its output equals both language documents."""
    output = subprocess.check_output(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        stderr=subprocess.STDOUT,
        text=True,
        timeout=30,
    )
    expected = expected_output(ROOT / "docs/python.md", "python/examples/example.py")
    equal(output, expected)
    equal(expected, expected_output(ROOT / "docs/c-api.md", "capi/examples/example.c"))


def test_documented_api() -> None:
    """Given the Python document, when inspected, then sections and all exports appear."""
    document = (ROOT / "docs/python.md").read_text()
    for section in (
        "Status",
        "Why ctypes",
        "Setup",
        "API",
        "Arrays",
        "Threads",
        "Equal bits",
        "Example",
    ):
        contains(f"## {section}\n", document)
    api = document.split("## API\n", 1)[1].split("## Arrays\n", 1)[0]
    for name in vars(op)["__all__"]:
        contains(f"`{name}`", api)
