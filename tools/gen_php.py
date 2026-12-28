"""Generate the PHP package files from the C headers (standard library only).

Usage: python3 -I tools/gen_php.py [--check]
The generator writes php/src/declarations.h, php/src/Specs.php, php/src/Orthopoly.php and
php/src/Results.php, and the function table of php/README.md between two marker comments.
With --check it writes nothing and fails when a file differs.
"""

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = [
    "capi/include/ricemath_orthopoly.h",
    "capi/include/ricemath_orthopoly_uncertain.h",
    "capi/include/ricemath_orthopoly_measured.h",
]
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
PREFIX = "rm_orthopoly_"
HEAD = "<?php\n// DO NOT EDIT: made by tools/gen_php.py from the C headers.\ndeclare(strict_types=1);\n\n"
SIZES = {"size_t", "ptrdiff_t", "int32_t", "uint32_t"}
ARRAY_ALWAYS = {"nodes", "weights", "work", "coeffs"}
ARRAY_IF_LEN = {"out", "alpha", "beta"}
UNITS = {
    "n": "the order, 0 or more (no unit)",
    "x": "the point (no unit)",
    "theta": "the angle (radian)",
    "phi": "the angle (radian)",
    "rho": "the radius, 0 to 1 (no unit)",
    "len": "the number of values, 1 or more (no unit)",
    "alpha": "the parameter alpha (no unit)",
    "beta": "the parameter beta (no unit)",
    "lambda": "the parameter lambda (no unit)",
    "family": "the family code (no unit)",
    "a": "the first family parameter (no unit)",
    "b": "the second family parameter (no unit)",
}


FIXED = """/** A number with its standard deviation. */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev = 0.0)
    {
    }
}

/** A result with a standard deviation and a note. */
final readonly class MeasuredResult
{
    public function __construct(public float $value, public float $stdDev, public int $note)
    {
    }

    /** Return the kind of the note: 0 none, 1 near a limit, 2 unavailable. */
    public function noteKind(): int
    {
        return $this->note & 0xFF;
    }

    /** Return the one-based position of the input of the note, or 0. */
    public function noteInput(): int
    {
        return $this->note >> 8;
    }
}

/** A value and a derivative, each with a standard deviation. */
final readonly class MeasuredPair
{
    public function __construct(public MeasuredResult $value, public MeasuredResult $derivative)
    {
    }
}

/** The result of a propagate call. */
final readonly class Propagated
{
    /**
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<int> $note
     * @param list<float>|null $gradient
     */
    public function __construct(
        public array $value,
        public array $stdDev,
        public array $note,
        public ?array $gradient,
    ) {
    }
}
"""


@dataclass
class Param:
    """One parameter of a C function."""

    ctype: str
    ptr: bool
    const: bool
    name: str


@dataclass
class Func:
    """One C function of a header."""

    name: str
    ret: str
    params: list[Param]
    origin: str


def camel(name: str, *, lower: bool = True) -> str:
    """Return the camel case form of a snake case name."""
    words = [w for w in name.split("_") if w]
    text = "".join(w[:1].upper() + w[1:] for w in words)
    return text[:1].lower() + text[1:] if lower else text


