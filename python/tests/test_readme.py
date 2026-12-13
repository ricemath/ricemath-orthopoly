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
SECTIONS = [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
]
BLOCKS = re.compile(
    r"^( *)```python\n(.*?)^\1```\n\s*Output:\s*\n\s*```text\n(.*?)^\1```",
    re.DOTALL | re.MULTILINE,
)


def dedent(text: str, indent: str) -> str:
    """Remove the list indent from each line of a block."""
    lines = text.split("\n")
    return "\n".join(line.removeprefix(indent) for line in lines)


def test_section_order() -> None:
    """Given the readme, when its level 2 headings are read, then they are in the planned order."""
    headings = re.findall(r"^## (.+)$", README, re.MULTILINE)
    equal(headings, SECTIONS)
    truth(README.startswith("# pyrmathorthopoly\n"))
    truth(README.rstrip().endswith("<!-- user-page -->"))


def test_examples_output() -> None:
    """Given each example block, when run, then it prints the block that follows."""
    found = BLOCKS.findall(README)
    truth(len(found) > 90)
    for indent, code, expected in found:
        source = dedent(code, indent)
        output = subprocess.check_output(
            [sys.executable, "-"],
            input=source,
            stderr=subprocess.STDOUT,
            text=True,
            timeout=30,
        )
        truth(output.strip())
        equal(output, dedent(expected, indent))


def test_every_python_block_has_output() -> None:
    """Given the readme, when its Python blocks are counted, then each has an output block."""
    equal(len(re.findall(r"```python\n", README)), len(BLOCKS.findall(README)) + 1)


def test_each_function_has_a_section() -> None:
    """Given the public functions, when searched in the readme, then each has a section."""
    skip = ("batch", "eval_")
    names = [
        name
        for name in op.__all__
        if callable(getattr(op, name))
        and not isinstance(getattr(op, name), type)
        and not name.endswith("_f32")
        and not any(word in name for word in skip)
    ]
    truth(len(names) >= 45)
    for name in names:
        section = re.search(rf"^### `{name}`\n(.*?)(?=^#{{1,3}} )", README, re.DOTALL | re.MULTILINE)
        truth(section is not None, name)
        body = section[1]
        for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            truth(f"**{label}:**" in body, f"{name}: {label}")
        if name != "max_order":
            truth(f"{name}_f32" in body, name)


def test_metadata() -> None:
    """Given the project table, when read, then it names the readme file and the URLs."""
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
    """Given the readme, when scanned, then links are absolute and no work text occurs."""
    pattern = r"\]\(\s*([^)]*)\)|^\[[^\]]+\]:\s*(\S+)|<([^<>\s]*[/.][^<>\s]*)>"
    links = re.findall(pattern, README, re.MULTILINE)
    targets = [next((part for part in link if part), "") for link in links]
    truth(targets)
    anchors = set(re.findall(r"^#{1,3} `?([^`\n]+)`?$", README, re.MULTILINE))
    for target in targets:
        if target.startswith("#"):
            truth(target[1:] in anchors or target[1:].replace("-", " ") in {a.lower() for a in anchors}, target)
        else:
            truth(target.startswith("https://"), target)
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        truth(word not in README.lower())
