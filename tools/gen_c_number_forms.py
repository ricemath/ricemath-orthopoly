"""Generate C number forms and coverage from docs/number-forms.tsv.

Run with --check to compare without writing. Scalar real inputs need no work
storage. List and structured inputs retain the existing float forms only.
"""

import csv
import re
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BEGIN = "/* BEGIN GENERATED NUMBER FORMS */"
END = "/* END GENERATED NUMBER FORMS */"
DECL = re.compile(r"int32_t rm_orthopoly_(\w+)\(([^;]+)\);")
TYPES = {
    "size_t": "usize",
    "ptrdiff_t": "isize",
    "int32_t": "i32",
    "double": "f64",
    "double *": "*mut f64",
    "rm_orthopoly_error *": "*mut RmOrthopolyError",
}


def arguments(signature: str) -> list[tuple[str, str]]:
    """Split C argument declarations into type and name."""
    return [
        (part[: match.start()].strip(), match[0])
        for part in signature.split(",")
        if (match := re.search(r"\w+$", part.strip()))
        for part in (part.strip(),)
    ]


def formatted(text: str) -> str:
    """Use the workspace Rust formatter for generated source."""
    return subprocess.run(
        ["/usr/bin/env", "rustfmt", "--edition", "2024"],
        input=text,
        text=True,
        capture_output=True,
        check=True,
    ).stdout


def example_test(
    name: str, row: dict[str, str], params: list[tuple[str, str]], form: str
) -> list[str]:
    """Compare a generated scalar form with its plain example."""
    tests = []
    export = "rm_orthopoly_" + name + "_" + form
    outputs = [n for t, n in params if t == "double *"]
    # Scalar tests use the example from the shared list. Array signatures
    # remain covered by the existing fixture replay and page exceptions.
    if any(n in {"len", "nwork", "ncoeffs"} for _, n in params):
        return []
    example = row["example"].replace("_f64", "").split(",")
    inputs = [(t, n) for t, n in params if "*" not in t]
    if len(example) != len(inputs):
        message = f"{name}: example does not match C inputs"
        raise ValueError(message)
    values = dict(zip((n for _, n in inputs), example, strict=True))
    plain, special = [], []

    for t, n in params:
        if n == "detail":
            plain.append("core::ptr::null_mut()")
            special.append("core::ptr::null_mut()")
        elif n in outputs:
            plain.append(f"&raw mut plain_{n}")
            special.append(f"&raw mut form_{n}")
        elif t == "double":
            value = Fraction(values[n].strip())
            whole = value.__ceil__() if n == "lambda" else int(value)
            plain.append(str(float(value)))
            special.append(
                f"RmRatio {{ num: {value.numerator}, den: {value.denominator} }}"
                if form == "ratio"
                else str(float(value))
                if form == "f32"
                else str(whole)
            )
            if form == "i64":
                plain[-1] = str(float(whole))
        else:
            val = values[n].strip()
            val = {
                "Phase::CondonShortley": "0",
                "Phase::Omitted": "1",
                "Normalisation::Unit": "0",
                "Normalisation::Orthonormal": "1",
            }.get(val, val)
            plain.append(val)
            special.append(val)
    tests += ["#[test]", f"fn {name}_{form}_example() {{"]
    tests += [f"let mut {prefix}_{n} = 0.0;" for n in outputs for prefix in ("plain", "form")]
    tests += [
        "// SAFETY: each output has its own valid scalar storage.",
        f"let status = unsafe {{ rm_orthopoly_{name}({', '.join(plain)}) }};",
        "assert_eq!(status, 0);",
        "// SAFETY: each output has its own valid scalar storage.",
        f"let status = unsafe {{ {export}({', '.join(special)}) }};",
        "assert_eq!(status, 0);",
    ]
    if form == "f32":
        tests += [
            f"assert!((plain_{n} - f64::from(form_{n})).abs() <= "
            f"512.0 * f64::from(f32::EPSILON) * plain_{n}.abs().max(1.0));"
            for n in outputs
        ]
    else:
        tests += [f"assert_eq!(plain_{n}, form_{n});" for n in outputs]
    tests.append("}")
    return [
        line.replace("plain_dx", "plain_horizontal_gradient")
        .replace("plain_dy", "plain_vertical_gradient")
        .replace("form_dx", "form_horizontal_gradient")
        .replace("form_dy", "form_vertical_gradient")
        for line in tests
    ]


