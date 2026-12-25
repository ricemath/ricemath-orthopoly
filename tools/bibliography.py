"""Source register of the public functions (standard library only).

    python3 -I tools/bibliography.py --check [--root DIR]
    python3 -I tools/bibliography.py --write [--root DIR]

Inputs (see docs/bibliography/README.md): docs/bibliography/works.toml, functions.toml,
first-gaps.txt, docs/missing-citations.txt, docs/methods/<module>.md and the `work:` keys of
spec/*.yaml. `--write` makes docs/bibliography/works.bib, docs/pages/bibliography.md, the
`# References` part of the rustdoc of each registered function, a `**Sources:**` line in
docs/pages/functions.md and one README line. `--check` fails, with the name and what to write.
"""

import argparse
import pathlib
import re
import sys
import tomllib
from collections.abc import Iterator
from typing import Any

Entry = dict[str, Any]
Funcs = dict[str, Entry]
DEFAULT_ROOT = pathlib.Path(__file__).resolve().parent.parent
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
RANK = {"none": 0, "via": 1, "direct": 2}
READ_WORDS = {
    "direct": "read directly",
    "via": "taken from another work that was read",
    "none": "not read",
}
README_BEGIN = "<!-- bibliography:begin -->"
README_END = "<!-- bibliography:end -->"
DERIVATION_MARK = "Derivation (complete):"


# ---------------------------------------------------------------- scanning src/


def public_functions(root: pathlib.Path) -> dict[str, str]:
    """Return {name: module} for each public function of src/*.rs (not tests, not src/simd)."""
    found = {}
    for path in sorted((root / "src").glob("*.rs")):
        lines = path.read_text(encoding="utf-8").split("\n")
        owner = None
        for line in lines:
            if line.startswith("#[cfg(test)]"):
                break
            head = re.match(r"impl(?:<[^>]*>)?\s+([A-Za-z_][A-Za-z0-9_]*)", line)
            if line.startswith("impl"):
                owner = head.group(1) if head and " for " not in line else None
                continue
            if line.startswith("}"):
                owner = None
                continue
            top = re.match(r"pub (?:const )?fn ([a-z_][a-z0-9_]*)", line)
            if top:
                found[top.group(1)] = path.stem
                continue
            inner = re.match(r"    pub (?:const )?fn ([a-z_][a-z0-9_]*)", line)
            if inner and owner:
                found[f"{owner}::{inner.group(1)}"] = path.stem
    return found


def slug(heading: str) -> str:
    """Make the anchor of a heading."""
    return re.sub(r"[^a-z0-9 _-]", "", heading.strip().lower()).replace(" ", "-")


def headings(path: pathlib.Path) -> dict[str, int]:
    """Map each heading anchor of a Markdown file to its line number."""
    if not path.is_file():
        return {}
    out = {}
    fence = False
    for no, line in enumerate(path.read_text(encoding="utf-8").split("\n")):
        if line.startswith("```"):
            fence = not fence
        match = None if fence else re.match(r"#{1,6} (.+)", line)
        if match:
            out[slug(match.group(1))] = no
    return out


def section_text(path: pathlib.Path, anchor: str) -> str:
    """Return the text of the section with this anchor."""
    lines = path.read_text(encoding="utf-8").split("\n")
    start = None
    for no, line in enumerate(lines):
        match = re.match(r"(#{1,6}) (.+)", line)
        if not match:
            continue
        if start is not None:
            return "\n".join(lines[start:no])
        if slug(match.group(2)) == anchor:
            start = no + 1
    return "\n".join(lines[start:]) if start is not None else ""


# ---------------------------------------------------------------- loading


def load_toml(path: pathlib.Path) -> dict[str, Any]:
    """Read a TOML file."""
    with path.open("rb") as handle:
        return tomllib.load(handle)


def read_gaps(path: pathlib.Path) -> dict[str, str]:
    """Read `name<TAB>reason` lines."""
    gaps = {}
    if not path.is_file():
        return gaps
    for line in path.read_text(encoding="utf-8").split("\n"):
        if line.strip():
            name, _, reason = line.partition("\t")
            gaps[name] = reason
    return gaps


