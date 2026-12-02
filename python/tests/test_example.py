#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check the runnable example and the documented public API."""

import re
import subprocess
import sys
from pathlib import Path
from unittest import TestCase

import ricemath_orthopoly as op

check = TestCase()
ROOT = Path(__file__).resolve().parents[2]


def expected_output(path: Path, example: str) -> str:
    """Read a nonempty text block after the example's marker."""
    tail = path.read_text().split(f"<!-- expected output of {example} -->", 1)[1]
    match = re.match(r"\s*```text\n(.+?)```", tail, re.DOTALL)
    check.assertIsNotNone(match)
    output = match[1]
    check.assertTrue(output.strip())
    return output


def test_example() -> None:
    """Given the example, when run, then its output equals both language documents."""
    output = subprocess.check_output(
        [sys.executable, str(ROOT / "python/examples/example.py")],
        stderr=subprocess.STDOUT,
        text=True,
        timeout=30,
    )
    expected = expected_output(ROOT / "docs/python.md", "python/examples/example.py")
    check.assertEqual(output, expected)
    check.assertEqual(expected, expected_output(ROOT / "docs/c-api.md", "capi/examples/example.c"))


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
        check.assertIn(f"## {section}\n", document)
    api = document.split("## API\n", 1)[1].split("## Arrays\n", 1)[0]
    for name in op.__all__:
        check.assertIn(f"`{name}`", api)
