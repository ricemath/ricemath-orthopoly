#!/usr/bin/env python3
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


def check(path, text):
    """Return a list of error strings, each with the file and the line number."""
    errors = []
    lines = text.splitlines()

    def fail(number, message):
        errors.append(f"{path}:{number}: {message}")

    # Map each line of the jobs section to its job name.
    owner = {}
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
            owner[number] = current

    def job_lines(name):
        return [(n, line) for n, line in enumerate(lines, 1) if owner.get(n) == name]

    if not any(re.match(r"^  workflow_dispatch:\s*$", line) for line in lines):
        fail(1, "workflow_dispatch trigger is missing")

    tags = [(n, TAGS_LINE.match(line)[1].strip()) for n, line in enumerate(lines, 1) if TAGS_LINE.match(line)]
    if not tags:
        fail(1, "tag trigger is missing: the tag pattern must be npm-v*")
    for number, value in tags:
        if value != "['npm-v*']":
            fail(number, f"tag pattern must be 'npm-v*', found {value}")

    for number, line in enumerate(lines, 1):
        if "npm publish" not in line or "--dry-run" in line or line.lstrip().startswith("#"):
            continue
        job = owner.get(number)
        if job is None:
            fail(number, "npm publish without --dry-run is outside any job")
            continue
        block = job_lines(job)
        if not any(JOB_IF_LINE.match(text) and TAG_ONLY_IF in text for _, text in block):
            fail(number, f"npm publish without --dry-run can run on workflow_dispatch: job {job} has no tag-only if:")
        if not any(ENVIRONMENT_LINE.match(text) for _, text in block):
            fail(number, f"publish in job {job} has no environment: npm")

    if not any("npm publish --dry-run --access public" in line for line in lines):
        fail(1, "the manual run must run npm publish --dry-run --access public")

    if not any("npm-v$version" in line for line in lines) or not any(line.strip() == "exit 1" for line in lines):
        fail(1, "the tag/version check is missing: a tag must be npm-v plus the version of wasm/js/package.json")

    for number, line in enumerate(lines, 1):
        match = USES_LINE.match(line)
        if not match:
            continue
        ref = match[1]
        sha = ref.rpartition("@")[2]
        if "@" not in ref or not SHA.fullmatch(sha):
            fail(number, f"action is not pinned by a 40-character sha: {ref}")
    return errors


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

CASES = [
    ("publish runs on workflow_dispatch",
     GOOD.replace("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""),
     "can run on workflow_dispatch"),
    ("publish has no environment: npm",
     GOOD.replace("    environment: npm\n", ""),
     "has no environment: npm"),
    ("tag pattern is not npm-v*",
     GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
     "tag pattern must be 'npm-v*'"),
    ("tag/version check is missing",
     GOOD.replace("npm-v$version", "npm-x"),
     "the tag/version check is missing"),
    ("action is not pinned by a sha",
     GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683", "actions/checkout@v4", 1),
     "not pinned by a 40-character sha"),
]


def self_test():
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


def main(argv):
    if argv[1:] == ["--self-test"]:
        return self_test()
    path = argv[1] if len(argv) > 1 else DEFAULT_FILE
    errors = check(path, Path(path).read_text(encoding="utf-8"))
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print(f"{path}: npm publish runs only on an npm-v tag, in environment npm; a manual run is a dry run")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
