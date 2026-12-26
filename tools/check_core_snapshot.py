#!/usr/bin/env python3
"""Check the vendored copy of the shared number crate against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]     (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test  (works on copies below target/)

Each `file <sha256> <path>` line of SNAPSHOT names one file. The check fails on a missing, extra,
changed or linked file (a symbolic link, or a file that is not a plain file). Standard library only.
"""

import hashlib
import shutil
import sys
from collections.abc import Callable
from pathlib import Path

DEFAULT = "vendor/generated/num-core"


def read_snapshot(folder: Path) -> dict[str, str]:
    """Return the path-to-digest map of the `file` lines of SNAPSHOT."""
    entries = {}
    with (folder / "SNAPSHOT").open(encoding="utf-8") as fh:
        for line in fh:
            parts = line.rstrip("\n").split(" ", 2)
            if parts[0] == "file" and len(parts) == 3:
                entries[parts[2]] = parts[1]
    return entries


def scan(folder: Path) -> tuple[set[str], list[str]]:
    """Return (found plain files, linked-file problems)."""
    found: set[str] = set()
    problems: list[str] = []
    for full in folder.rglob("*"):
        rel = full.relative_to(folder).as_posix()
        if full.is_symlink():
            problems.append(f"{rel}: linked file")
        elif full.is_file() and rel != "SNAPSHOT":
            found.add(rel)
    return found, problems


def compare(folder: Path, entries: dict[str, str], found: set[str]) -> list[str]:
    """Return missing and changed problems for each listed file."""
    problems = []
    for rel, digest in sorted(entries.items()):
        full = folder / rel
        if rel in found:
            if hashlib.sha256(full.read_bytes()).hexdigest() != digest:
                problems.append(f"{rel}: changed")
        elif not full.is_symlink():
            problems.append(f"{rel}: missing")
    return problems


def check(folder: Path) -> list[str]:
    """Return a list of problems; an empty list means the folder matches."""
    if folder.is_symlink() or not folder.is_dir():
        return [f"{folder}: not a plain folder"]
    try:
        entries = read_snapshot(folder)
    except OSError as err:
        return [f"{folder}/SNAPSHOT: {err}"]
    found, problems = scan(folder)
    problems += compare(folder, entries, found)
    problems += [f"{rel}: extra" for rel in sorted(found - set(entries))]
    return problems


def self_test() -> None:
    """Check that each kind of change is found, on copies below target/."""
    base = Path("target") / "core-snapshot-selftest"
    shutil.rmtree(base, ignore_errors=True)

    def fresh(tag: str) -> Path:
        dest = base / tag
        shutil.copytree(DEFAULT, dest, symlinks=True)
        return dest

    def expect(tag: str, text: str, mutate: Callable[[Path], None]) -> None:
        dest = fresh(tag)
        mutate(dest)
        problems = check(dest)
        if not any(text in p for p in problems):
            message = f"self-test {tag}: expected a problem with {text!r}, got {problems}"
            raise SystemExit(message)

    def change(dest: Path) -> None:
        target = dest / "src/measured.rs"
        target.write_bytes(target.read_bytes() + b" ")

    def extra(dest: Path) -> None:
        (dest / "src/extra.rs").write_bytes(b"")

    def link(dest: Path) -> None:
        (dest / "NOTICE").unlink()
        (dest / "NOTICE").symlink_to("README.md")

    problems = check(fresh("clean"))
    if problems:
        message = f"self-test clean: {problems}"
        raise SystemExit(message)
    expect("changed", "src/measured.rs", change)
    expect("missing", "src/rules.rs: missing", lambda d: (d / "src/rules.rs").unlink())
    expect("extra", "src/extra.rs: extra", extra)
    expect("linked", "NOTICE: linked", link)
    shutil.rmtree(base, ignore_errors=True)
    print("check_core_snapshot: self-test ok")


def main(argv: list[str]) -> int:
    """Run the check or the self-test; return the exit code."""
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    folder = Path(argv[1] if len(argv) > 1 else DEFAULT)
    problems = check(folder)
    for p in problems:
        print(f"check_core_snapshot: {p}", file=sys.stderr)
    if problems:
        return 1
    print(f"check_core_snapshot: {folder} matches SNAPSHOT")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