def export_form(name: str, params: list[tuple[str, str]], form: str) -> tuple[list[str], str]:
    """Write one full-text C export and its declaration."""
    source, c_lines = [], []
    reals = [n for t, n in params if t == "double"]
    export = "rm_orthopoly_" + name + "_" + form
    rtype, ctype = ("RmRatio", "rm_ratio") if form == "ratio" else ("i64", "int64_t")
    signature = ", ".join(f"{n}: {rtype if t == 'double' else TYPES[t]}" for t, n in params)
    c_args = ", ".join(f"{ctype if t == 'double' else t} {n}" for t, n in params)
    c_lines.append(f"int32_t {export}({c_args});")
    source += [
        "/// Generated rounded number form; scalar outputs remain double.",
        "/// # Safety",
        "/// Pointers must satisfy the plain C function contract.",
        "#[unsafe(no_mangle)]",
        f'pub unsafe extern "C" fn {export}({signature}) -> i32 {{',
    ]
    for real in reals:
        source += [
            f'let {real} = match {form.replace("i64", "integer")}_real({real}, "{real}") {{',
            "Ok(value) => value,",
            "Err(error) => {",
            "// SAFETY: detail satisfies the C boundary contract.",
            "return unsafe { finish(detail, error_detail(error)) };",
            "}",
            "};",
        ]
    source += [
        "// SAFETY: pointers satisfy the plain C boundary contract.",
        f"unsafe {{ super::rm_orthopoly_{name}({', '.join(n for _, n in params)}) }}",
        "}",
    ]
    return source, c_lines[0]


def render() -> dict[str, str]:
    """Build exports, declarations, tests and explicit binding exceptions."""
    path = ROOT / "capi/include/ricemath_orthopoly.h"
    header = re.sub(
        re.escape(BEGIN) + ".*?" + re.escape(END) + "\n?", "", path.read_text(), flags=re.DOTALL
    )
    declarations = dict(DECL.findall(header))
    with (ROOT / "docs/number-forms.tsv").open() as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    source = [
        "// @generated by tools/gen_c_number_forms.py. Do not edit.",
        "//! Scalar integer and ratio C forms.",
        "use super::{RmOrthopolyError, error_detail, finish};",
        "use super::number_forms::{RmRatio, integer_real, ratio_real};",
    ]
    c_lines = [BEGIN, "typedef struct rm_ratio { int64_t num; int64_t den; } rm_ratio;"]
    tests = [
        "// @generated by tools/gen_c_number_forms.py. Do not edit.",
        "//! Every generated form agrees with the plain C export.",
        "use ricemath_orthopoly_capi::*;",
    ]
    exceptions = []
    for row in rows:
        name = row["function"]
        if name not in declarations:
            exceptions.append(f"| `{name}` | all | No matching plain C binding. |")
            continue
        params = arguments(declarations[name])
        supported = all(t in TYPES for t, _ in params)
        reals = [n for t, n in params if t == "double"]
        for form, column in (("f32", "f32"), ("ratio", "ratio"), ("i64", "integer")):
            if row[column] == "-":
                exceptions.append(f"| `{name}` | {form} | Shared list marks this form `-`. |")
                continue
            if form == "f32":
                if name + "_f32" not in declarations:
                    exceptions.append(
                        f"| `{name}` | f32 | Present C binding has no float adapter. |"
                    )
                elif supported and reals and row["ratio"] != "-":
                    tests += example_test(name, row, params, form)
                continue
            if not supported or not reals:
                exceptions.append(
                    f"| `{name}` | {form} | List or structured input needs caller conversion "
                    "storage; no allocation by the library. |"
                )
                continue
            if row["ratio"] != "rounded":
                message = f"{name}: exact result requires an rm_ratio adapter"
                raise ValueError(message)
            lines, declaration = export_form(name, params, form)
            source += lines
            c_lines.append(declaration)
            tests += example_test(name, row, params, form)
    c_lines += [END, ""]
    header = header.replace(
        "#ifdef __cplusplus\n}\n#endif", "\n".join(c_lines) + "#ifdef __cplusplus\n}\n#endif"
    )
    page = (
        "<!-- @generated by tools/gen_c_number_forms.py -->\n"
        "# C number form exceptions\n\n"
        "Rounded ratio forms return `double`; exact forms, when listed, return `rm_ratio`.\n\n"
        "| Function | Form | Reason |\n| --- | --- | --- |\n" + "\n".join(exceptions) + "\n"
    )
    return {
        "capi/src/number_forms_generated.rs": formatted("\n".join(source)),
        "capi/tests/number_forms_generated.rs": formatted("\n".join(tests)),
        "capi/include/ricemath_orthopoly.h": header,
        "docs/c-number-forms.md": page,
    }


def main() -> int:
    """Write generated artifacts or report stale files."""
    stale = []
    for name, text in render().items():
        path = ROOT / name
        if not path.exists() or path.read_text() != text:
            stale.append(name)
            if "--check" not in sys.argv:
                path.write_text(text)
    if "--check" in sys.argv and stale:
        sys.stderr.write("C number forms are stale: " + ", ".join(stale) + "\n")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
