# Rule: an exact number (integer, fraction of two integers, number a standard
# defines, mathematical constant) is never rounded decimal text in the code of
# the files of tools/exact_scope.txt: write `1.0 / 3.0`, not `0.3333333333333333`.
# A decimal literal passes when its value is an integer or has a power of two as
# denominator, or when a mark covers it:
#   // cited: <source>            measured or fitted number, on its line
#   // cited-begin: <source> ... // cited-end      same, for a block of lines
#   // exact-ok: <reason>         tolerance or limit of an algorithm, on its line
#   // exact-ok-begin: <reason> ... // exact-ok-end   table of constants of rule e
# A mark with no text after the colon stops the check. Run: python3 -I tools/check_exact_numbers.py
"""Check that new numbers in the scope files are exact fractions, not rounded decimal text."""

import re
import sys
from fractions import Fraction

SCOPE = "tools/exact_scope.txt"
SUFFIX = re.compile(r"_?(?:f32|f64|[iu](?:8|16|32|64|128|size))")
MARKS = ("cited", "exact-ok")


def blank_source(text: str) -> tuple[list[str], list[str]]:
    """Return per-line code (strings and comments blanked) and per-line `//` comment text."""
    code: list[str] = []
    comments: list[str] = []
    cur: list[str] = []
    com = ""
    depth = 0
    i = 0
    n = len(text)

    def flush() -> None:
        nonlocal cur, com
        code.append("".join(cur))
        comments.append(com)
        cur = []
        com = ""

    def skip(j: int) -> None:
        # blank text[i:j], keeping line breaks
        for ch in text[i:j]:
            if ch == "\n":
                flush()
            else:
                cur.append(" ")

    while i < n:
        ch = text[i]
        two = text[i : i + 2]
        if depth:
            if two == "/*":
                depth += 1
                j = i + 2
            elif two == "*/":
                depth -= 1
                j = i + 2
            else:
                j = i + 1
            skip(j)
            i = j
        elif two == "//":
            j = text.find("\n", i)
            j = n if j < 0 else j
            com = text[i + 2 : j]
            skip(j)
            i = j
        elif two == "/*":
            depth = 1
            skip(i + 2)
            i += 2
        elif ch == "\n":
            flush()
            i += 1
        else:
            j = literal_end(text, i)
            if j > i:
                skip(j)
                i = j
            else:
                cur.append(ch)
                i += 1
    flush()
    return code, comments


def literal_end(text: str, i: int) -> int:
    """Return the end of a string, raw string or char literal that starts at i, else i."""
    ident_before = i > 0 and (text[i - 1].isalnum() or text[i - 1] == "_")
    m = re.compile(r'b?r(#*)"').match(text, i) if not ident_before else None
    if m:
        end = text.find('"' + m.group(1), m.end())
        return len(text) if end < 0 else end + 1 + len(m.group(1))
    if text[i] == '"' or (text.startswith('b"', i) and not ident_before):
        j = i + (1 if text[i] == '"' else 2)
        while j < len(text) and text[j] != '"':
            j += 2 if text[j] == "\\" else 1
        return min(j + 1, len(text))
    if text[i] == "'":
        m2 = re.compile(r"'(?:\\[^']*|[^\\'])'").match(text, i)
        return m2.end() if m2 else i
    return i


def scan_number(line: str, i: int, after_dot: bool) -> tuple[int, bool, str]:
    """Scan a number at i; return (end, is_decimal, value text)."""
    if line[i] == "0" and line[i + 1 : i + 2] in ("x", "o", "b"):
        m = re.compile(r"0[xob][0-9a-zA-Z_]*").match(line, i)
        return (m.end() if m else i + 1), False, ""
    m = re.compile(r"\d[\d_]*").match(line, i)
    j = m.end() if m else i + 1
    is_dec = False
    if not after_dot:
        frac = re.compile(r"\.\d[\d_]*").match(line, j)
        if frac:
            j = frac.end()
            is_dec = True
        exp = re.compile(r"[eE][+-]?\d[\d_]*").match(line, j)
        if exp:
            j = exp.end()
            is_dec = True
    suf = SUFFIX.match(line, j)
    if suf:
        j = suf.end()
        is_dec = is_dec or "f" in suf.group(0)
    value = re.sub(r"_|[fiu]\d+$|[iu]size$", "", line[i:j])
    value = re.sub(r"_?(?:f32|f64)$", "", value)
    return j, is_dec, value