def spec_citations(root: pathlib.Path) -> Iterator[tuple[str, str, str, str]]:
    """Yield (file, source, work, read) for each spec citation that has a `work:` key."""
    for path in sorted((root / "spec").glob("*.yaml")):
        block = {}
        for line in [*path.read_text(encoding="utf-8").split("\n"), "- end"]:
            item = re.match(r"\s*- (?:source|end)", line)
            if item and block:
                if "work" in block:
                    yield path.name, block.get("source", ""), block["work"], block.get("read", "")
                block = {}
            kv = re.match(r"\s*(?:- )?(source|locator|read|work): (.*)$", line)
            if kv:
                block[kv.group(1)] = kv.group(2).strip().strip('"')


def has_locator(ref: Entry) -> bool:
    """Say whether a ref has a real locator."""
    return str(ref.get("locator", "")).strip() not in ("", "missing")


def counts_as_source(ref: Entry) -> bool:
    """Say whether a ref counts as a read source."""
    return (
        ref.get("role") != "see-also" and ref.get("read") in ("direct", "via") and has_locator(ref)
    )


def is_complete(
    name: str,
    funcs: Funcs,
    root: pathlib.Path,
    memo: dict[str, bool] | None = None,
    stack: tuple[str, ...] = (),
) -> bool:
    """Say whether a function is complete."""
    memo = {} if memo is None else memo
    if name in memo:
        return memo[name]
    entry = funcs.get(name)
    result = False
    if entry is not None and name not in stack:
        kind = entry.get("kind")
        if kind == "same-as":
            target = entry.get("of")
            result = target in funcs and is_complete(target, funcs, root, memo, (*stack, name))
        elif kind in ("definition", "derived"):
            text = method_section(root, entry)
            result = bool(text) and (kind == "definition" or DERIVATION_MARK in text)
        else:
            result = any(counts_as_source(ref) for ref in entry.get("refs", []))
    memo[name] = result
    return result


def method_section(root: pathlib.Path, entry: Entry) -> str:
    """Return the method section text of an entry, or an empty string."""
    target = entry.get("method", "")
    path, _, anchor = target.partition("#")
    full = root / path
    if not path or not full.is_file() or anchor not in headings(full):
        return ""
    return section_text(full, anchor)


# ---------------------------------------------------------------- check


def check_work_fields(works: Funcs) -> list[str]:
    """Check the fields of each work."""
    errors = []
    for key, work in sorted(works.items()):
        if work.get("kind") not in WORK_KINDS:
            errors.append(f"work {key}: kind must be one of {sorted(WORK_KINDS)}")
        errors += [
            f"work {key}: missing `{f}`" for f in ("authors", "title", "checked") if not work.get(f)
        ]
    return errors


def check_ref(name: str, ref: Entry, works: Funcs) -> list[str]:
    """Check one ref of a function entry."""
    errors = []
    work = ref.get("work")
    if work not in works:
        errors.append(f"{name}: ref names work `{work}`, which is not in works.toml")
    if ref.get("read") not in READS:
        errors.append(f"{name}: ref to `{work}` needs read = direct, via or none")
    if ref.get("role") not in ROLES:
        errors.append(f"{name}: ref to `{work}` needs a role from {sorted(ROLES)}")
    if ref.get("read") == "via" and ref.get("via") not in works:
        errors.append(
            f"{name}: ref to `{work}` has read = via; write `via` = the key "
            f"of the work that was read"
        )
    if ref.get("read") in ("direct", "via") and not has_locator(ref):
        errors.append(
            f"{name}: ref to `{work}` is read but has no locator; write the locator that was read"
        )
    return errors


