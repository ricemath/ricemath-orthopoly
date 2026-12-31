"""Check the user pages of the repository (standard library only).

Usage: python3 -I tools/check_pages.py [--self-test]
A page is checked when it holds the line `<!-- user-page -->`.
"""

import re
import sys
import tempfile
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-orthopoly/blob/main/"
LANGUAGES = "**Languages:** " + " | ".join(
    f"[{text}]({BASE + path})"
    for text, path in [
        ("Rust", "README.md"),
        ("Go", "go/README.md"),
        ("Python", "python/README.md"),
        ("JavaScript and TypeScript", "wasm/js/README.md"),
        ("C", "docs/c-api.md"),
        ("R", "r/README.md"),
        ("Perl", "docs/perl.md"),
        ("Java", "java/README.md"),
        ("Ada", "docs/ada.md"),
        ("Kotlin", "kotlin/README.md"),
        ("Fortran", "fortran/README.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
        ("C# and .NET", "csharp/README.md"),
        ("Excel", "docs/excel.md"),
        ("PHP", "php/README.md"),
        ("Swift", "swift/README.md"),
        ("Visual Basic", "vb/README.md"),
        ("COBOL", "cobol/README.md"),
    ]
)
MARK = "<!-- user-page -->"
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\nCopyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the [Apache Licence 2.0]({BASE}LICENSE-APACHE), "
    f"at your option.\n\n{MARK}"
)
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "docs/guide/numbers-with-an-uncertainty.md",
         "python/README.md", "wasm/js/README.md", "go/README.md", "fortran/README.md",
         "cobol/README.md", "r/README.md", "java/README.md", "csharp/README.md", "docs/*.md",
         "docs/pages/*.md", "kotlin/README.md", "php/README.md", "swift/README.md",
         "vb/README.md"]
PREP = "<!-- package: in preparation -->"
REGISTRY_ABSENCE = re.compile(
    r"\b(?:not\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)"
    r"|in\s+no\s+package\s+registry|not\s+published|no\s+release\s+yet)\b",
    re.IGNORECASE,
)
NO_NOTES = ("functions.md", "under-construction.md", "numbers-with-an-uncertainty.md")


def norm(name: str) -> str:
    """Compare names without case and without punctuation."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def crate_names(root: Path) -> list[str]:
    """Return the public function names that src/lib.rs re-exports."""
    text = (root / "src/lib.rs").read_text(encoding="utf-8")
    names: list[str] = []
    for block in re.findall(r"^pub use [a-z_]+::\{?([^;]*?)\};?$", text, re.MULTILINE | re.DOTALL):
        names += [n.strip() for n in block.split(",") if re.fullmatch(r"\s*[a-z][a-z0-9_]*\s*", n)]
    # Generated forms follow their plain function in the documentation.
    generated = {
        name for path in (root / "src/generated").glob("*.rs")
        for name in re.findall(r"^pub fn (\w+)\(", path.read_text(encoding="utf-8"), re.MULTILINE)
    }
    return sorted(set(names) - generated)


def sections(text: str) -> dict[str, str | None]:
    """Map each ### name to its 'In plain words' paragraph (None when absent)."""
    out: dict[str, str | None] = {}
    for m in re.finditer(r"^### (.+?)\n(.*?)(?=^#{1,3} |\Z)", text, re.MULTILINE | re.DOTALL):
        p = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", m.group(2), re.DOTALL)
        out[m.group(1).strip().strip("`")] = " ".join(p.group(1).split()) if p else None
    return out


def check_functions(root: Path, errs: list[str]) -> dict[str, str | None]:
    """Check docs/pages/functions.md against the crate root."""
    path = root / "docs/pages/functions.md"
    if not path.exists():
        errs.append("docs/pages/functions.md: missing")
        return {}
    secs = sections(path.read_text(encoding="utf-8"))
    for name in crate_names(root):
        if name not in secs:
            errs.append(f"docs/pages/functions.md: no ### header for {name}")
        elif not secs[name]:
            errs.append(f"docs/pages/functions.md: no 'In plain words' paragraph for {name}")
    return secs


def check_text(rel: str, text: str, errs: list[str]) -> str:
    """Check the fixed parts of a page; return the text before '## Technical notes'."""
    notes = text.find("\n## Technical notes")
    body = text if notes < 0 else text[:notes]
    if LANGUAGES not in text:
        errs.append(f"{rel}: the Languages line is missing")
    if FOOTER not in text:
        errs.append(f"{rel}: the footer is missing")
    if "## Release notes" not in text and Path(rel).name not in NO_NOTES:
        errs.append(f"{rel}: '## Release notes' is missing")
    plain = body.replace(LANGUAGES, "").replace(FOOTER, "")
    errs += [f"{rel}: banned text '{w}'" for w in BANNED if w in plain]
    for line in plain.splitlines():
        if REGISTRY_ABSENCE.search(line):
            # Keep the platform availability matrix as requested; it describes wheel coverage.
            if rel == "python/README.md" and line.lstrip().startswith("|"):
                continue
            errs.append(f"{rel}: registry or release absence claim: {line.strip()}")
    return body


