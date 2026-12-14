# Copyright 2026 Kevin J. Rice
"""Check the PyPI readme: its sections, its examples, its links and its words."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path
from unittest import TestCase

import pyrmathorthopoly as op

equal = TestCase().assertEqual
truth = TestCase().assertTrue
PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")
EXAMPLES = re.findall(
    r"```python\n((?:(?!```).)+?)```\s*Output:\s*```text\n(.*?)```", README, re.DOTALL
)
BATCH_WORDS = ("_batch", "batch_kernel")
HEADINGS = [
    "# pyrmathorthopoly",
    "## Install",
    "## Quick start",
    "## Functions",
    "## Errors",
    "## Number types",
    "## Accuracy",
    "## Release notes",
    "## Help",
]
FIELDS = ["In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"]


def test_section_order() -> None:
    """Given the readme, when its headings are read, then they are in the order of the page."""
    found = re.findall(r"^(#{1,2} .+)$", README, re.MULTILINE)
    positions = [found.index(heading) for heading in HEADINGS]
    equal(positions, sorted(positions))
    truth(README.index("**Languages:**") < README.index("## Install"))
    truth(README.rstrip().endswith("<!-- user-page -->"))


def test_example_outputs() -> None:
    """Given each Python block with an output block, when run, then it prints that output."""
    truth(len(EXAMPLES) >= 50)
    for code, expected in EXAMPLES:
        if op.BACKEND != "pyo3" and any(word in code for word in BATCH_WORDS):
            continue
        output = subprocess.check_output(
            [sys.executable, "-"],
            input=code,
            stderr=subprocess.STDOUT,
            text=True,
            timeout=30,
        )
        truth(output.strip())
        equal(output, expected, code)


def test_each_function_has_a_section() -> None:
    """Given the public names, when compared with the page, then each has a full section."""
    names = [n for n in op.__all__ if callable(n and getattr(op, n)) and n[0].islower()]
    for name in (n for n in names if not n.endswith("_f32")):
        match = re.search(
            rf"^### `{name}`\n(.*?)(?=^#{{1,3}} |\Z)", README, re.MULTILINE | re.DOTALL
        )
        if match is None:
            raise AssertionError(name)
        for field in FIELDS:
            truth(f"**{field}:**" in match[1], f"{name}: {field}")
        if f"{name}_f32" in op.__all__:
            truth(f"`{name}_f32`" in match[1], name)


def test_metadata() -> None:
    """Given the project table, when read, then it names the readme file, URLs and search terms."""
    text = (PACKAGE / "pyproject.toml").read_text(encoding="utf-8")
    truth('\nreadme = "README.md"\n' in text)
    project = tomllib.loads(text)["project"]
    equal(project["readme"], "README.md")
    truth(len(project["description"]) <= 120)
    truth(project["keywords"])
    truth(not any(c.startswith("License ::") for c in project["classifiers"]))
    keys = {"Homepage", "Documentation", "Repository", "Issues"}
    keys |= {"Install", "Wheels", "Python notes", "Changelog"}
    equal(set(project["urls"]), keys)


def test_links_and_words() -> None:
    """Given the readme, when scanned, then links are absolute or in the page, with no work text."""
    pattern = r"\]\(\s*([^)]*)\)|^\[[^\]]+\]:\s*(\S+)|<([^<>\s]*[/.][^<>\s]*)>"
    links = re.findall(pattern, README, re.MULTILINE)
    targets = [next((part for part in link if part), "") for link in links]
    truth(targets)
    anchors = set(re.findall(r"^#{1,3} `?([^`\n]+)`?$", README, re.MULTILINE))
    for target in targets:
        if target.startswith("#"):
            truth(target[1:] in {a.lower() for a in anchors}, target)
        else:
            truth(target.startswith("https://"), target)
    for word in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3"):
        truth(word not in README.lower(), word)