def check_entry(name: str, entry: Entry, ctx: tuple[Any, ...]) -> list[str]:
    """Errors of one functions.toml entry; ctx = (root, works, funcs, gaps, public, memo)."""
    root, works, funcs, gaps, public, memo = ctx
    kind = entry.get("kind")
    if kind not in KINDS:
        return [f"{name}: kind `{kind}` is not one of {sorted(KINDS)}"]
    errors = []
    if kind == "same-as":
        if entry.get("of") not in public:
            errors.append(f"{name}: same-as needs `of` = the name of a public function")
        if entry.get("refs"):
            errors.append(f"{name}: a same-as entry has no refs; remove them")
    elif not method_section(root, entry):
        errors.append(
            f"{name}: `method` must be docs/methods/<module>.md#<heading> with that heading present"
        )
    for ref in entry.get("refs", []):
        errors += check_ref(name, ref, works)
    complete = is_complete(name, funcs, root, memo)
    if complete and name in gaps:
        errors.append(f"{name}: complete; remove it from docs/missing-citations.txt")
    if not complete and name not in gaps:
        errors.append(
            f"{name}: not complete; add `{name}<TAB>reason` to docs/missing-citations.txt"
        )
    return errors


def check_gaps(gaps: dict[str, str], first: dict[str, str], public: dict[str, str]) -> list[str]:
    """Check the gap list against first-gaps.txt and src/."""
    errors = []
    for name in sorted(gaps):
        if name not in public:
            errors.append(f"{name}: gap line names a function that is not in src/")
        if name not in first:
            errors.append(
                f"{name}: gap name is not in docs/bibliography/first-gaps.txt; "
                f"that list only gets shorter"
            )
    errors += [
        f"{n}: first-gaps.txt names a function that is not in src/"
        for n in sorted(first)
        if n not in public
    ]
    return errors


def check_specs(root: pathlib.Path, works: Funcs, funcs: Funcs) -> list[str]:
    """Check the `work:` keys of the spec citations."""
    errors = []
    for fname, source, work, read in spec_citations(root):
        if work not in works:
            errors.append(
                f"spec/{fname}: citation `{source[:40]}` names work `{work}` "
                f"which is not in works.toml"
            )
            continue
        best = read_state(work, funcs)
        if RANK.get(read, 0) > RANK[best]:
            errors.append(
                f"spec/{fname}: citation of `{work}` says read: {read}; the register "
                f"says at most {best}"
            )
    return errors


def check(root: pathlib.Path) -> list[str]:
    """Return every problem of the register."""
    works = load_toml(root / "docs/bibliography/works.toml")
    funcs = load_toml(root / "docs/bibliography/functions.toml")
    gaps = read_gaps(root / "docs/missing-citations.txt")
    first = read_gaps(root / "docs/bibliography/first-gaps.txt")
    public = public_functions(root)
    errors = [
        f"{n}: public function with no entry and not in the gap list; "
        f'add ["{n}"] to docs/bibliography/functions.toml or a line to '
        f"docs/missing-citations.txt"
        for n in sorted(public)
        if n not in funcs and n not in gaps
    ]
    errors += check_work_fields(works)
    ctx = (root, works, funcs, gaps, public, {})
    for name, entry in sorted(funcs.items()):
        if name.endswith("::*"):
            continue
        if name not in public:
            errors.append(f"{name}: no such public function in src/; remove its entry")
            continue
        errors += check_entry(name, entry, ctx)
    errors += check_gaps(gaps, first, public)
    errors += check_specs(root, works, funcs)
    errors += check_written(root, works, funcs, gaps, public)
    return errors


def check_written(
    root: pathlib.Path, works: Funcs, funcs: Funcs, gaps: dict[str, str], public: dict[str, str]
) -> list[str]:
    """Check that each written file equals what `--write` gives."""
    errors = []
    for path, text in generate(root, works, funcs, gaps, public).items():
        full = root / path
        current = full.read_text(encoding="utf-8") if full.is_file() else None
        if current != text:
            errors.append(
                f"{path}: differs from what `python3 -I tools/bibliography.py "
                f"--write` gives; run it and commit the result"
            )
    return errors


# ---------------------------------------------------------------- generation


def people(work: Entry) -> str:
    """Join the authors."""
    return "; ".join(work["authors"])


