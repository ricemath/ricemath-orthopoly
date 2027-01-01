"""Write the Swift wrapper files and the function table of swift/README.md from the C headers.

Usage: python3 -I tools/gen_swift.py [--check]
Standard library only. With --check, a file that differs is an error and nothing is written.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
INC = ROOT / "capi/include"
HEADERS = [
    ("plain", "ricemath_orthopoly.h"),
    ("propagate", "ricemath_orthopoly_uncertain.h"),
    ("measured", "ricemath_orthopoly_measured.h"),
]
SRC = ROOT / "swift/Sources/RiceMathOrthopoly"
TESTS = ROOT / "swift/tests/RiceMathOrthopolyTests"
README = ROOT / "swift/README.md"
FUNCTIONS_MD = ROOT / "docs/pages/functions.md"
BANNER = "// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.\n\n"
REAL = {"double": "Double", "float": "Float"}
ENUMS = {"family": "Family", "phase": "Phase", "order": "ZernikeOrder", "norm": "ZernikeNorm"}
UNLABELLED = {"n", "m", "l", "k", "j", "lmax"}
FN_RE = re.compile(
    r"^(int32_t|size_t|const char \*)\s*(rm_orthopoly_\w+)\(([^)]*)\);", re.MULTILINE
)
PARAM_RE = re.compile(r"^(const\s+)?(\w+)\s*(\*)?\s*(\w+)$")
OUT_SCALAR = {
    "out": ("{T}", "out"),
    "derivative": ("Derivative<{T}>", "Derivative(value: value, derivative: derivative)"),
    "dtheta": ("ThetaDerivative<{T}>", "ThetaDerivative(value: value, dtheta: dtheta)"),
    "hi": ("Support<{T}>", "Support(lo: lo, hi: hi)"),
    "beta": ("RecurrencePair<{T}>", "RecurrencePair(alpha: alpha, beta: beta)"),
    "im": ("ComplexValue<{T}>", "ComplexValue(re: re, im: im)"),
    "dy": ("Gradient<{T}>", "Gradient(value: value, dx: dx, dy: dy)"),
}
OUT_ARRAY = {
    "out": ("[{T}]", "out"),
    "coeffs": ("[{T}]", "coeffs"),
    "weights": ("Rule<{T}>", "Rule(nodes: nodes, weights: weights)"),
    "beta": ("MonicPairs<{T}>", "MonicPairs(alpha: alpha, beta: beta)"),
}


@dataclass(frozen=True)
class Param:
    """One C parameter."""

    ctype: str
    name: str
    ptr: bool
    const: bool


@dataclass(frozen=True)
class CFunc:
    """One C function of a header."""

    name: str
    kind: str
    params: list[Param]


@dataclass
class Wrapper:
    """The Swift text of one wrapper and what the replay needs."""

    swift: str
    base: str
    single: bool
    kind: str
    params: list[tuple[str, str, str, str]] = field(default_factory=list)
    ret: str = ""
    lines: list[str] = field(default_factory=list)
    replay: str | None = None


def camel(name: str) -> str:
    """Return the lower camel case of a snake case name."""
    head, *rest = name.split("_")
    return head + "".join(p.capitalize() for p in rest)


def norm(name: str) -> str:
    """Compare names without case and without punctuation."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def parse_param(text: str) -> Param:
    """Parse one C parameter."""
    m = PARAM_RE.match(text.strip().replace("*", " * ").replace("  ", " ").replace("* ", "*"))
    if not m:
        msg = f"cannot parse the C parameter '{text}'"
        raise SystemExit(msg)
    return Param(m.group(2), m.group(4), bool(m.group(3)), bool(m.group(1)))


def read_headers() -> list[CFunc]:
    """Return every function of the three headers that returns a status."""
    out: list[CFunc] = []
    for kind, name in HEADERS:
        text = re.sub(r"/\*.*?\*/", "", (INC / name).read_text(encoding="utf-8"), flags=re.DOTALL)
        for ret, fname, args in FN_RE.findall(text):
            # The forms of this language come with its own task.
            if fname.endswith(("_ratio", "_i64")) and fname.rsplit("_", 1)[0] + "(" in text:
                continue
            if ret != "int32_t":
                continue
            plist = [] if args.strip() == "void" else [parse_param(a) for a in args.split(",")]
            out.append(CFunc(fname, kind, plist))
    return out


