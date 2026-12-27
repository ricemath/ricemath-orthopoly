"""Refuse a version number on a pip or npm install line of the public pages.

The registry already holds the newest release, so an install line names none.
Standard library only. Run: python3 -I tools/check_install_versions.py
"""

import re
import sys
from collections.abc import Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGES = [
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "perl/README.md",
]
INSTALL = re.compile(r"\b(pip|npm)\s+install\b")
VERSION = re.compile(r"\b\d+\.\d+\.\d+\b")


def bad_lines(text: str, name: str) -> list[str]:
    """Return the install lines of text that name a version number."""
    return [
        f"{name}:{number}: {line.strip()}"
        for number, line in enumerate(text.splitlines(), 1)
        if INSTALL.search(line) and VERSION.search(line)
    ]


def pages() -> Iterator[tuple[str, str]]:
    """Yield (name, text) for each public page to check."""
    for name in PAGES:
        path = ROOT / name
        if path.is_file():
            yield name, path.read_text(encoding="utf-8")
    for path in sorted((ROOT / "docs").rglob("*.md")):
        if "worker-notes" not in path.parts:
            yield str(path.relative_to(ROOT)), path.read_text(encoding="utf-8")


def self_test() -> None:
    """Check the matcher on known good and bad lines."""
    assert bad_lines("pip install pkg==0.1.1\n", "x")
    assert bad_lines("npm install @a/b@0.0.0\n", "x")
    assert not bad_lines("pip install pyrmathorthopoly\n", "x")
    assert not bad_lines("go get ricemath.com/orthopoly@v0.1.2\n", "x")


def main() -> int:
    """Run the check; return 0 when no install line names a version."""
    self_test()
    problems = []
    for name, text in pages():
        problems.extend(bad_lines(text, name))
    if problems:
        print("install lines name a version (remove it):", file=sys.stderr)
        for line in problems:
            print("  " + line, file=sys.stderr)
        return 1
    print("install lines name no version")
    return 0


if __name__ == "__main__":
    sys.exit(main())
