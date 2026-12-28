"""Write the Kotlin layer over the Java package and the function table of the Kotlin page.

Run without an argument to write the files. Run with --check to find a difference.
The tool uses the Python standard library only.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA_FILE = ROOT / "java/src/main/java/com/ricemath/orthopoly/Orthopoly.java"
OUT_DIR = ROOT / "kotlin/src/main/kotlin/com/ricemath/orthopoly/kotlin"
PAGE = ROOT / "kotlin/README.md"
FUNCTIONS_MD = ROOT / "docs/pages/functions.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
HEADER = (
    "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java package.\n"
    "// Run: python3 tools/gen_kotlin.py\n"
    "// A change of this file is an error of kotlin/gate.sh.\n"
)
PACKAGE = "com.ricemath.orthopoly.kotlin"
KEYWORDS = {
    "as", "break", "class", "continue", "do", "else", "false", "for", "fun", "if", "in",
    "interface", "is", "null", "object", "package", "return", "super", "this", "throw",
    "true", "try", "typealias", "typeof", "val", "var", "when", "while",
}
TYPES = {
    "long": "Long", "int": "Int", "double": "Double", "float": "Float", "boolean": "Boolean",
    "String": "String", "double[]": "DoubleArray", "float[]": "FloatArray",
    "double[][]": "Array<DoubleArray>", "float[][]": "Array<FloatArray>", "void": "Unit",
}
TOP_ALIASES = {
    "Family": "Family", "Measured": "Measured", "Propagated": "Propagated",
    "PropagatedPair": "PropagatedPair", "ErrorKind": "ErrorKind",
    "OrthopolyException": "OrthopolyException", "Warning": "Propagated.Warning",
}
METHOD_RE = re.compile(
    r"/\*\*((?:(?!\*/).)*)\*/\s*public static (\S+) (\w+)\((.*?)\)\s*\{", re.DOTALL
)
RECORD_RE = re.compile(r"public (?:record|enum) (\w+)[ (]")


@dataclass
class Method:
    """One public static method of the Java class."""

    ret: str
    name: str
    params: list[tuple[str, str]]
    doc: list[str]
    param_doc: dict[str, str] = field(default_factory=dict)
    return_doc: str = ""


def kotlin_type(java: str, name: str) -> str:
    """Return the Kotlin type of a Java type; an array named corr can be null."""
    base = TYPES.get(java, java.replace("Orthopoly.", ""))
    return base + "?" if name == "corr" else base


def kotlin_name(name: str) -> str:
    """Return a parameter name that is legal in Kotlin."""
    return f"`{name}`" if name in KEYWORDS else name


def clean_doc(raw: str) -> list[str]:
    """Return the lines of a Javadoc comment as KDoc lines."""
    lines = []
    for line in raw.splitlines():
        text = re.sub(r"^\s*\*? ?", "", line).rstrip()
        text = re.sub(r"\{@(?:code|link)\s+([^}]*)\}", r"`\1`", text)
        lines.append(text.replace("*/", "* /"))
    while lines and not lines[0]:
        lines.pop(0)
    while lines and not lines[-1]:
        lines.pop()
    return lines


def doc_parts(lines: list[str]) -> tuple[dict[str, str], str]:
    """Return the parameter texts and the result text of a KDoc."""
    params: dict[str, str] = {}
    result = ""
    for line in lines:
        m = re.match(r"@param (\w+) (.*)", line)
        if m:
            params[m.group(1)] = m.group(2)
        elif line.startswith("@return "):
            result = line[len("@return "):]
    return params, result


def parse_java(text: str) -> list[Method]:
    """Return the public static methods of the Java source, in file order."""
    methods = []
    for m in METHOD_RE.finditer(text):
        params = []
        for part in m.group(4).replace("\n", " ").split(","):
            if part.strip():
                jtype, pname = part.split()
                params.append((jtype, pname))
        lines = clean_doc(m.group(1))
        pdoc, rdoc = doc_parts(lines)
        methods.append(Method(m.group(2), m.group(3), params, lines, pdoc, rdoc))
    return methods


def signature(method: Method) -> str:
    """Return the Kotlin signature line of a wrapper function."""
    is_double = not any("float" in p[0] or "Measured" in p[0] for p in method.params)
    parts = []
    for jtype, pname in method.params:
        item = f"{kotlin_name(pname)}: {kotlin_type(jtype, pname)}"
        if pname == "corr":
            item += " = null"
        elif is_double and pname in {"a", "b"} and jtype == "double":
            item += " = 0.0"
        parts.append(item)
    ret = kotlin_type(method.ret, "")
    return f"fun {method.name}({', '.join(parts)}): {ret}"


def wrapper_function(method: Method) -> str:
    """Return the Kotlin text of one wrapper function."""
    out = ["    /**"]
    out += [f"     * {line}".rstrip() for line in method.doc]
    out.extend(("     */", "    @JvmStatic"))
    args = ", ".join(kotlin_name(p[1]) for p in method.params)
    out.extend((f"    {signature(method)} =", f"        J.{method.name}({args})"))
    return "\n".join(out)


def orthopoly_file(methods: list[Method]) -> str:
    """Return the text of Orthopoly.kt."""
    body = "\n\n".join(wrapper_function(m) for m in methods)
    return (
        f"{HEADER}\npackage {PACKAGE}\n\n"
        "import com.ricemath.orthopoly.Orthopoly as J\n\n"
        "/**\n * The functions of the library for Kotlin. Each function calls the Java method\n"
        " * of the same name. This object does no calculation and makes no native call.\n */\n"
        f"object Orthopoly {{\n{body}\n}}\n"
    )


def types_file(java_text: str) -> str:
    """Return the text of Types.kt: names of the Java types in the Kotlin package."""
    lines = [HEADER, f"package {PACKAGE}\n"]
    for alias, target in TOP_ALIASES.items():
        lines.extend((
            f"/** The Java type {target}. */",
            f"typealias {alias} = com.ricemath.orthopoly.{target}\n",
        ))
    for name in RECORD_RE.findall(java_text):
        lines.extend((
            f"/** The result type {name}; read its fields by name. */",
            f"typealias {name} = com.ricemath.orthopoly.Orthopoly.{name}\n",
        ))
    return "\n".join(lines)


def snake(name: str) -> str:
    """Return the C name that matches a camel case name."""
    return re.sub(r"([A-Z])", lambda m: "_" + m.group(1).lower(), name)


def c_name(method: Method) -> str:
    """Return the C function that the Java overload calls."""
    base = method.name
    single = base.endswith("F32") or any("float" in p[0] for p in method.params)
    base = base.removesuffix("F32")
    if any(p[0] == "Measured" for p in method.params):
        return snake(base) + "_u"
    return snake(base) + ("_f32" if single else "")


def with_unit(text: str) -> str:
    """Return a description with its unit."""
    if "radian" in text or "unit" in text:
        return text
    return f"{text} (no unit)"


def table_rows(methods: list[Method]) -> list[str]:
    """Return one table line for each Kotlin function name."""
    groups: dict[str, list[Method]] = {}
    for m in methods:
        groups.setdefault(m.name, []).append(m)
    rows = []
    for name, group in groups.items():
        first = group[0]
        inputs = "; ".join(
            f"`{p[1]}`: {with_unit(first.param_doc.get(p[1], 'the input'))}"
            for p in first.params
        ) or "none"
        result = with_unit(first.return_doc or "none")
        forms = ", ".join(f"`{c}`" for c in dict.fromkeys(c_name(m) for m in group))
        cell = f"| `{name}` | {inputs} | {result} | {forms} |"
        rows.append(cell.replace("\n", " "))
    return rows


def md_sections(text: str) -> dict[str, str]:
    """Return the plain words paragraph of each section of functions.md."""
    out: dict[str, str] = {}
    pattern = r"^### (.+?)\n(.*?)(?=^#{1,3} |\Z)"
    for m in re.finditer(pattern, text, re.MULTILINE | re.DOTALL):
        p = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", m.group(2), re.DOTALL)
        if p:
            out[m.group(1).strip().strip("`")] = " ".join(p.group(1).split())
    return out


def norm(name: str) -> str:
    """Return a name with no case and no punctuation."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def function_sections(methods: list[Method]) -> tuple[list[str], list[str]]:
    """Return the page sections and the names of functions.md that have no section."""
    paragraphs = md_sections(FUNCTIONS_MD.read_text(encoding="utf-8"))
    first: dict[str, Method] = {}
    for m in methods:
        first.setdefault(norm(m.name), m)
    sections, absent = [], []
    for name, words in paragraphs.items():
        m = first.get(norm(name))
        if m is None:
            absent.append(name)
            continue
        sections.append(
            f"### {m.name}\n\n**In plain words:** {words}\n\n`{signature(m)}`\n\n"
            f"**Result:** {m.return_doc or 'none'}\n"
        )
    return sections, absent


