"""Gate check of GitHub Actions pins (standard library only): python3 -I tools/check_action_pins.py

Reads every .yml and .yaml file under .github/workflows (or the directories given as arguments)
and fails when:
  - a file pins pypa/gh-action-pypi-publish to the commit aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b,
    which does not exist in that repository (the real v1.14.3 tag is 7245906fb61fa33a13554f9d5fb856fe61758086);
  - a `uses: owner/repo@<ref>` line has a ref that is not 40 lowercase hex characters.
The check makes no network call. Run `--self-test` to check the check on three cases: the bad pin,
a short sha and a correct file.
"""

import pathlib
import re
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
BAD_PYPI_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*([\w.-]+/[\w.-]+(?:/[\w./-]+)?)@(\S+)")
FULL_SHA = re.compile(r"[0-9a-f]{40}")


def check_text(name: str, text: str) -> list[str]:
    """Return one error per bad pin line, naming the file and line number."""
    errors = []
    for number, line in enumerate(text.splitlines(), 1):
        if f"pypa/gh-action-pypi-publish@{BAD_PYPI_PIN}" in line:
            errors.append(f"{name}:{number}: pypa/gh-action-pypi-publish pinned to {BAD_PYPI_PIN}, which does not exist; use 7245906fb61fa33a13554f9d5fb856fe61758086 (v1.14.3)")
            continue
        match = USES.match(line)
        if match and FULL_SHA.fullmatch(match[2]) is None:
            errors.append(f"{name}:{number}: {match[1]}@{match[2]} is not a 40-character lowercase hex commit")
    return errors


def check_dirs(dirs: list[pathlib.Path]) -> list[str]:
    """Check every workflow file in the given directories."""
    errors = []
    files = sorted(p for d in dirs for p in list(d.glob("*.yml")) + list(d.glob("*.yaml")))
    for path in files:
        errors += check_text(str(path.relative_to(ROOT)) if path.is_relative_to(ROOT) else str(path),
                             path.read_text(encoding="utf-8"))
    return errors


def self_test() -> None:
    """Check the three cases: the bad pin, a short sha and a correct file."""
    good = "jobs:\n  p:\n    steps:\n      - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
    bad_pin = good.replace("7245906fb61fa33a13554f9d5fb856fe61758086", BAD_PYPI_PIN)
    short = good.replace("7245906fb61fa33a13554f9d5fb856fe61758086", "7245906")
    cases = [
        ("bad-pin.yml", bad_pin, 1),
        ("short-sha.yml", short, 1),
        ("good.yml", good, 0),
    ]
    for name, text, expected in cases:
        found = check_text(name, text)
        if len(found) != expected:
            raise SystemExit(f"check_action_pins --self-test: {name}: expected {expected} errors, got {found}")
        if expected and f"{name}:4:" not in found[0]:
            raise SystemExit(f"check_action_pins --self-test: {name}: error does not name line 4: {found[0]}")
    print("check_action_pins --self-test: 3 cases pass")


def main() -> None:
    """Run the self-test or check the workflow directories."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return
    args = sys.argv[1:]
    dirs = [pathlib.Path(a) for a in args] or [ROOT / ".github" / "workflows"]
    errors = check_dirs(dirs)
    for e in errors:
        print(f"check_action_pins: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print("check_action_pins: all action pins are full commit hashes; none is the bad pypi pin")


if __name__ == "__main__":
    main()