def split_name(fn: CFunc) -> tuple[str, bool]:
    """Return the base name and whether the function takes float."""
    base = fn.name.removeprefix("rm_orthopoly_")
    single = False
    for suffix in ("_f32_u", "_f32", "_u", "_propagate_f32", "_propagate"):
        if base.endswith(suffix) and (fn.kind != "plain" or suffix == "_f32"):
            single = "f32" in suffix
            base = base.removesuffix(suffix)
            break
    return base, single


def real_type(fn: CFunc, *, single: bool) -> str:
    """Return the Swift real type of a function."""
    if any(p.ctype in REAL or p.ctype.startswith("rm_measured") for p in fn.params):
        return "Float" if single else "Double"
    return "Double"


class Walker:
    """Collect the Swift signature and body of one wrapper."""

    def __init__(self, fn: CFunc, real: str) -> None:
        """Start a walk over the parameters of fn."""
        self.fn = fn
        self.real = real
        self.params: list[tuple[str, str, str, str]] = []
        self.pre: list[str] = []
        self.args: list[str] = []
        self.lens: dict[str, str] = {}
        self.inlen = ""
        self.last = ""
        self.has_detail = False
        self.result = ("Void", "")

    def add(self, label: str, name: str, swift_type: str, kind: str) -> None:
        """Add a Swift parameter."""
        self.params.append((label, name, swift_type, kind))

    def scalar(self, p: Param) -> None:
        """Handle a by-value parameter."""
        if p.ctype in REAL:
            self.add("_", p.name, self.real, "real")
            self.args.append(p.name)
        elif p.ctype.startswith("rm_measured"):
            self.add("_", p.name, f"Measured<{self.real}>", "measured")
            self.args.append(f"{p.name}.c")
        elif p.ctype == "int32_t" and p.name in ENUMS:
            kind = "family" if p.name == "family" else "enum"
            self.add("_", p.name, ENUMS[p.name], kind)
            self.args.append(f"{p.name}.rawValue")
        elif p.ctype == "ptrdiff_t":
            self.add("_", p.name, "Int", "int")
            self.args.append(p.name)
        elif p.ctype == "size_t":
            self.add("_", p.name, "Int", "int")
            self.pre.append(f'let {p.name}_ = try size({p.name}, "{p.name}")')
            self.args.append(f"{p.name}_")
            self.last = f"{p.name}_"
        else:
            msg = f"{self.fn.name}: no rule for the parameter {p}"
            raise SystemExit(msg)

    def const_group(self, ps: list[Param], i: int) -> int:
        """Handle input arrays and the length that follows them."""
        j = i
        while j < len(ps) and ps[j].ptr and ps[j].const:
            j += 1
        names = [p.name for p in ps[i:j]]
        for name in names:
            self.add("_", name, f"[{self.real}]", "array")
        first = names[0]
        for name in names[1:]:
            self.pre.append(f'try sameLength({name}.count, {first}.count, "{name}")')
        self.args += names
        self.inlen = f"{first}.count"
        if j < len(ps) and not ps[j].ptr and ps[j].ctype == "size_t":
            self.lens[ps[j].name] = self.inlen
            self.args.append(self.inlen)
            j += 1
        return j

    def length(self, p: Param) -> str:
        """Return the Swift name of a length that follows output arrays."""
        if p.name in self.lens:
            return self.lens[p.name]
        if p.name == "nwork":
            expr = f"Int(rm_orthopoly_zernike_fit_work_len({self.last}))"
        elif p.name == "n" and self.inlen:
            expr = self.inlen
        else:
            label = "count" if p.name == "len" else p.name
            lab = "_" if p.name in UNLABELLED else label
            self.add(lab, label, "Int", "count")
            expr = f"{label}_"
            self.pre.append(f'let {label}_ = try size({label}, "{label}")')
        self.lens[p.name] = expr
        self.last = expr
        return expr

    def out_group(self, ps: list[Param], i: int) -> int:
        """Handle output pointers: arrays when a length follows, otherwise scalars."""
        j = i
        while j < len(ps) and ps[j].ptr and not ps[j].const and ps[j].name != "detail":
            j += 1
        group = ps[i:j]
        names = [p.name for p in group]
        if j < len(ps) and not ps[j].ptr and ps[j].ctype == "size_t":
            self.arrays(group, self.length(ps[j]))
            self.args.append(self.lens[ps[j].name])
            return j + 1
        if names == ["work"]:
            self.arrays(group, f"2 * {self.inlen}")
            return j
        self.scalars(group)
        return j

    def arrays(self, group: list[Param], count: str) -> None:
        """Declare output arrays of the given length."""
        outs = [p.name for p in group if p.name != "work"]
        for p in group:
            self.pre.append(f"var {p.name} = [{self.real}](repeating: 0, count: {count})")
            self.args.append(f"&{p.name}")
        if outs:
            rtype, expr = OUT_ARRAY[outs[-1]]
            self.result = (rtype.format(T=self.real), expr)

    def scalars(self, group: list[Param]) -> None:
        """Declare scalar outputs."""
        names = [p.name for p in group]
        for p in group:
            self.pre.append(f"var {p.name}: {self.init(p)}")
            self.args.append(f"&{p.name}")
        ctype = group[0].ctype
        if ctype in REAL:
            rtype, expr = OUT_SCALAR[names[-1]]
            self.result = (rtype.format(T=self.real), expr)
        elif ctype in {"rm_measured_out", "rm_measured_out_f32"}:
            self.result = (f"MeasuredResult<{self.real}>", "MeasuredResult(out)")
        elif ctype.startswith("rm_measured_pair_out"):
            self.result = (f"MeasuredPair<{self.real}>", "MeasuredPair(out)")
        elif ctype == "int32_t":
            self.result = ("Bool", "out != 0")
        elif names == ["n", "m"]:
            self.result = ("ZernikeIndex", "ZernikeIndex(n: n, m: m)")
        else:
            self.result = ("Int", names[0])

    def init(self, p: Param) -> str:
        """Return the declared type and the zero value of an output."""
        if p.ctype in REAL:
            return f"{self.real} = 0"
        if p.ctype.startswith("rm_measured"):
            return f"{p.ctype} = {p.ctype}()"
        return "Int32 = 0" if p.ctype == "int32_t" else "Int = 0"

    def run(self) -> None:
        """Walk the parameters."""
        ps = self.fn.params
        i = 0
        while i < len(ps):
            p = ps[i]
            if p.name == "detail":
                self.has_detail = True
                self.args.append("&detail")
                i += 1
            elif p.ptr and p.const:
                i = self.const_group(ps, i)
            elif p.ptr:
                i = self.out_group(ps, i)
            else:
                self.scalar(p)
                i += 1


