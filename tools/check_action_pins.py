"""Gate check of GitHub Actions pins, standard library only.

Run as: python3 -I tools/check_action_pins.py [--self-test] [dir ...]

Reads every .yml and .yaml file under .github/workflows (or the directories given) and fails when:
  - a file pins pypa/gh-action-pypi-publish to the commit aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b,
    which does not exist in that repository; the real v1.14.3 tag is
    7245906fb61fa33a13554f9d5fb856fe61758086;
  - a `uses: owner/repo@<ref>` line has a ref that is not 40 lowercase hex characters;
  - a one-line `run:` or `name:` value does not start with a quote, `|` or `>` and holds ": " or
    ends with ":" (YAML then reads a mapping, and GitHub refuses the whole file);
  - a step that has `uses:` also has `shell:` or `run:` (GitHub rejects the step).
The check makes no network call. --self-test checks three cases: the bad pin, a short sha
and a correct file.
"""

import pathlib
import re
import sys
from collections.abc import Sequence

ROOT = pathlib.Path(__file__).resolve().parent.parent
BAD_PYPI_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
GOOD_PYPI_PIN = "7245906fb61fa33a13554f9d5fb856fe61758086"
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*([\w.-]+/[\w.-]+(?:/[\w./-]+)?)@(\S+)")
FULL_SHA = re.compile(r"[0-9a-f]{40}")


SCALAR_LINE = re.compile(r"^\s*(?:-\s+)?(run|name):[ \t]+(.*)$")
STEP_KEY = re.compile(r"^\s*-\s+([A-Za-z_][\w-]*):")
PLAIN_KEY = re.compile(r"([A-Za-z_][\w-]*):")


def scalar_errors(name: str, lines: Sequence[str]) -> list[str]:
    """Flag a one-line run or name value that YAML reads as a mapping."""
    errors = []
    for number, line in enumerate(lines, 1):
        match = SCALAR_LINE.match(line)
        if match is None:
            continue
        value = re.sub(r"\s+#.*$", "", match[2]).strip()
        if not value or value[0] in "\"'|>":
            continue
        if ": " in value or value.endswith(":"):
            errors.append(
                f"{name}:{number}: {match[1]}: value holds a colon and a space "
                "or ends with a colon; quote it or write it as a block (run: |)"
            )
    return errors


def step_errors(name: str, lines: Sequence[str]) -> list[str]:
    """Flag a step that has uses: and also shell: or run:. A step starts at a `- key:` line."""
    blocks = []  # [start line, key column, keys]
    for number, line in enumerate(lines, 1):
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        indent = len(line) - len(line.lstrip())
        step = STEP_KEY.match(line)
        if step:
            blocks.append([number, line.index(step[1]), {step[1]}])
            continue
        if blocks and indent < blocks[-1][1]:
            blocks[-1][1] = 10**9  # the step ended; no more keys
        elif blocks and indent == blocks[-1][1]:
            key = PLAIN_KEY.match(line.lstrip())
            if key:
                blocks[-1][2].add(key[1])
    return [
        f"{name}:{start}: step has uses: and also shell: or run:; split it into two steps"
        for start, _col, keys in blocks
        if "uses" in keys and ("shell" in keys or "run" in keys)
    ]


def check_text(name: str, text: str) -> list[str]:
    """Return one error per bad pin line, naming the file and line number."""
    errors = scalar_errors(name, text.splitlines()) + step_errors(name, text.splitlines())
    for number, line in enumerate(text.splitlines(), 1):
        where = f"{name}:{number}"
        if f"pypa/gh-action-pypi-publish@{BAD_PYPI_PIN}" in line:
            errors.append(
                f"{where}: pypa/gh-action-pypi-publish is pinned to {BAD_PYPI_PIN}, "
                f"which does not exist; use {GOOD_PYPI_PIN} (v1.14.3)"
            )
            continue
        match = USES.match(line)
        if match and FULL_SHA.fullmatch(match[2]) is None:
            errors.append(
                f"{where}: {match[1]}@{match[2]} is not a 40-character lowercase hex commit"
            )
    return errors


def self_test() -> None:
    """Check the three cases: the bad pin, a short sha and a correct file."""
    good = (
        "jobs:\n  p:\n    steps:\n"
        f"      - uses: pypa/gh-action-pypi-publish@{GOOD_PYPI_PIN} # v1.14.3\n"
    )
    bad_pin = good.replace(GOOD_PYPI_PIN, BAD_PYPI_PIN)
    short = good.replace(GOOD_PYPI_PIN, "7245906")
    cases = [
        ("bad-pin.yml", bad_pin, 1),
        ("short-sha.yml", short, 1),
        ("good.yml", good, 0),
    ]
    for name, text, expected in cases:
        found = check_text(name, text)
        problem = ""
        if len(found) != expected:
            problem = f"{name}: expected {expected} errors, got {found}"
        elif expected and f"{name}:4:" not in found[0]:
            problem = f"{name}: error does not name line 4: {found[0]}"
        if problem:
            print(f"check_action_pins --self-test: {problem}", file=sys.stderr)
            sys.exit(1)
    # The workflow line rules: a colon in a one-line run value, and uses: with run: in one step.
    scalar_bad = "jobs:\n  p:\n    steps:\n      - name: a: b\n"
    scalar_good = (
        "jobs:\n  p:\n    steps:\n      - name: a b\n"
        "        run: |\n          echo a: b\n"
    )
    step_bad = (
        f"jobs:\n  p:\n    steps:\n      - uses: actions/checkout@{GOOD_PYPI_PIN}\n"
        "        run: ls\n"
    )
    step_good = (
        f"jobs:\n  p:\n    steps:\n      - uses: actions/checkout@{GOOD_PYPI_PIN}\n"
        "        with:\n          x: 1\n      - run: ls\n"
    )
    for label, found, expected in (
        ("colon-value", scalar_errors("v.yml", scalar_bad.splitlines()), 1),
        ("block-value", scalar_errors("v.yml", scalar_good.splitlines()), 0),
        ("uses-and-run", step_errors("s.yml", step_bad.splitlines()), 1),
        ("uses-then-run-step", step_errors("s.yml", step_good.splitlines()), 0),
    ):
        if len(found) != expected:
            print(
                f"check_action_pins --self-test: {label}: expected {expected}, got {found}",
                file=sys.stderr,
            )
            sys.exit(1)
    print("check_action_pins --self-test: 3 pin cases and 4 workflow line cases pass")


def main() -> None:
    """Run the self-test or check the workflow directories."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return
    args = [a for a in sys.argv[1:] if a != "--self-test"]
    dirs = [pathlib.Path(a) for a in args] or [ROOT / ".github" / "workflows"]
    files = sorted(p for d in dirs for p in list(d.glob("*.yml")) + list(d.glob("*.yaml")))
    errors = []
    for path in files:
        try:
            shown = str(path.relative_to(ROOT))
        except ValueError:
            shown = str(path)
        errors += check_text(shown, path.read_text(encoding="utf-8"))
    for e in errors:
        print(f"check_action_pins: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print("check_action_pins: all action pins are full commit hashes; none is the bad pypi pin")


if __name__ == "__main__":
    main()
