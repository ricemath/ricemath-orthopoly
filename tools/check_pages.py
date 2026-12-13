#!/usr/bin/env python3
"""Check the user pages of the repository (standard library only).

Usage: tools/check_pages.py [--self-test]
"""
import re
import sys
import tempfile
from pathlib import Path

LANGUAGES = (
    '**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | '
    '[Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | '
    '[Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | '
    '[JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | '
    '[C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | '
    '[R (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#r) | '
    '[Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | '
    '[Java (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#java) | '
    '[Ada (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#ada) | '
    '[Kotlin (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#kotlin) | '
    '[Fortran (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#fortran) | '
    '[MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | '
    '[C# and .NET (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#csharp) | '
    '[Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | '
    '[PHP (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#php) | '
    '[Swift (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#swift) | '
    '[Visual Basic (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#vb)'
)
FOOTER = (
    '---\n'
    '**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n'
    '\n'
    'Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.\n'
    '\n'
    '<!-- user-page -->\n'
)
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md",
         "docs/*.md", "docs/pages/*.md"]
NO_NOTES = ("functions.md", "under-construction.md")


def consts():
    return LANGUAGES.strip(), FOOTER.strip()


def norm(name):
    return re.sub(r"[^a-z0-9]", "", name.lower())


def crate_names(root):
    text = (root / "src/lib.rs").read_text(encoding="utf-8")
    names = []
    for block in re.findall(r"^pub use [a-z_]+::\{?([^;]*?)\};?$", text, re.M | re.S):
        names += [n.strip() for n in block.split(",") if re.fullmatch(r"\s*[a-z][a-z0-9_]*\s*", n)]
    return sorted(set(names))


def sections(text):
    """Map each ### name to its 'In plain words' paragraph (None if absent)."""
    out = {}
    for m in re.finditer(r"^### (.+?)\n(.*?)(?=^#{1,3} |\Z)", text, re.M | re.S):
        p = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", m.group(2), re.S)
        out[m.group(1).strip().strip("`")] = " ".join(p.group(1).split()) if p else None
    return out


def check_functions(root, errs):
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


def check_page(root, rel, text, base, lang, foot, errs):
    notes = text.find("\n## Technical notes")
    body = text if notes < 0 else text[:notes]
    if lang not in text:
        errs.append(f"{rel}: the Languages line is missing")
    if foot not in text:
        errs.append(f"{rel}: the footer is missing")
    if "## Release notes" not in text and Path(rel).name not in NO_NOTES:
        errs.append(f"{rel}: '## Release notes' is missing")
    for word in BANNED:
        if word in body.replace(lang, "").replace(foot, ""):
            errs.append(f"{rel}: banned text '{word}'")
    secs = sections(body)
    keyed = {norm(k): v for k, v in base.items()}
    absent = set()
    for m in re.finditer(r"^Not in this language: (.*)$", text, re.M):
        absent |= {norm(n) for n in re.split(r"[,\s]+", m.group(1).strip("` .")) if n}
    if Path(rel).name not in NO_NOTES:
        for name in base:
            key = norm(name)
            hit = [k for k in secs if norm(k) in (key, "new" + key)]
            if not hit and key not in absent and "new" + key not in absent:
                errs.append(f"{rel}: function {name} is missing and not named in 'Not in this language'")
            for k in hit:
                if secs[k] != keyed[key]:
                    errs.append(f"{rel}: the 'In plain words' paragraph of {k} differs from functions.md")


def run(root):
    errs = []
    base = check_functions(root, errs)
    lang, foot = consts()
    seen = set()
    for pat in PAGES:
        for p in sorted(root.glob(pat)):
            rel = str(p.relative_to(root))
            if rel in seen:
                continue
            seen.add(rel)
            text = p.read_text(encoding="utf-8")
            if MARK in text:
                check_page(root, rel, text, base, lang, foot, errs)
    return errs


def self_test():
    lang, foot = consts()
    good = ("# T\n\n" + lang + "\n\n## Release notes\n\nx\n\n### foo_bar\n\n**In plain words:** One. Two.\n\n"
            "Not in this language: baz\n\n" + foot + "\n")
    fn = "### foo_bar\n\n**In plain words:** One. Two.\n\n### baz\n\n**In plain words:** Three.\n"
    cases = {
        "ok": (good, [], False),
        "missing section": (good.replace("### foo_bar", "### other"), ["function foo_bar is missing"], True),
        "changed words": (good.replace("One. Two.", "One. Changed."), ["differs"], True),
        "missing footer": (good.replace(foot, MARK), ["footer is missing"], True),
        "missing languages": (good.replace(lang, ""), ["Languages line"], True),
        "banned": (good.replace("x\n", "see PLAN.md\n", 1), ["banned text 'PLAN.md'"], True),
        "banned in notes": (good.replace(foot, "## Technical notes\n\nPLAN.md\n\n" + foot), [], False),
        "missing notes": (good.replace("## Release notes", "## Other"), ["Release notes"], True),
        "go prefix": (good.replace("foo_bar", "NewFooBar"), [], False),
    }
    bad = 0
    for label, (page, want, fails) in cases.items():
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            (root / "src").mkdir()
            (root / "docs/pages").mkdir(parents=True)
            (root / "src/lib.rs").write_text("pub use a::{foo_bar, baz};\n")
            (root / "docs/pages/functions.md").write_text(fn)
            (root / "README.md").write_text(page)
            errs = run(root)
            ok = bool(errs) == fails and all(any(w in e for e in errs) for w in want)
            if not ok:
                bad += 1
                print(f"self-test FAIL: {label}: {errs}")
    # A function with no paragraph
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        (root / "src").mkdir()
        (root / "docs/pages").mkdir(parents=True)
        (root / "src/lib.rs").write_text("pub use a::{foo_bar};\n")
        (root / "docs/pages/functions.md").write_text("### foo_bar\n\nText.\n")
        if not any("In plain words" in e for e in run(root)):
            bad += 1
            print("self-test FAIL: no paragraph")
    return bad


def main():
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