def decimals(line: str) -> list[str]:
    """Return the decimal literals of one blanked code line."""
    found: list[str] = []
    i = 0
    while i < len(line):
        ch = line[i]
        if ch.isalpha() or ch == "_":
            i = re.compile(r"\w+").match(line, i).end()
        elif ch.isdigit():
            after_dot = i > 0 and line[i - 1] == "." and line[i - 2 : i] != ".."
            end, is_dec, _ = scan_number(line, i, after_dot)
            if is_dec:
                found.append(line[i:end])
            i = end
        else:
            i += 1
    return found


def is_exact(literal: str) -> bool:
    """Return True when the value is an integer or has a power of two as denominator."""
    text = re.sub(r"_", "", literal)
    text = re.sub(r"(?:f32|f64)$", "", text)
    den = Fraction(text).denominator
    return den & (den - 1) == 0


def mark_of(comment: str) -> tuple[str, str]:
    """Return (mark name, text) when the comment starts with a mark, else ("", "")."""
    m = re.match(r"\s*(cited-begin|cited-end|exact-ok-begin|exact-ok-end|cited|exact-ok)(:?)(.*)$", comment)
    if not m:
        return "", ""
    name, colon, rest = m.groups()
    if name.endswith("-end"):
        return name, ""
    return (name, rest.strip()) if colon else ("", "")


def check_text(name: str, text: str) -> list[str]:
    """Return the error messages for the code of a file text."""
    code, comments = blank_source(text)
    errors: list[str] = []
    blocks = {"cited": False, "exact-ok": False}
    for no, (line, comment) in enumerate(zip(code, comments), start=1):
        if line.strip() == "#[cfg(test)]":
            break
        mark, rest = mark_of(comment)
        line_ok = False
        if mark:
            base = mark.removesuffix("-begin").removesuffix("-end")
            if mark.endswith("-end"):
                blocks[base] = False
            elif not rest:
                errors.append(f"{name}:{no}: mark {mark}: has no text")
            elif mark.endswith("-begin"):
                blocks[base] = True
            else:
                line_ok = True
        for lit in decimals(line):
            if not (line_ok or any(blocks.values()) or is_exact(lit)):
                errors.append(f"{name}:{no}: literal {lit} is not exact; use a fraction or mark")
    return errors


PASS_CASES = [
    "let a = 1.0 / 3.0;",
    "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
    "0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
    "1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
    "7 + 0xFF + 0b1 + 0o7 + 1_000",
    "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
    'let s = "0.1"; // 0.1\n/* a /* 0.1 */ 0.2 */ let t = r#"0.3"#;',
    "3f64 + 2_f32 + 1_000.5",
    "fn f() {}\n#[cfg(test)]\n0.3",
    "fn f<'a>(x: &'a f64) {}",
    "let c = '\\''; let d = 'x';",
]
FAIL_CASES = [
    "0.3333333333333333",
    "0.1_f64",
    "0.1f32",
    "1e-7",
    "2.5e-3",
    "3.1_41",
    "1_000.1",
    "1.1e0",
    "0.1; // cited:",
    "0.1; // exact-ok:",
    "// cited-begin:\n0.1",
    "// cited-begin: x\n// cited-end\n0.1",
    "0.1; // note: cited: x",
]


def self_test() -> int:
    """Run the in-memory cases; return the exit code."""
    bad = 0
    for case in PASS_CASES:
        got = check_text("t.rs", case)
        if got:
            print(f"self-test: should pass: {case!r}: {got}")
            bad += 1
    for case in FAIL_CASES:
        if not check_text("t.rs", case):
            print(f"self-test: should fail: {case!r}")
            bad += 1
    msg = check_text("t.rs", "fn f() {\n let x = 0.3333333333333333;\n}")
    want = "t.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if msg != [want]:
        print(f"self-test: wrong message {msg}")
        bad += 1
    if bad:
        return 1
    print("check_exact_numbers self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or check the scope files."""
    if "--self-test" in argv:
        return self_test()
    errors: list[str] = []
    with open(SCOPE, encoding="utf-8") as handle:
        paths = [p.strip() for p in handle.read().splitlines() if p.strip()]
    for path in paths:
        try:
            with open(path, encoding="utf-8") as src:
                text = src.read()
        except OSError:
            print(f"{SCOPE}: {path} is not a file")
            return 1
        errors.extend(check_text(path, text))
    if errors:
        print("\n".join(errors))
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