def swift_decl(params: list[tuple[str, str, str, str]]) -> str:
    """Return the Swift parameter list."""
    return ", ".join(f"{lab} {name}: {t}" if lab == "_" else f"{lab}: {t}"
                     for lab, name, t, _ in params)


def has_overload(params: list[tuple[str, str, str, str]]) -> bool:
    """Return whether a Float form can share the name by its parameter types."""
    return any(k in ("real", "measured", "array") for _, _, _, k in params)


def build_basic(fn: CFunc) -> Wrapper:
    """Make the wrapper of a plain or measured function."""
    base, single = split_name(fn)
    real = real_type(fn, single=single)
    w = Walker(fn, real)
    w.run()
    name = camel(base) + ("U" if fn.kind == "measured" else "")
    if single and not has_overload(w.params):
        name += "F32"
    rtype, expr = w.result
    body = [f"public func {name}({swift_decl(w.params)}) throws -> {rtype} {{"]
    body += [f"    {line}" for line in w.pre]
    if w.has_detail:
        body.append("    var detail = rm_orthopoly_error()")
    body.extend(
        (
            f"    let status = {fn.name}({', '.join(w.args)})",
            "    try check(status, detail)" if w.has_detail else "    try checkStatus(status)",
        )
    )
    if rtype != "Void":
        body.append(f"    return {expr}")
    body.append("}")
    wrapper = Wrapper(name, base, single, fn.kind, w.params, rtype, body)
    wrapper.replay = replay_entry(wrapper)
    return wrapper


def plain_real_count(funcs: list[CFunc], base: str) -> int:
    """Return how many real inputs the plain function of base has."""
    for fn in funcs:
        if fn.name == f"rm_orthopoly_{base}":
            return sum(1 for p in fn.params if p.ctype == "double" and not p.ptr)
    msg = f"no plain function for {base}"
    raise SystemExit(msg)