def page_region(methods: list[Method]) -> str:
    """Return the text between the markers of the page."""
    sections, absent = function_sections(methods)
    head = (
        "## Functions\n\nEach function is a method of `Orthopoly`. A function has the form for "
        "`Double` and the form for `Float`. A function with a standard deviation takes `Measured` "
        "inputs, and a function that ends in `Propagate` takes arrays. The C functions of each "
        "line are in the last column.\n\n"
        "| Function | Inputs, with unit | Result, with unit | C functions |\n"
        "| --- | --- | --- | --- |\n"
    )
    table = "\n".join(table_rows(methods))
    note = (
        "\n\nThe `Measured` and `Propagate` forms of a function have the same name as the plain "
        "function. The sections below give the plain words of each function.\n\n"
    )
    absent_line = "Not in this language: " + ", ".join(absent) + "\n" if absent else ""
    return f"{head}{table}{note}" + "\n".join(sections) + f"\n{absent_line}"


def render_page(page_text: str, methods: list[Method]) -> str:
    """Return the page with a new text between the two markers."""
    start = page_text.find(BEGIN)
    stop = page_text.find(END)
    if start < 0 or stop < start:
        message = "kotlin/README.md: the markers of the function table are missing"
        raise SystemExit(message)
    region = page_region(methods)
    return page_text[: start + len(BEGIN)] + "\n\n" + region + "\n" + page_text[stop:]


def outputs() -> dict[Path, str]:
    """Return each file that the tool writes, with its text."""
    java_text = JAVA_FILE.read_text(encoding="utf-8")
    methods = parse_java(java_text)
    files = {
        OUT_DIR / "Orthopoly.kt": orthopoly_file(methods),
        OUT_DIR / "Types.kt": types_file(java_text),
    }
    page_text = PAGE.read_text(encoding="utf-8")
    files[PAGE] = render_page(page_text, methods)
    return files


def main() -> int:
    """Write the files, or with --check find a difference."""
    files = outputs()
    check = "--check" in sys.argv
    bad = []
    for path, text in files.items():
        old = path.read_text(encoding="utf-8") if path.exists() else None
        if old == text:
            continue
        if check:
            bad.append(str(path.relative_to(ROOT)))
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    if bad:
        print("gen_kotlin: generated text differs: " + ", ".join(bad))
        print("gen_kotlin: run python3 tools/gen_kotlin.py")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
