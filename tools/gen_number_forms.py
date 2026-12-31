"""Check generated number-form files for public functions.

Usage: python3 -I tools/gen_number_forms.py --check [--complete]
       python3 -I tools/gen_number_forms.py --write MODULE...
       python3 -I tools/gen_number_forms.py --join
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
JOINED = ROOT / "docs/number-forms.tsv"
COLUMNS = (
    "function",
    "f64",
    "f32",
    "uncertain",
    "ratio",
    "integer",
    "formula",
    "example",
    "reason",
)
HEAD = "\t".join(COLUMNS) + "\n"
FORM = re.compile(r"_(u|propagate|budget|f32|ratio)$")
# Include callback bounds such as `<F: Fn(f64) -> f64>` in the generic clause.
FUNCTION = re.compile(r"^pub (?:const )?fn (\w+)(<(?:[^()]|\([^()]*\))*?>)?\(", re.MULTILINE)


def modules() -> list[str]:
    """Return Rust modules that contain public functions."""
    found = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        module = path.relative_to(ROOT / "src").with_suffix("").as_posix()
        if module in {"lib", "number"} or "generated/" in module:
            continue
        if FUNCTION.search(path.read_text(encoding="utf-8").split("#[cfg(test)]", 1)[0]):
            found.append(module)
    return found


def check(*, complete: bool) -> None:
    """Check present lists and their generated module links."""
    listed = (
        sorted(path.relative_to(LISTS).with_suffix("").as_posix() for path in LISTS.rglob("*.tsv"))
        if LISTS.is_dir()
        else []
    )
    missing = [module for module in modules() if module not in listed]
    if complete and missing:
        raise SystemExit(
            "\n".join(f"{m}: no docs/number-forms/{m}.tsv; run --write {m}" for m in missing)
        )
    if JOINED.is_file():
        expected = "module\t" + HEAD
        for module in listed:
            for line in (LISTS / f"{module}.tsv").read_text(encoding="utf-8").splitlines()[1:]:
                if not line.startswith("#"):
                    expected += f"{module}\t{line}\n"
        if JOINED.read_text(encoding="utf-8") != expected:
            message = "docs/number-forms.tsv: is old; run tools/gen_number_forms.py --join"
            raise SystemExit(message)
    print(f"number forms: ok, {len(listed)} modules; without a list: {' '.join(missing) or 'none'}")


def main() -> None:
    """Run the selected command."""
    args = sys.argv[1:]
    if args and set(args) <= {"--check", "--complete"}:
        check(complete="--complete" in args)
    elif args == ["--join"]:
        JOINED.write_text("module\t" + HEAD, encoding="utf-8")
    elif args[:1] == ["--write"]:
        message = "--write requires the number-forms authoring implementation"
        raise SystemExit(message)
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()