def build_propagate(fn: CFunc, funcs: list[CFunc]) -> Wrapper:
    """Make the wrapper of a propagation function."""
    base, single = split_name(fn)
    real = "Float" if single else "Double"
    head = CFunc(fn.name, fn.kind, [p for p in fn.params if p.name in {"n", "k", "family"}])
    w = Walker(head, real)
    w.run()
    n_in = plain_real_count(funcs, base)
    k_out = 2 if base.endswith("with_derivative") or base == "recurrence_coefficients" else 1
    name = camel(base) + "Propagate"
    params = [*w.params, ("values", "values", f"[{real}]", "array"),
              ("stdDevs", "stdDevs", f"[{real}]", "array"),
              ("corr", "corr", f"[{real}]? = nil", "corr")]
    args = [*w.args, "values", "stdDevs", "corrPointer", "&outValue", "&outStdDev", "&outNote",
            "&outGrad", "&detail"]
    body = [f"public func {name}({swift_decl(params)}) throws -> Propagated<{real}> {{"]
    body += [f"    {line}" for line in w.pre]
    body += [
        f'    try sameLength(values.count, {n_in}, "values")',
        f'    try sameLength(stdDevs.count, {n_in}, "stdDevs")',
        f"    if let corr, corr.count != {n_in * n_in} {{",
        '        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),',
        f"                             limit: {n_in * n_in})",
        "    }",
        f"    var outValue = [{real}](repeating: 0, count: {k_out})",
        f"    var outStdDev = [{real}](repeating: 0, count: {k_out})",
        f"    var outNote = [UInt32](repeating: 0, count: {k_out})",
        f"    var outGrad = [{real}](repeating: 0, count: {k_out * n_in})",
        "    var detail = rm_orthopoly_error()",
        "    let status = (corr ?? []).withUnsafeBufferPointer { cp in",
        "        let corrPointer = corr == nil ? nil : cp.baseAddress",
        f"        return {fn.name}({', '.join(args)})",
        "    }",
        "    try check(status, detail)",
        ("    return Propagated(values: outValue, stdDevs: outStdDev,"
         " notes: outNote.map { Note(code: $0) }, gradient: outGrad)"),
        "}",
    ]
    return Wrapper(name, base, single, fn.kind, params, f"Propagated<{real}>", body)


def replay_entry(w: Wrapper) -> str | None:
    """Return the replay closure text of a plain wrapper, or None."""
    if w.kind != "plain" or any(k in ("enum", "measured") for _, _, _, k in w.params):
        return None
    prefix = "f" if w.single else "d"
    parts = []
    for i, (lab, _, _, kind) in enumerate(w.params):
        text = {"int": f"a.int({i})", "count": f"a.int({i})", "real": f"a.{prefix}({i})",
                "array": f"a.{prefix}a({i})", "family": f"a.family({i})"}[kind]
        parts.append(text if lab == "_" else f"{lab}: {text}")
    call = f"try {w.swift}({', '.join(parts)})"
    return f'{call}; return ""' if w.ret == "Void" else f"return try {call[4:]}.replayText"


def build_all() -> list[Wrapper]:
    """Make every wrapper in header order."""
    funcs = read_headers()
    out = [build_propagate(fn, funcs) if fn.kind == "propagate" else build_basic(fn)
           for fn in funcs]
    names = [(w.swift, w.single) for w in out]
    if len(set(names)) != len(names):
        msg = "two wrappers have the same Swift name"
        raise SystemExit(msg)
    return out


def source_text(wrappers: list[Wrapper]) -> str:
    """Return the text of the generated library file."""
    text = BANNER + "import CRiceMathOrthopoly\n\n"
    return text + "\n\n".join("\n".join(w.lines) for w in wrappers) + "\n"


def replay_text(wrappers: list[Wrapper]) -> str:
    """Return the text of the generated replay table."""
    text = BANNER + "import RiceMathOrthopoly\n\n"
    for single, suffix in ((False, "F64"), (True, "F32")):
        text += f"let replay{suffix}: [String: @Sendable (ReplayArgs) throws -> String] = [\n"
        for w in wrappers:
            if w.replay and w.single == single:
                text += f'    "{w.base}": {{ a in {w.replay} }},\n'
        text += "]\n\n"
    return text.rstrip() + "\n"


