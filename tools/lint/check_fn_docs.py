"""Check the rustdoc sections of every public function in src/**/*.rs.

Each public function needs `# Usage`, `# Examples` and `# See also`, and `# Errors` when it
returns Result. Standard library only. Prints file:line and the missing sections; exit 1 when
any is missing. Run from anywhere: python3 -I tools/lint/check_fn_docs.py
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# Only plain `pub fn` is public API; `pub(crate)` and similar are not.
PUB_FN = re.compile(r"^\s*pub\s+(?:const\s+)?(?:unsafe\s+)?fn\s+(\w+)")
RESULT = re.compile(r"->\s*(?:core::result::)?Result\b")


def signature(lines: list[str], start: int) -> str:
    """Return the text of the signature from `start` up to the body or semicolon."""
    text = ""
    for line in lines[start:]:
        text += line + "\n"
        if "{" in line or line.rstrip().endswith(";"):
            break
    return text.split("{")[0]


def doc_headings(lines: list[str], start: int) -> set[str]:
    """Return the `# Heading` names in the `///` block above `start`, skipping attributes."""
    i = start - 1
    while i >= 0 and lines[i].lstrip().startswith("#["):
        i -= 1
    heads: set[str] = set()
    while i >= 0 and lines[i].lstrip().startswith("///"):
        text = lines[i].lstrip()[3:].strip()
        if text.startswith("#"):
            heads.add(text.lstrip("#").strip())
        i -= 1
    return heads


def check_file(path: Path) -> list[str]:
    """Return one message per public function of `path` that lacks a section."""
    problems = []
    lines = path.read_text(encoding="utf-8").splitlines()
    for idx, line in enumerate(lines):
        if line.strip().startswith("#[cfg(test)]"):
            break
        m = PUB_FN.match(line)
        if not m:
            continue
        heads = doc_headings(lines, idx)
        need = ["Usage", "Examples", "See also"]
        if RESULT.search(signature(lines, idx)):
            need.append("Errors")
        missing = [s for s in need if s not in heads]
        if missing:
            names = ", ".join(f"# {s}" for s in missing)
            where = f"{path.relative_to(ROOT)}:{idx + 1}"
            problems.append(f"{where}: pub fn {m.group(1)} lacks: {names}")
    return problems


def main() -> int:
    """Check every source file and return the exit status."""
    problems: list[str] = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        # Generated forms inherit the documentation of their plain functions.
        if "generated" not in path.relative_to(ROOT / "src").parts:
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