def check_page(rel: str, text: str, base: dict[str, str | None], errs: list[str]) -> None:
    """Check one user page: fixed parts, then each documented function."""
    secs = sections(check_text(rel, text, errs))
    if Path(rel).name in NO_NOTES or PREP in text:
        return
    absent: set[str] = set()
    for m in re.finditer(r"^Not in this language: (.*)$", text, re.MULTILINE):
        absent |= {norm(n) for n in re.split(r"[,\s]+", m.group(1).strip("` .")) if n}
    for name, words in base.items():
        key = norm(name)
        hit = [k for k in secs if norm(k) in (key, "new" + key)]
        if not hit and not absent & {key, "new" + key}:
            errs.append(f"{rel}: function {name} is missing, not in 'Not in this language'")
        errs += [f"{rel}: the 'In plain words' paragraph of {k} differs from functions.md"
                 for k in hit if secs[k] != words]


def run(root: Path) -> list[str]:
    """Return the list of faults of the pages under root."""
    errs: list[str] = []
    base = check_functions(root, errs)
    seen: set[Path] = set()
    for pat in PAGES:
        for p in sorted(root.glob(pat)):
            text = p.read_text(encoding="utf-8")
            if p not in seen and MARK in text:
                check_page(str(p.relative_to(root)), text, base, errs)
            seen.add(p)
    return errs


def fake_root(tmp: str, lib: str, funcs: str, page: str) -> Path:
    """Write a small repository for the self-test."""
    root = Path(tmp)
    (root / "src").mkdir()
    (root / "docs/pages").mkdir(parents=True)
    (root / "src/lib.rs").write_text(lib, encoding="utf-8")
    (root / "docs/pages/functions.md").write_text(funcs, encoding="utf-8")
    (root / "README.md").write_text(page, encoding="utf-8")
    return root


def self_test() -> int:
    """Run each fault case; return the number of cases that do not behave."""
    good = (f"# T\n\n{LANGUAGES}\n\n## Release notes\n\nx\n\n### foo_bar\n\n"
            f"**In plain words:** One. Two.\n\nNot in this language: baz\n\n{FOOTER}\n")
    funcs = ("### foo_bar\n\n**In plain words:** One. Two.\n\n"
             "### baz\n\n**In plain words:** Three.\n")
    cases = [
        ("ok", good, "", False),
        ("go prefix", good.replace("foo_bar", "NewFooBar"), "", False),
        ("banned in notes", good.replace(FOOTER, "## Technical notes\n\nPLAN.md\n\n" + FOOTER),
         "", False),
        ("missing section", good.replace("### foo_bar", "### other"), "foo_bar is missing", True),
        ("changed words", good.replace("Two.", "Changed."), "differs", True),
        ("missing footer", good.replace(FOOTER, MARK), "footer is missing", True),
        ("missing languages", good.replace(LANGUAGES, ""), "Languages line", True),
        ("banned", good.replace("x\n", "see PLAN.md\n", 1), "banned text 'PLAN.md'", True),
        ("registry absence", good.replace("x\n", "The package is not on NuGet yet.\n", 1),
         "README.md: registry or release absence claim", True),
        ("missing notes", good.replace("## Release notes", "## Other"), "Release notes", True),
    ]
    bad = 0
    for label, page, want, fails in cases:
        with tempfile.TemporaryDirectory() as tmp:
            errs = run(fake_root(tmp, "pub use a::{foo_bar, baz};\n", funcs, page))
        if bool(errs) != fails or not all(want in e for e in errs[:1] if want):
            bad += 1
            print(f"self-test FAIL: {label}: {errs}")
    with tempfile.TemporaryDirectory() as tmp:
        errs = run(fake_root(tmp, "pub use a::{foo_bar};\n", "### foo_bar\n\nText.\n", "x"))
    if not any("In plain words" in e for e in errs):
        bad += 1
        print("self-test FAIL: function without paragraph")
    prep = (f"# K\n\n{LANGUAGES}\n\n{PREP}\nThe K package is in preparation.\n\n"
            f"## Release notes\n\nThe package is being prepared.\n\n{FOOTER}\n")
    for label, page, fails in (("prep page", prep, False),
                               ("no prep line", prep.replace(PREP + "\n", ""), True)):
        with tempfile.TemporaryDirectory() as tmp:
            root = fake_root(tmp, "pub use a::{foo_bar};\n", "### foo_bar\n\nText.\n", "x")
            (root / "kotlin").mkdir()
            (root / "kotlin/README.md").write_text(page, encoding="utf-8")
            errs = [e for e in run(root) if e.startswith("kotlin/")]
        if bool(errs) != fails:
            bad += 1
            print(f"self-test FAIL: {label}: {errs}")
    with tempfile.TemporaryDirectory() as tmp:
        root = fake_root(tmp, "pub use a::{foo_bar, foo_bar_ratio, hand_ratio};\n", funcs, good)
        generated = root / "src/generated"
        generated.mkdir()
        (generated / "a.rs").write_text("pub fn foo_bar_ratio() {}\n", encoding="utf-8")
        if crate_names(root) != ["foo_bar", "hand_ratio"]:
            bad += 1
            print("self-test FAIL: exclude only generated declarations")
    return bad


def main() -> int:
    """Run the self-test or the check; return the exit code."""
    if "--self-test" in sys.argv:
        bad = self_test()
        print("check_pages self-test:", "FAILED" if bad else "ok")
        return 1 if bad else 0
    errs = run(Path(__file__).resolve().parent.parent)
    for e in errs:
        print("check_pages:", e)
    print("check_pages:", "FAILED" if errs else "ok")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