def strip_header(text: str) -> str:
    """Return the header text without comments, preprocessor lines and the extern block."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    lines = [ln for ln in text.splitlines() if ln.strip() and not ln.lstrip().startswith("#")]
    lines = [ln for ln in lines if not ln.startswith(("extern", "}\n")) and ln.strip() != "}"]
    return "\n".join(lines)


def parse_param(text: str) -> Param:
    """Return the parameter that a C parameter text describes."""
    m = re.fullmatch(r"(const\s+)?([\w ]+?)\s*(\*?)\s*(\w+)", text.strip())
    if not m:
        message = f"gen_php: cannot read the parameter '{text}'"
        raise SystemExit(message)
    return Param(m.group(2).strip(), bool(m.group(3)), bool(m.group(1)), m.group(4))


def parse_header(rel: str) -> tuple[list[tuple[str, str]], list[Func]]:
    """Return the struct types and the functions of one header."""
    text = strip_header((ROOT / rel).read_text(encoding="utf-8"))
    types = [
        (m.group(3), m.group(0))
        for m in re.finditer(r"typedef struct (\w+)?\s*\{(.*?)\}\s*(\w+);", text, re.DOTALL)
    ]
    text = re.sub(r"typedef struct (\w+)?\s*\{(.*?)\}\s*(\w+);", "", text, flags=re.DOTALL)
    origin = "plain" if rel.endswith("orthopoly.h") else rel.split("_")[-1][:-2]
    funcs = []
    pat = r"^([\w ]+?[ *]+)(rm_orthopoly_\w+)\((.*?)\);"
    for m in re.finditer(pat, text, re.MULTILINE | re.DOTALL):
        raw = [p for p in m.group(3).split(",") if p.strip() and p.strip() != "void"]
        funcs.append(Func(m.group(2), m.group(1).strip(), [parse_param(p) for p in raw], origin))
    return types, funcs


def load() -> tuple[list[tuple[str, str]], list[Func], str]:
    """Return the types, the functions and the text of the status and family defines."""
    types: dict[str, str] = {}
    funcs: list[Func] = []
    for rel in HEADERS:
        t, f = parse_header(rel)
        for name, body in t:
            types.setdefault(name, body)
        funcs += f
    defines = (ROOT / HEADERS[0]).read_text(encoding="utf-8") + (ROOT / HEADERS[1]).read_text(
        encoding="utf-8",
    )
    return list(types.items()), funcs, defines


def length_names(fn: Func) -> set[str]:
    """Return the names of the length parameters of a plain function."""
    names = {p.name for p in fn.params}
    found = {"len", "ncoeffs", "npoints", "nwork"}
    if "nodes" in names:
        found.add("n")
    if fn.name.startswith((PREFIX + "stieltjes", PREFIX + "lanczos")):
        found.add("m")
    return found & names


def bind_arrays(fn: Func, lens: set[str]) -> dict[str, str]:
    """Map each input array to the length parameter that follows it."""
    bound = {}
    for i, p in enumerate(fn.params):
        if p.ptr and p.const:
            bound[p.name] = next(q.name for q in fn.params[i + 1 :] if q.name in lens)
    return bound


def scalar_role(p: Param, lens: set[str], bound: dict[str, str], names: set[str]) -> list[str]:
    """Return the role of a parameter that is not a pointer."""
    if p.name not in lens:
        return ["in", p.ctype, p.name]
    if p.name in bound.values():
        return ["clen", p.name, p.name]
    if p.name == "nwork":
        return ["clen", p.name, "sqp1:ncoeffs"]
    if p.name == "len" and "lmax" in names:
        return ["clen", p.name, "tri:lmax"]
    return ["ulen", p.name]


def array_length(fn: Func, name: str, free: list[str]) -> str:
    """Return the length expression of an output array."""
    names = {p.name for p in fn.params}
    if name in {"nodes", "weights"}:
        return "n"
    if name == "work":
        if "nwork" in names:
            return "nwork"
        return "2*n" if fn.name.startswith((PREFIX + "stieltjes", PREFIX + "lanczos")) else "n"
    return "ncoeffs" if name == "coeffs" else free[0]


def pointer_role(fn: Func, p: Param, free: list[str]) -> list[str]:
    """Return the role of a non-constant pointer parameter."""
    if p.name == "detail":
        return ["detail"]
    if p.name in ARRAY_ALWAYS or (p.name in ARRAY_IF_LEN and free):
        expr = array_length(fn, p.name, free)
        return ["work", p.ctype, expr] if p.name == "work" else ["arrout", p.ctype, p.name, expr]
    return ["out", p.ctype, p.name]


def plain_roles(fn: Func) -> list[list[str]]:
    """Return the roles of the parameters of a plain function."""
    lens = length_names(fn)
    bound = bind_arrays(fn, lens)
    names = {p.name for p in fn.params}
    scalars = {p.name: scalar_role(p, lens, bound, names) for p in fn.params if not p.ptr}
    free = [n for n, r in scalars.items() if r[0] == "ulen" or (r[0] == "clen" and n == "len")]
    roles = []
    for p in fn.params:
        if not p.ptr:
            roles.append(scalars[p.name])
        elif p.const:
            roles.append(["arrin", p.ctype, p.name, bound[p.name]])
        else:
            roles.append(pointer_role(fn, p, free))
    return roles


def measured_roles(fn: Func) -> list[list[str]]:
    """Return the roles of the parameters of a measured function."""
    roles = []
    for p in fn.params:
        if p.name == "detail":
            roles.append(["detail"])
        elif p.ptr:
            roles.append(["mout", p.ctype])
        elif p.ctype.startswith("rm_measured"):
            roles.append(["min", p.ctype, p.name])
        else:
            roles.append(["in", p.ctype, p.name])
    return roles


def propagate_roles(fn: Func) -> list[list[str]]:
    """Return the roles of the parameters of a propagate function."""
    lead = [["in", p.ctype, p.name] for p in fn.params if not p.ptr]
    ctype = next(p.ctype for p in fn.params if p.ptr)
    count = 2 if ("with_derivative" in fn.name or "recurrence_coefficients" in fn.name) else 1
    return [*lead, ["prop", ctype, str(count)], ["detail"]]


def roles_of(fn: Func) -> list[list[str]]:
    """Return the roles of the parameters of a function."""
    if fn.origin == "uncertain" and fn.name.split("_f32")[0].endswith("_propagate"):
        return propagate_roles(fn)
    if fn.origin == "measured":
        return measured_roles(fn)
    return plain_roles(fn)


def php_type(ctype: str) -> str:
    """Return the PHP type of a C scalar type."""
    return "int" if ctype in SIZES else "float"


def result_of(fn: Func, roles: list[list[str]]) -> tuple[str, str, dict[str, str]]:
    """Return the kind of result, its PHP type and the fields of a result class."""
    if fn.ret == "const char *":
        return "string", "string", {}
    if fn.ret != "int32_t":
        return "size", "int", {}
    kinds = {r[0] for r in roles}
    if "prop" in kinds:
        return "prop", "Propagated", {}
    mout = [r for r in roles if r[0] == "mout"]
    if mout:
        return ("mpair", "MeasuredPair", {}) if "pair" in mout[0][1] else ("mone", "MeasuredResult", {})
    outs = [r for r in roles if r[0] in {"out", "arrout"}]
    types = {r[2]: ("array" if r[0] == "arrout" else php_type(r[1])) for r in outs}
    if not outs:
        return "void", "void", {}
    if len(outs) == 1:
        return "one", next(iter(types.values())), {}
    return "many", camel("_".join(types), lower=False), types


def spec_text(fn: Func) -> tuple[str, str, str, dict[str, str]]:
    """Return the PHP spec line, the kind, the PHP return type and the result fields."""
    roles = roles_of(fn)
    kind, rtype, fields = result_of(fn, roles)
    cls = rtype if kind in {"many", "mone", "mpair", "prop"} else ""
    status = "status" if fn.ret == "int32_t" else kind
    text = f"'{fn.name}' => [{lit(status)}, {lit(kind)}, {lit(cls)}, {lit(roles)}],"
    return text, kind, rtype, fields


def lit(value: object) -> str:
    """Return the PHP literal of a string, number or list."""
    if isinstance(value, list):
        return "[" + ", ".join(lit(v) for v in value) + "]"
    return f"'{value}'" if isinstance(value, str) else str(value)


def signature(fn: Func, rtype: str) -> tuple[str, str, str]:
    """Return the PHP method name, its parameter list and its argument list."""
    params: list[str] = []
    args: list[str] = []
    for r in roles_of(fn):
        if r[0] in {"in", "ulen"}:
            params.append(f"{php_type(r[1]) if r[0] == 'in' else 'int'} ${camel(r[-1])}")
        elif r[0] == "arrin":
            params.append(f"array ${camel(r[2])}")
        elif r[0] == "min":
            params.append(f"Measured ${camel(r[2])}")
        elif r[0] == "prop":
            params += ["array $value", "array $stdDev", "?array $corr = null", "bool $gradient = false"]
            args += ["$value", "$stdDev", "$corr", "$gradient"]
            continue
        else:
            continue
        args.append("$" + camel(r[2] if r[0] != "ulen" else r[1]))
    name = camel(fn.name[len(PREFIX) :])
    return name, ", ".join(params), ", ".join(args) if rtype else ""


def method_text(fn: Func, rtype: str) -> str:
    """Return the PHP source of one wrapper method."""
    name, params, args = signature(fn, rtype)
    ret = "" if rtype == "void" else "return "
    body = f"{ret}Runtime::call('{fn.name}', [{args}]);"
    return (
        f"    /** Call `{fn.name}`. */\n"
        f"    public static function {name}({params}): {rtype}\n    {{\n        {body}\n    }}\n"
    )


def defines_of(text: str, pattern: str) -> list[tuple[str, int]]:
    """Return the names and the values of the defines that match a pattern."""
    return [(m.group(1), int(m.group(2))) for m in re.finditer(pattern, text, re.MULTILINE)]


def results_text(classes: dict[str, dict[str, set[str]]], defines: str) -> str:
    """Return the PHP source of the result classes, the error kinds and the family codes."""
    status = defines_of(defines, r"^#define RM_ORTHOPOLY_((?!FAMILY_|NOTE_)[A-Z_]+) (\d+)")
    family = defines_of(defines, r"^#define RM_ORTHOPOLY_FAMILY_([A-Z_]+) (\d+)")
    out = [HEAD + "namespace RiceMath\\Orthopoly;\n\n"]
    cases = "".join(f"    case {camel(n, lower=False)} = {v};\n" for n, v in status)
    out.append(
        "/** The kind of an error. */\nenum ErrorKind: int\n{\n" + cases
        + "    case LibraryNotFound = -1;\n\n"
        "    /** Return the kind of a C status. */\n"
        "    public static function fromStatus(int $status): self\n    {\n"
        "        return self::tryFrom($status) ?? self::UnknownError;\n    }\n}\n\n",
    )
    consts = "".join(f"    public const {n} = {v};\n" for n, v in family)
    out.append("/** The family codes of the C library. */\nfinal class Family\n{\n" + consts + "}\n\n")
    for cls, fields in classes.items():
        props = ", ".join(f"public {'|'.join(sorted(t))} ${camel(f)}" for f, t in fields.items())
        out.append(f"/** A result with more than one number. */\nfinal readonly class {cls}\n{{\n")
        out.append(f"    public function __construct({props})\n    {{\n    }}\n}}\n\n")
    out.append(FIXED)
    return "".join(out).rstrip("\n") + "\n"


def build_php(funcs: list[Func], defines: str) -> tuple[str, str, str]:
    """Return the sources of Specs.php, Orthopoly.php and Results.php."""
    specs = []
    methods = []
    classes: dict[str, dict[str, set[str]]] = {}
    for fn in funcs:
        text, kind, rtype, fields = spec_text(fn)
        specs.append("    " + text)
        methods.append(method_text(fn, rtype))
        if kind == "many":
            slot = classes.setdefault(rtype, {})
            for f, t in fields.items():
                slot.setdefault(f, set()).add(t)
    spec_src = HEAD + "// Each entry: status kind, result kind, result class, parameter roles.\n"
    spec_src += "return [\n" + "\n".join(specs) + "\n];\n"
    main = HEAD + "namespace RiceMath\\Orthopoly;\n\n/** One static method for each function of the C library. */\n"
    main += "final class Orthopoly\n{\n" + "\n".join(methods) + "}\n"
    return spec_src, main, results_text(classes, defines)
