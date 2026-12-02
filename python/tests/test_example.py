# Copyright 2026 Kevin J. Rice
"""Check the runnable example and the documented public API."""

import re
import subprocess
import sys
from pathlib import Path

import ricemath_orthopoly as op

ROOT = Path(__file__).resolve().parents[2]


def expected_output(path: Path, example: str) -> str:
    """Read a nonempty text block after the example's marker."""
    tail = path.read_text().split(f"<!-- expected output of {example} -->", 1)[1]
    match = re.match(r"\s*```text\n(.+?)```", tail, re.DOTALL)
    assert match is not None
    output = match[1]
    assert output.strip()
    return output


def test_example() -> None:
    """Given the example, when run, then its output equals both language documents."""
    result = subprocess.run(
        [sys.executable, str(ROOT / "python/examples/example.py")],
        capture_output=True,
        text=True,
        check=True,
        timeout=30,
    )
    expected = expected_output(ROOT / "docs/python.md", "python/examples/example.py")
    assert result.stdout == expected
    assert not result.stderr
    assert expected == expected_output(ROOT / "docs/c-api.md", "capi/examples/example.c")


def test_documented_api() -> None:
    """Given the Python document, when inspected, then sections and all exports appear."""
    document = (ROOT / "docs/python.md").read_text()
    for section in ("Status", "Why ctypes", "Setup", "API", "Arrays", "Threads", "Equal bits", "Example"):
        assert f"## {section}\n" in document
    api = document.split("## API\n", 1)[1].split("## Arrays\n", 1)[0]
    for name in op.__all__:
        assert f"`{name}`" in api