def read_state(key: str, funcs: Funcs) -> str:
    """Return the best read state of a work in the register."""
    best = max(
        (
            RANK[r["read"]]
            for e in funcs.values()
            for r in e.get("refs", [])
            if r.get("work") == key and r.get("read") in RANK
        ),
        default=0,
    )
    return next(k for k, v in RANK.items() if v == best)


def bib(works: Funcs) -> str:
    """Make the BibTeX text."""
    out = []
    kinds = {
        "paper": "article",
        "book": "book",
        "web": "misc",
        "report": "techreport",
        "standard": "misc",
        "dataset": "misc",
        "code": "misc",
    }
    for key in sorted(works):
        work = works[key]
        out.append(f"@{kinds[work['kind']]}{{{key},")
        out.append("  author = {" + " and ".join(work["authors"]) + "},")
        out.append("  title = {" + work["title"] + "},")
        for field, bibkey in (
            ("year", "year"),
            ("container", "journal"),
            ("volume", "volume"),
            ("issue", "number"),
            ("pages", "pages"),
            ("publisher", "publisher"),
            ("edition", "edition"),
            ("doi", "doi"),
            ("url", "url"),
        ):
            if field in work:
                out.append(f"  {bibkey} = {{{work[field]}}},")
        out.append("}")
        out.append("")
    return "\n".join(out)


def describe(work: Entry) -> str:
    """Describe a work in one line."""
    parts = [people(work)]
    if "year" in work:
        parts.append(f"({work['year']})")
    parts.append(work["title"] + ".")
    where = [
        str(work[field])
        for field in ("container", "volume", "issue", "pages", "publisher", "edition")
        if field in work
    ]
    if where:
        parts.append(", ".join(where) + ".")
    if "doi" in work:
        parts.append(f"DOI {work['doi']}.")
    elif "url" in work:
        parts.append(work["url"])
    return " ".join(parts)


def bibliography_page(works: Funcs, funcs: Funcs) -> str:
    """Make the bibliography page."""
    out = [
        "# Bibliography",
        "",
        (
            "Generated by `tools/bibliography.py --write`; do not edit by hand. Each work is "
            "listed with the functions that use it and with what the authors of this library "
            "read. A published formula is not the same as a read source: `read` says which."
        ),
        "",
    ]
    for key in sorted(works):
        work = works[key]
        users = sorted(
            n for n, e in funcs.items() for r in e.get("refs", []) if r.get("work") == key
        )
        out.append(f"## {key}")
        out.append("")
        out.append(describe(work))
        out.append("")
        out.append(f"- Publication data checked: {work['checked']}")
        out.append(f"- Read state in this library: {READ_WORDS[read_state(key, funcs)]}")
        out.append("- Used by: " + (", ".join(f"`{u}`" for u in sorted(set(users))) or "none yet"))
        out.append("")
    return "\n".join(out)


def ref_line(ref: Entry, works: Funcs) -> str:
    """Write one ref as plain text."""
    work = works.get(ref["work"], {})
    label = work.get("title", ref["work"])
    note = READ_WORDS.get(ref.get("read"), "") + (
        f" ({ref.get('via')})" if ref.get("read") == "via" else ""
    )
    loc = ref.get("locator", "missing")
    return f"{label}, `{loc}` ({ref.get('role')}; {note})"


def status_words(
    name: str, funcs: Funcs, gaps: dict[str, str], root: pathlib.Path, memo: dict[str, bool]
) -> str:
    """Say complete, or the gap reason."""
    if is_complete(name, funcs, root, memo):
        return "complete"
    reason = gaps.get(name, "see docs/missing-citations.txt")
    return "gap: " + re.sub(r"\b[a-z]+(?:_[a-z0-9]+)+\b", lambda m: f"`{m.group(0)}`", reason)


