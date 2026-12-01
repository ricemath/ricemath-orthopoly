"""Check that every public function in src/**/*.rs has the rustdoc sections
`# Usage`, `# Examples`, `# See also`, and `# Errors` when it returns Result.

Standard library only. Prints file:line and the missing sections; exit 1 when any is missing.
Run from anywhere: python3 -I tools/lint/check_fn_docs.py
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PUB_FN = re.compile(r"^\s*pub(?:\s*\([^)]*\))?\s+(?:const\s+)?(?:unsafe\s+)?(?:extern\s+\"[^\"]*\"\s+)?fn\s+(\w+)")
# Only plain `pub fn` is public API; `pub(crate)` and friends are not.
PLAIN_PUB = re.compile(r"^\s*pub\s+(?!\()")


def signature(lines, start):
    """Return the text of the signature from `start` up to the body or semicolon."""
    text = ""
    for line in lines[start:]:
        text += line + "\n"
        if "{" in line or line.rstrip().endswith(";"):
            break
    return text.split("{")[0]


def doc_block(lines, start):
    """Return the `///` lines above `start`, skipping attributes."""
    i = start - 1
    while i >= 0 and lines[i].lstrip().startswith("#["):
        i -= 1
    block = []
    while i >= 0 and lines[i].lstrip().startswith("///"):
        block.append(lines[i].lstrip()[3:])
        i -= 1
    return block


def check_file(path):
    problems = []
    lines = path.read_text(encoding="utf-8").splitlines()
    in_tests = False
    for idx, line in enumerate(lines):
        if line.strip().startswith("#[cfg(test)]"):
            in_tests = True
        if in_tests:
            continue
        m = PUB_FN.match(line)
        if not m or not PLAIN_PUB.match(line):
            continue
        heads = {h.strip() for h in (d.strip() for d in doc_block(lines, idx)) if h.startswith("#")}
        heads = {h.lstrip("#").strip() for h in heads}
        need = ["Usage", "Examples", "See also"]
        if re.search(r"->\s*(?:core::result::)?Result\b", signature(lines, idx)):
            need.append("Errors")
        missing = [s for s in need if s not in heads]
        if missing:
            problems.append(f"{path.relative_to(ROOT)}:{idx + 1}: pub fn {m.group(1)} lacks: " + ", ".join(f"# {s}" for s in missing))
    return problems


def main():
    problems = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        problems.extend(check_file(path))
    for p in problems:
        print(p)
    if problems:
        print(f"check_fn_docs: {len(problems)} public function(s) with missing sections")
        return 1
    print("check_fn_docs: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
