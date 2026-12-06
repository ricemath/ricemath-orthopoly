"""Generate scalar MEX adapters and namespace wrappers from the C declarations."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"


class InvalidParameterError(ValueError):
    """A C parameter the generator cannot parse."""

    def __init__(self, argument: str) -> None:
        """Name the argument text that failed."""
        super().__init__(f"Invalid C parameter: {argument!r}")


COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"


def adapters(
    name: str,
    args: list[tuple[str, str]],
    outputs: list[tuple[str, str]],
    fields: list[str],
) -> list[str]:
    """Emit one adapter per precision from scalar C argument types."""
    code = []
    for precision, suffix in (("double", ""), ("float", "_f32")):
        adapter = name + suffix
        code.append(
            f"static int32_t call_{adapter}(const double *in, double *results, "
            "rm_orthopoly_error *detail) {"
        )
        for t, n in outputs:
            code.append(
                f"    {t.replace('double', precision).replace('*', '')} {n} = 0;"
            )
        call, index = [], 0
        for t, n in args:
            if n == "detail":
                call.append("detail")
            elif "*" in t:
                call.append(f"&{n}")
            else:
                call.append(f"({t.replace('double', precision)})in[{index}]")
                index += 1
        code.append(f"    int32_t status = rm_orthopoly_{adapter}({', '.join(call)});")
        if not any(n == "detail" for _, n in args):
            code.append("    (void)detail;")
        for j, field in enumerate(fields):
            code.append(f"    results[{j}] = (double){field};")
        code.append("    return status;\n}")
    return code


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Return deterministic output text, bound names, and skipped names."""
    header = (ROOT / "capi/include/ricemath_orthopoly.h").read_text()
    files = {"miss_hit.cfg": "enable: false\n"}
    code, entries, skipped = [], [], []
    names = ["version", "max_order", "status_name"]
    for name, signature in re.findall(
        r"int32_t rm_orthopoly_(\w+)\(([^;]+)\);", header
    ):
        if name.endswith("_f32"):
            continue
        args: list[tuple[str, str]] = []
        for argument in signature.split(","):
            match = re.fullmatch(r"(.+?)\s*\b(\w+)", argument.strip())
            if match is None:
                raise InvalidParameterError(argument)
            args.append((match[1], match[2]))
        if any(
            t.startswith("const") or n in {"len", "nodes", "work", "coeffs"}
            for t, n in args
        ):
            skipped.append(name)
            continue
        inputs = [(t, n) for t, n in args if "*" not in t]
        outputs = [(t, n) for t, n in args if "*" in t and n != "detail"]
        fields = [n for _, n in outputs] or ["status"]
        code.extend(adapters(name, args, outputs, fields))
        kinds = "".join(
            {"size_t": "n", "int32_t": "i", "double": "d"}[t] for t, _ in inputs
        )
        field_text = ", ".join(f'"{f}"' for f in fields)
        entries.append(
            f'    {{"{name}", "{kinds}", {len(fields)}, '
            f"{{{field_text}}}, call_{name}, call_{name}_f32}}"
        )
        names.append(name)
        usage = ", ".join(n for _, n in inputs)
        help_inputs = "".join(
            f"%   {n}: real array, dimensionless ({t}).\n" for t, n in inputs
        )
        files[f"+ricemath/+orthopoly/{name}.m"] = (
            f"function result = {name}({usage})\n% {name.upper()} C library scalar binding.\n"
            f"%   result = ricemath.orthopoly.{name}({usage})\n{help_inputs}"
            f"%   Output: {', '.join(fields)}; multiple fields form a struct.\n"
            "%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.\n"
            + COPYRIGHT
            + f"    result = ricemath_orthopoly_call('{name}', {usage});\nend\n"
        )
    for name in names[:3]:
        arg = "status" if name == "status_name" else ""
        tail = ", status" if arg else ""
        files[f"+ricemath/+orthopoly/{name}.m"] = (
            f"function result = {name}({arg})\n% {name.upper()} C library metadata.\n"
            f"%   result = ricemath.orthopoly.{name}({arg})\n"
            "%   Status is a dimensionless integer. Output is text or the maximum order.\n"
            "%   Errors: ricemath:orthopoly:invalid_input for invalid arguments.\n"
            + COPYRIGHT
            + f"    result = ricemath_orthopoly_mex('{name}'{tail});\nend\n"
        )
    code.extend(
        (
            "static const binding bindings[] = {\n" + ",\n".join(entries) + "\n};",
            "static const char *const names[] = {"
            + ", ".join(f'"{n}"' for n in names)
            + "};",
        )
    )
    files["ricemath_orthopoly_mex_table.h"] = (
        "/* Generated; do not edit. */\n" + "\n".join(code) + "\n"
    )
    return files, names, skipped


def main() -> int:
    """Write outputs, list signatures, or check both changed and stale files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--list", action="store_true")
    parser.add_argument("--list-skipped", action="store_true")
    options = parser.parse_args()
    files, names, skipped = generate()
    if options.list or options.list_skipped:
        print("\n".join(skipped if options.list_skipped else names))
        return 0
    existing = {
        str(p.relative_to(DEST)): p.read_text() for p in DEST.rglob("*") if p.is_file()
    }
    if options.check:
        for name in sorted(files.keys() | existing.keys()):
            print(
                "".join(
                    difflib.unified_diff(
                        existing.get(name, "").splitlines(keepends=True),
                        files.get(name, "").splitlines(keepends=True),
                        fromfile=name,
                        tofile=name + " (generated)",
                    )
                ),
                end="",
            )
        return int(existing != files)
    for name in existing.keys() - files.keys():
        (DEST / name).unlink()
    for name, content in files.items():
        path = DEST / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