def source_lines(  # noqa: PLR0913, PLR0917
    name: str,
    entry: Entry,
    works: Funcs,
    funcs: Funcs,
    gaps: dict[str, str],
    root: pathlib.Path,
    memo: dict[str, bool],
) -> list[str]:
    """Plain-text lines (no markup that rustdoc could read as a link)."""
    lines = []
    if entry["kind"] == "same-as":
        lines.append(f"Same method as `{entry['of']}`; see its sources.")
    else:
        lines.append(f"Method: `{entry['method']}`")
        lines.extend(ref_line(ref, works) for ref in entry.get("refs", []))
        if not entry.get("refs"):
            lines.append("No published source is cited; see the method section.")
    lines.append("Status: " + status_words(name, funcs, gaps, root, memo))
    return lines


def rustdoc_block(lines: list[str], indent: str) -> list[str]:
    """Make the rustdoc lines of the `# References` part."""
    out = [f"{indent}///", f"{indent}/// # References", f"{indent}///"]
    out += [f"{indent}/// - {line}" for line in lines]
    return out


def splice_references(lines: list[str], index: int, block_lines: list[str]) -> None:
    """Replace the `# References` part of the doc block above the fn at `index`."""
    indent = lines[index][: len(lines[index]) - len(lines[index].lstrip(" "))]
    end = index
    while end > 0 and lines[end - 1].lstrip().startswith("#["):
        end -= 1
    begin = end
    while begin > 0 and lines[begin - 1].lstrip().startswith("///"):
        begin -= 1
    block = lines[begin:end]
    for no, text in enumerate(block):
        if text.strip() == "/// # References":
            cut = no - 1 if no and block[no - 1].strip() == "///" else no
            block = block[:cut]
            break
    if block:
        lines[begin:end] = block + rustdoc_block(block_lines, indent)


def rewrite_rust(  # noqa: PLR0913, PLR0917
    root: pathlib.Path,
    public: dict[str, str],
    funcs: Funcs,
    works: Funcs,
    gaps: dict[str, str],
    memo: dict[str, bool],
) -> dict[str, str]:
    """Return {path: text} for src files with their `# References` parts."""
    by_module = {}
    for name, module in public.items():
        if name in funcs and not name.endswith("::*"):
            by_module.setdefault(module, []).append(name)
    result = {}
    for module, names in by_module.items():
        lines = (root / "src" / f"{module}.rs").read_text(encoding="utf-8").split("\n")
        for name in names:
            owner = name.split("::")[0] if "::" in name else None
            index = locate(lines, name.split("::")[-1], owner)
            if index is not None:
                splice_references(
                    lines, index, source_lines(name, funcs[name], works, funcs, gaps, root, memo)
                )
        result[f"src/{module}.rs"] = "\n".join(lines)
    return result


def locate(lines: list[str], short: str, owner: str | None) -> int | None:
    """Find the line of a function in a source file."""
    in_owner = owner is None
    for no, line in enumerate(lines):
        if line.startswith("#[cfg(test)]"):
            break
        if owner and line.startswith("impl"):
            in_owner = (
                re.match(rf"impl(?:<[^>]*>)?\s+{owner}\b", line) is not None and " for " not in line
            )
        if owner is None and re.match(rf"pub (?:const )?fn {short}\b", line):
            return no
        if owner and in_owner and re.match(rf"    pub (?:const )?fn {short}\b", line):
            return no
    return None


def rewrite_functions_page(
    root: pathlib.Path, funcs: Funcs, works: Funcs, gaps: dict[str, str], memo: dict[str, bool]
) -> dict[str, str]:
    """Add the Sources line to docs/pages/functions.md."""
    path = root / "docs/pages/functions.md"
    if not path.is_file():
        return {}
    text = path.read_text(encoding="utf-8")
    parts = re.split(r"(?m)^(### .+)$", text)
    out = [parts[0]]
    for head, raw in zip(parts[1::2], parts[2::2], strict=False):
        name = head[4:].strip()
        entry = funcs.get(name)
        body = re.sub(r"\*\*Sources:\*\*[^\n]*\n\n?", "", raw)
        if entry is not None and re.search(r"(?m)^\*\*Method:\*\*", body):
            line = "**Sources:** " + sources_sentence(name, entry, works, funcs, gaps, root, memo)
            body = re.sub(
                r"(?m)^(\*\*Method:\*\*[^\n]*\n)",
                lambda m, text=line: m.group(1) + "\n" + text + "\n",
                body,
                count=1,
            )
            body = body.replace("\n\n\n", "\n\n")
        out += [head, body]
    return {"docs/pages/functions.md": "".join(out)}