def sections(text: str) -> dict[str, str]:
    """Map each ### name of functions.md to its 'In plain words' paragraph."""
    out: dict[str, str] = {}
    pattern = r"^### (.+?)\n(.*?)(?=^#{1,3} |\Z)"
    for m in re.finditer(pattern, text, re.MULTILINE | re.DOTALL):
        p = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", m.group(2), re.DOTALL)
        if p:
            out[m.group(1).strip().strip("`")] = " ".join(p.group(1).split())
    return out


def signature(w: Wrapper) -> str:
    """Return the call form of a wrapper for the page."""
    labels = "".join(f"{'_' if lab == '_' else lab}:" for lab, *_ in w.params)
    return f"{w.swift}({labels})"


def describe(w: Wrapper) -> str:
    """Return the inputs of a wrapper in words for the table."""
    words = {"int": "whole number", "count": "whole number", "real": "number, no unit",
             "array": "list of numbers, no unit", "family": "`Family`", "enum": "option",
             "measured": "`Measured` number, no unit", "corr": "optional matrix as a list"}
    return ", ".join(f"`{name}` ({words[k]})" for _, name, _, k in w.params) or "none"


EXTRA = [
    ("version()", "none", "text"),
    ("maxOrder()", "none", "whole number, no unit"),
    ("statusName(_:)", "`status` (whole number)", "text"),
    ("zernikeFitWorkLen(_:)", "`ncoeffs` (whole number)", "whole number, no unit"),
    ("noteText(_:)", "`note` (whole number)", "text"),
]


def result_words(ret: str) -> str:
    """Return the result of a wrapper in words."""
    if ret == "Void":
        return "nothing (it throws on a fault)"
    if ret.startswith(("Measured", "Propagated")):
        return "value, standard deviation and note (numbers, no unit)"
    return f"`{ret.replace('Double', 'T')}` (numbers, no unit)".replace("`T`", "`Double`")


def table_text(wrappers: list[Wrapper]) -> str:
    """Return the function table of the page."""
    rows = ["| Function | Inputs | Result |", "| --- | --- | --- |"]
    seen: set[str] = set()
    for w in wrappers:
        if w.swift in seen:
            continue
        seen.add(w.swift)
        form = " (also with `Float`)" if has_overload(w.params) else " (`F32` form: `Float`)"
        rows.append(f"| `{signature(w)}`{form} | {describe(w)} | {result_words(w.ret)} |")
    rows += [f"| `{sig}` | {inp} | {res} |" for sig, inp, res in EXTRA]
    return "\n".join(rows)


def sections_text(wrappers: list[Wrapper]) -> str:
    """Return the function sections of the page."""
    plain = sections(FUNCTIONS_MD.read_text(encoding="utf-8"))
    by_norm: dict[str, Wrapper] = {}
    for w in wrappers:
        by_norm.setdefault(norm(w.swift.removesuffix("F32")), w)
    out = []
    missing = []
    for rust, words in plain.items():
        w = by_norm.get(norm(rust))
        if w is None:
            missing.append(rust)
            continue
        out.append(f"### {w.swift.removesuffix('F32')}\n\n**In plain words:** {words}\n\n"
                   f"Swift: `{signature(w)}`.")
    if missing:
        out.append("Not in this language: " + ", ".join(missing))
    return "\n\n".join(out)


def replace_block(text: str, name: str, body: str) -> str:
    """Put body between the two marker comments of the given name."""
    begin, end = f"<!-- {name}:begin -->", f"<!-- {name}:end -->"
    head, _, rest = text.partition(begin)
    _, _, tail = rest.partition(end)
    if not rest:
        msg = f"swift/README.md: marker {begin} is missing"
        raise SystemExit(msg)
    return f"{head}{begin}\n\n{body}\n\n{end}{tail}"


def targets() -> dict[Path, str]:
    """Return every file this tool writes with its text."""
    wrappers = build_all()
    page = README.read_text(encoding="utf-8")
    page = replace_block(page, "function-table", table_text(wrappers))
    page = replace_block(page, "function-sections", sections_text(wrappers))
    return {
        SRC / "Orthopoly.swift": source_text(wrappers),
        TESTS / "GeneratedReplay.swift": replay_text(wrappers),
        README: page,
    }


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them."""
    check = "--check" in argv
    bad = 0
    for path, text in targets().items():
        old = path.read_text(encoding="utf-8") if path.exists() else None
        if old == text:
            continue
        if check:
            print(f"gen_swift: {path.relative_to(ROOT)} differs; run tools/gen_swift.py")
            bad += 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
