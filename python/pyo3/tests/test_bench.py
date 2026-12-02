#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check the quick benchmark's runtime and public output."""

import math
import subprocess
import sys
from pathlib import Path
from unittest import TestCase

equal = TestCase().assertEqual


def test_bench() -> None:
    """Given --quick, when run within ten seconds, then four positive rows print."""
    output = subprocess.check_output(
        [sys.executable, "python/pyo3/bench/overhead.py", "--quick"],
        cwd=Path(__file__).resolve().parents[3],
        stderr=subprocess.STDOUT,
        text=True,
        timeout=10,
    )
    lines = output.splitlines()
    equal(lines[0], "| function | ctypes ns/call | pyo3 ns/call | ratio |")
    rows = [line for line in lines[2:] if line.startswith("|")]
    equal(len(rows), 4)
    for row in rows:
        fields = [part.strip() for part in row.strip("|").split("|")]
        equal(len(fields), 4)
        equal(
            all(math.isfinite(float(value)) and float(value) > 0 for value in fields[1:]),
            second=True,
        )
    equal(any(line.startswith("Machine: ") for line in lines), second=True)
