#!/usr/bin/env python3
"""Fail when a tracked file is scratch or build output (standard library only).

Run from the repository root: python3 -I tools/check_tracked_scratch.py
With --self-test, the rules are checked on fixed paths and nothing is read from disk.
In a copy without git, the file list is the copy's own files, leaving out target/ and .git/.
The patterns mirror the scratch and build block of .gitignore.
"""

import fnmatch
import os
import subprocess
import sys

# Matched against the base name of a file.
NAME_GLOBS = ["*.orig", "*.tmp", ".grok-write-*"]
# Matched against every directory name on the path.
DIR_NAME_GLOBS = [".scratch*", "obj"]
# Matched against the directory path from the root, as a prefix.
DIR_PREFIXES = ["perl/blib", "python/build"]
# Matched against the whole path.
PATH_GLOBS = ["perl/pm_to_blib", "perl/MYMETA.*"]
# Compiled or binary output that must never be tracked.
SUFFIXES = (".o", ".so", ".a", ".dll", ".exe", ".class", ".pyc")


def offending(path):
    """Return the rule that path breaks, or None."""
    parts = path.split("/")
    base = parts[-1]
    dirs = parts[:-1]
    for glob in NAME_GLOBS:
        if fnmatch.fnmatchcase(base, glob):
            return glob
    if base.endswith(SUFFIXES):
        return "suffix " + base[base.rindex(".") :]
    for name in dirs:
        for glob in DIR_NAME_GLOBS:
            if fnmatch.fnmatchcase(name, glob):
                return glob + "/"
    for prefix in DIR_PREFIXES:
        if path.startswith(prefix + "/"):
            return prefix + "/"
    for glob in PATH_GLOBS:
        if fnmatch.fnmatchcase(path, glob):
            return glob
    return None


def tracked_files(root):
    """Files that git tracks; without git, every file of the copy except target/ and .git/."""
    try:
        out = subprocess.run(
            ["git", "-C", root, "ls-files", "-z"],
            check=True, capture_output=True,
        ).stdout
        return [p for p in out.decode("utf-8", "surrogateescape").split("\0") if p]
    except (OSError, subprocess.CalledProcessError):
        files = []
        for dirpath, dirnames, filenames in os.walk(root):
            dirnames[:] = [d for d in dirnames if d not in (".git", "target")]
            rel = os.path.relpath(dirpath, root)
            for name in filenames:
                files.append(name if rel == "." else rel.replace(os.sep, "/") + "/" + name)
        return files


def self_test():
    bad = ["cobol/tests/.grok-write-06fce.tmp", "a/b.orig", "x/.scratch-1/y.txt",
           "perl/blib/lib/M.pm", "perl/pm_to_blib", "perl/MYMETA.json",
           "python/build/lib.so", "src/obj/a.txt", "lib/foo.o", "bin/tool.exe", "pkg/x.pyc"]
    good = ["src/lib.rs", "tools/gate.sh", "perl/lib/Math.pm", "python/pyproject.toml",
            "docs/obj-notes.md", "tests/fixtures/MANIFEST"]
    for path in bad:
        if offending(path) is None:
            raise SystemExit("self-test: %s should be refused" % path)
    for path in good:
        if offending(path) is not None:
            raise SystemExit("self-test: %s should be allowed" % path)
    print("check_tracked_scratch.py: self-test passed")


def main():
    if "--self-test" in sys.argv[1:]:
        self_test()
        return
    root = os.getcwd()
    found = []
    for path in tracked_files(root):
        rule = offending(path)
        if rule is not None:
            found.append((path, rule))
    for path, rule in found:
        print("tracked scratch or build file: %s (rule %s)" % (path, rule), file=sys.stderr)
    if found:
        raise SystemExit("check_tracked_scratch.py: %d tracked file(s) must not be in git" % len(found))
    print("check_tracked_scratch.py: no tracked scratch or build file")


if __name__ == "__main__":
    main()