def sources_sentence(  # noqa: PLR0913, PLR0917
    name: str,
    entry: Entry,
    works: Funcs,
    funcs: Funcs,
    gaps: dict[str, str],
    root: pathlib.Path,
    memo: dict[str, bool],
) -> str:
    """Write the Sources sentence of the functions page."""
    if entry["kind"] == "same-as":
        return (
            f"the same method as [`{entry['of']}`](#{entry['of']}). Status: "
            + status_words(name, funcs, gaps, root, memo)
            + "."
        )
    refs = (
        "; ".join(ref_line(r, works) for r in entry.get("refs", [])) or "no published source cited"
    )
    mpath, _, anchor = entry["method"].partition("#")
    return (
        f"{refs}. Method notes: [{mpath}]"
        f"(../methods/{pathlib.Path(mpath).name}#{anchor}). "
        f"Status: " + status_words(name, funcs, gaps, root, memo) + "."
    )


def readme_text(
    root: pathlib.Path, funcs: Funcs, public: dict[str, str], memo: dict[str, bool]
) -> str:
    """Write the README with the one count line."""
    path = root / "README.md"
    text = path.read_text(encoding="utf-8")
    total = len(public)
    done = sum(1 for n in public if n in funcs and is_complete(n, funcs, root, memo))
    line = (
        f"Sources: {done} of {total} public functions show a complete source and method; "
        f"the others are listed with a reason in "
        f"[docs/missing-citations.txt](docs/missing-citations.txt). "
        f"See the [bibliography](docs/pages/bibliography.md)."
    )
    block = f"{README_BEGIN}\n{line}\n{README_END}"
    if README_BEGIN in text:
        return re.sub(
            re.escape(README_BEGIN) + r".*?" + re.escape(README_END),
            lambda _m: block,
            text,
            flags=re.DOTALL,
        )
    return text.rstrip("\n") + "\n\n" + block + "\n"


def generate(
    root: pathlib.Path, works: Funcs, funcs: Funcs, gaps: dict[str, str], public: dict[str, str]
) -> dict[str, str]:
    """Return {path: text} for each written file."""
    memo = {}
    files = {
        "docs/bibliography/works.bib": bib(works),
        "docs/pages/bibliography.md": bibliography_page(works, funcs),
        "README.md": readme_text(root, funcs, gaps, public, memo),
    }
    files.update(rewrite_rust(root, public, funcs, works, gaps, memo))
    files.update(rewrite_functions_page(root, funcs, works, gaps, memo))
    return files


def write(root: pathlib.Path) -> None:
    """Write each generated file."""
    works = load_toml(root / "docs/bibliography/works.toml")
    funcs = load_toml(root / "docs/bibliography/functions.toml")
    gaps = read_gaps(root / "docs/missing-citations.txt")
    public = public_functions(root)
    for path, text in generate(root, works, funcs, gaps, public).items():
        full = root / path
        full.parent.mkdir(parents=True, exist_ok=True)
        if not full.is_file() or full.read_text(encoding="utf-8") != text:
            full.write_text(text, encoding="utf-8")


def main(argv: list[str]) -> int:
    """Run the command line."""
    parser = argparse.ArgumentParser(description=(__doc__ or "").split("\n")[0])
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--root", type=pathlib.Path, default=DEFAULT_ROOT)
    args = parser.parse_args(argv)
    root = args.root.resolve()
    if args.write:
        write(root)
    if args.check or not args.write:
        errors = check(root)
        for error in errors:
            print(f"bibliography: {error}", file=sys.stderr)
        if errors:
            print(f"bibliography: {len(errors)} problem(s)", file=sys.stderr)
            return 1
        print("bibliography: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
