#!/usr/bin/env python3
"""Check the vendored copy of the shared number crate against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]     (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test  (works on copies below target/)

Each `file <sha256> <path>` line of SNAPSHOT names one file. The check fails on a missing, extra,
changed or linked file (a symbolic link, or a file that is not a plain file). Standard library only.
"""
import hashlib
import os
import shutil
import sys

DEFAULT = "vendor/generated/num-core"


def read_snapshot(folder):
    entries = {}
    with open(os.path.join(folder, "SNAPSHOT"), encoding="utf-8") as fh:
        for line in fh:
            parts = line.rstrip("\n").split(" ", 2)
            if parts[0] == "file" and len(parts) == 3:
                entries[parts[2]] = parts[1]
    return entries


def check(folder):
    """Return a list of problems; an empty list means the folder matches."""
    problems = []
    if os.path.islink(folder) or not os.path.isdir(folder):
        return [f"{folder}: not a plain folder"]
    try:
        entries = read_snapshot(folder)
    except OSError as err:
        return [f"{folder}/SNAPSHOT: {err}"]
    found = set()
    for root, dirs, files in os.walk(folder):
        for name in dirs + files:
            full = os.path.join(root, name)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if os.path.islink(full):
                problems.append(f"{rel}: linked file")
            elif os.path.isfile(full) and rel != "SNAPSHOT":
                found.add(rel)
    for rel, digest in sorted(entries.items()):
        full = os.path.join(folder, rel)
        if rel not in found:
            if not os.path.islink(full):
                problems.append(f"{rel}: missing")
            continue
        with open(full, "rb") as fh:
            if hashlib.sha256(fh.read()).hexdigest() != digest:
                problems.append(f"{rel}: changed")
    for rel in sorted(found - set(entries)):
        problems.append(f"{rel}: extra")
    return problems


def self_test():
    base = os.path.join("target", "core-snapshot-selftest")
    shutil.rmtree(base, ignore_errors=True)

    def fresh(tag):
        dest = os.path.join(base, tag)
        shutil.copytree(DEFAULT, dest, symlinks=True)
        return dest

    def expect(tag, text, mutate):
        dest = fresh(tag)
        mutate(dest)
        problems = check(dest)
        if not any(text in p for p in problems):
            raise SystemExit(f"self-test {tag}: expected a problem with {text!r}, got {problems}")

    def change(dest):
        with open(os.path.join(dest, "src/measured.rs"), "ab") as fh:
            fh.write(b" ")

    def extra(dest):
        with open(os.path.join(dest, "src/extra.rs"), "wb") as fh:
            fh.write(b"")

    def link(dest):
        os.remove(os.path.join(dest, "NOTICE"))
        os.symlink("README.md", os.path.join(dest, "NOTICE"))

    problems = check(fresh("clean"))
    if problems:
        raise SystemExit(f"self-test clean: {problems}")
    expect("changed", "src/measured.rs", change)
    expect("missing", "src/rules.rs: missing", lambda d: os.remove(os.path.join(d, "src/rules.rs")))
    expect("extra", "src/extra.rs: extra", extra)
    expect("linked", "NOTICE: linked", link)
    shutil.rmtree(base, ignore_errors=True)
    print("check_core_snapshot: self-test ok")


def main(argv):
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    folder = argv[1] if len(argv) > 1 else DEFAULT
    problems = check(folder)
    for p in problems:
        print(f"check_core_snapshot: {p}", file=sys.stderr)
    if problems:
        return 1
    print(f"check_core_snapshot: {folder} matches SNAPSHOT")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
