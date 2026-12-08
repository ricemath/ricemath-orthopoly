# Copyright 2026 Kevin J. Rice
"""Check the PyPI readme: its example, its links and its words."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path
from unittest import TestCase

equal = TestCase().assertEqual
truth = TestCase().assertTrue
PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")


def test_example_output() -> None:
    """Given the first Python block, when run, then it prints the block that follows."""
    match = re.search(r"```python\n(.+?)```\s*Output:\s*```text\n(.*?)```", README, re.DOTALL)
    if match is None:
        message = "Expected a Python block and then its output block"
        raise AssertionError(message)
    equal(match.start(), README.index("```python\n"))
    output = subprocess.check_output(
        [sys.executable, "-"],
        input=match[1],
        stderr=subprocess.STDOUT,
        text=True,
        timeout=30,
    )
    truth(output.strip())
    equal(output, match[2])


def test_metadata() -> None:
    """Given the project table, when read, then it names the readme file and the URLs."""
    text = (PACKAGE / "pyproject.toml").read_text(encoding="utf-8")
    truth('\nreadme = "README.md"\n' in text)
    project = tomllib.loads(text)["project"]
    equal(project["readme"], "README.md")
    truth(len(project["description"]) <= 120)
    keys = {"Homepage", "Documentation", "Repository", "Issues"}
    keys |= {"Install", "Wheels", "Python notes", "Changelog"}
    equal(set(project["urls"]), keys)


def test_links_and_words() -> None:
    """Given the readme, when scanned, then links are absolute and no work text occurs."""
    pattern = r"\]\(\s*([^)]*)\)|^\[[^\]]+\]:\s*(\S+)|<([^<>\s]*[/.][^<>\s]*)>"
    links = re.findall(pattern, README, re.MULTILINE)
    targets = [next((part for part in link if part), "") for link in links]
    truth(targets)
    for target in targets:
        truth(target.startswith("https://"))
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        truth(word not in README.lower())
