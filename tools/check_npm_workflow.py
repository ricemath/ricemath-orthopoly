"""Check .github/workflows/npm.yml: npm publish runs only on a tag, in environment npm.

A manual run (workflow_dispatch) must never publish. Standard library only.

Usage:
  python3 -I tools/check_npm_workflow.py [FILE]
  python3 -I tools/check_npm_workflow.py --self-test
"""

import re
import sys
from pathlib import Path

DEFAULT_FILE = ".github/workflows/npm.yml"
TAG_ONLY_IF = "github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')"
TAGS_LINE = re.compile(r"^    tags: (.*)$")
JOB_LINE = re.compile(r"^  (\w[\w-]*):\s*$")
JOB_IF_LINE = re.compile(r"^    if: (.*)$")
ENVIRONMENT_LINE = re.compile(r"^    environment: npm\s*$")
USES_LINE = re.compile(r"^\s*(?:-\s*)?uses\s*:\s*(\S+)")
SHA = re.compile(r"[0-9a-fA-F]{40}")


def job_owners(lines: list[str]) -> dict[int, str]:
    """Map each line number (1-based) in the jobs section to the name of its job."""
    owners: dict[int, str] = {}
    in_jobs = False
    current = None
    for number, line in enumerate(lines, 1):
        if line == "jobs:":
            in_jobs = True
            continue
        if in_jobs and line and not line[0].isspace():
            in_jobs = False
        if not in_jobs:
            continue
        job = JOB_LINE.match(line)
        if job:
            current = job[1]
        if current is not None:
            owners[number] = current
    return owners


def check_triggers(path: str, lines: list[str]) -> list[str]:
    """Check that the tag trigger is npm-v* and that workflow_dispatch is present."""
    errors = []
    if not any(re.match(r"^  workflow_dispatch:\s*$", line) for line in lines):
        errors.append(f"{path}:1: workflow_dispatch trigger is missing")
    tags = [(n, TAGS_LINE.match(line)[1].strip()) for n, line in enumerate(lines, 1)
            if TAGS_LINE.match(line)]
    if not tags:
        errors.append(f"{path}:1: tag trigger is missing: the tag pattern must be npm-v*")
    for number, value in tags:
        if value != "['npm-v*']":
            errors.append(f"{path}:{number}: tag pattern must be 'npm-v*', found {value}")
    return errors


def check_publish_lines(path: str, lines: list[str], owners: dict[int, str]) -> list[str]:
    """Every npm publish that is not a dry run needs a tag-only job if and environment npm."""
    errors = []
    for number, line in enumerate(lines, 1):
        if "npm publish" not in line or "--dry-run" in line or line.lstrip().startswith("#"):
            continue
        job = owners.get(number)
        if job is None:
            errors.append(f"{path}:{number}: npm publish without --dry-run is outside any job")
            continue
        block = [text for n, text in enumerate(lines, 1) if owners.get(n) == job]
        if not any(JOB_IF_LINE.match(text) and TAG_ONLY_IF in text for text in block):
            errors.append(f"{path}:{number}: npm publish without --dry-run can run on "
                          f"workflow_dispatch: job {job} has no tag-only if:")
        if not any(ENVIRONMENT_LINE.match(text) for text in block):
            errors.append(f"{path}:{number}: publish in job {job} has no environment: npm")
    return errors


def check_tag_version_and_dry_run(path: str, lines: list[str]) -> list[str]:
    """Check the tag/version rule and that the manual run is a dry run."""
    errors = []
    has_check = any("npm-v$version" in line for line in lines)
    has_exit = any(line.strip() == "exit 1" for line in lines)
    if not (has_check and has_exit):
        errors.append(f"{path}:1: the tag/version check is missing: a tag must be npm-v plus "
                      "the version of wasm/js/package.json")
    if not any("npm publish --dry-run --access public" in line for line in lines):
        errors.append(f"{path}:1: the manual run must run npm publish --dry-run --access public")
    return errors


def check_pins(path: str, lines: list[str]) -> list[str]:
    """Every action must be pinned by a full 40-character commit sha."""
    errors = []
    for number, line in enumerate(lines, 1):
        match = USES_LINE.match(line)
        if not match:
            continue
        ref = match[1]
        sha = ref.rpartition("@")[2]
        if "@" not in ref or not SHA.fullmatch(sha):
            errors.append(f"{path}:{number}: action is not pinned by a 40-character sha: {ref}")
    return errors


def check(path: str, text: str) -> list[str]:
    """Return the errors of one workflow text; each error names the file and the line."""
    lines = text.splitlines()
    owners = job_owners(lines)
    return (check_triggers(path, lines)
            + check_publish_lines(path, lines, owners)
            + check_tag_version_and_dry_run(path, lines)
            + check_pins(path, lines))


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:

permissions:
  contents: read

jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag
        if: github.ref_type == 'tag'
        working-directory: wasm/js
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version=$(node -p "require('./package.json').version")
          if [ "$TAG" != "npm-v$version" ]; then
            echo "tag $TAG does not match npm-v$version" >&2
            exit 1
          fi
      - name: Dry run of the publish
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Publish with provenance
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""

PIN = "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683"
TAG_IF = "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n"

CASES = [
    ("publish runs on workflow_dispatch", GOOD.replace(TAG_IF, ""),
     "can run on workflow_dispatch"),
    ("publish has no environment: npm", GOOD.replace("    environment: npm\n", ""),
     "has no environment: npm"),
    ("tag pattern is not npm-v*", GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
     "tag pattern must be 'npm-v*'"),
    ("tag/version check is missing", GOOD.replace("npm-v$version", "npm-x"),
     "the tag/version check is missing"),
    ("action is not pinned by a sha", GOOD.replace(PIN, "actions/checkout@v4", 1),
     "not pinned by a 40-character sha"),
]


def self_test() -> int:
    """Run the good file and each failure case; return 0 when every case behaves."""
    failures = []
    good = check("self-test good file", GOOD)
    if good:
        failures.append(f"good file was rejected: {good}")
    for name, text, expected in CASES:
        errors = check("self-test " + name, text)
        if not any(expected in error and re.search(r":\d+: ", error) for error in errors):
            failures.append(f"case '{name}' was not reported (expected '{expected}'): {errors}")
    if failures:
        print("\n".join(failures), file=sys.stderr)
        return 1
    print(f"check_npm_workflow self-test: {len(CASES)} failure cases and one good file")
    return 0


def main(argv: list[str]) -> int:
    """Check the workflow named by the argument, or run the self-test."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    path = argv[1] if len(argv) > 1 else DEFAULT_FILE
    errors = check(path, Path(path).read_text(encoding="utf-8"))
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print(f"{path}: npm publish runs only on an npm-v tag, in environment npm; "
          "a manual run is a dry run")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
