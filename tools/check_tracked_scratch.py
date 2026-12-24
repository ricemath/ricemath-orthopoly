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
from pathlib import Path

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


def _dir_rule(path: str) -> str | None:
    """Return the directory rule that path breaks, or None."""
    parts = path.split("/")
    for name in parts[:-1]:
        for glob in DIR_NAME_GLOBS:
            if fnmatch.fnmatchcase(name, glob):
                return glob + "/"
    for prefix in DIR_PREFIXES:
        if path.startswith(prefix + "/"):
            return prefix + "/"
    return None


def offending(path: str) -> str | None:
    """Return the rule that path breaks, or None."""
    base = path.rsplit("/", 1)[-1]
    for glob in NAME_GLOBS:
        if fnmatch.fnmatchcase(base, glob):
            return glob
    if base.endswith(SUFFIXES):
        return "suffix " + base[base.rindex(".") :]
    rule = _dir_rule(path)
    if rule is not None:
        return rule
    for glob in PATH_GLOBS:
        if fnmatch.fnmatchcase(path, glob):
            return glob
    return None


def _walk_files(root: Path) -> list[str]:
    """Every file under root except target/ and .git/, as slash-separated paths."""
    files: list[str] = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = [d for d in dirnames if d not in (".git", "target")]
        rel = Path(dirpath).relative_to(root).as_posix()
        prefix = "" if rel == "." else rel + "/"
        files.extend(prefix + name for name in filenames)
    return files


def tracked_files(root: Path) -> list[str]:
    """Files that git tracks; without git, the files of the copy."""
    try:
        # Fixed argument list, no shell, and the repository root is ours.
        out = subprocess.run(  # noqa: S603 -- fixed argument list, no shell
            ["git", "-C", str(root), "ls-files", "-z"],  # noqa: S607 -- git from PATH
            check=True,
            capture_output=True,
        ).stdout
    except (OSError, subprocess.CalledProcessError):
        return _walk_files(root)
    return [p for p in out.decode("utf-8", "surrogateescape").split("\0") if p]


def _fail(message: str) -> None:
    """Print the message on stderr and exit with status 1."""
    print(message, file=sys.stderr)
    sys.exit(1)


def self_test() -> None:
    """Check the rules on fixed paths."""
    bad = [
        "cobol/tests/.grok-write-06fce.tmp",
        "a/b.orig",
        "x/.scratch-1/y.txt",
        "perl/blib/lib/M.pm",
        "perl/pm_to_blib",
        "perl/MYMETA.json",
        "python/build/lib.txt",
        "src/obj/a.txt",
        "lib/foo.o",
        "bin/tool.exe",
        "pkg/x.pyc",
    ]
    good = [
        "src/lib.rs",
        "tools/gate.sh",
        "perl/lib/Math.pm",
        "python/pyproject.toml",
        "docs/obj-notes.md",
        "tests/fixtures/MANIFEST",
    ]
    for path in bad:
        if offending(path) is None:
            _fail(f"self-test: {path} should be refused")
    for path in good:
        if offending(path) is not None:
            _fail(f"self-test: {path} should be allowed")
    print("check_tracked_scratch.py: self-test passed")


def main() -> None:
    """Check the tracked files of the current directory."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return
    found = []
    for path in tracked_files(Path.cwd()):
        rule = offending(path)
        if rule is not None:
            found.append((path, rule))
    for path, rule in found:
        print(f"tracked scratch or build file: {path} (rule {rule})", file=sys.stderr)
    if found:
        _fail(f"check_tracked_scratch.py: {len(found)} tracked file(s) must not be in git")
    print("check_tracked_scratch.py: no tracked scratch or build file")


if __name__ == "__main__":
    main()
