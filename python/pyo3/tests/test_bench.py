#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check the quick benchmark's runtime and public output."""

import math
import subprocess
import sys
from pathlib import Path


def test_bench() -> None:
    """Given --quick, when run within ten seconds, then four positive rows print."""
    script = Path(__file__).resolve().parents[1] / "bench" / "overhead.py"
    result = subprocess.run(
        [sys.executable, str(script), "--quick"],
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    lines = result.stdout.splitlines()
    assert lines[0] == "| function | ctypes ns/call | pyo3 ns/call | ratio |"
    rows = [line for line in lines[2:] if line.startswith("|")]
    assert len(rows) == 4
    for row in rows:
        fields = [part.strip() for part in row.strip("|").split("|")]
        assert len(fields) == 4
        assert all(math.isfinite(float(value)) and float(value) > 0 for value in fields[1:])
    assert any(line.startswith("Machine: ") for line in lines)
