"""Generate MEX adapters and namespace wrappers from the C declarations."""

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


KIND = {"size_t": "n", "ptrdiff_t": "i", "int32_t": "i", "double": "d"}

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
        adapter = name if "_to_" in name else name + suffix
        code.append(
            f"static int32_t call_{name + suffix}(const double *in, double *results, "
            "rm_orthopoly_error *detail) {"
        )
        for t, n in outputs:
            code.append(f"    {t.replace('double', precision).replace('*', '')} {n} = 0;")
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


def measured_adapters(name: str, reals: int, outputs: int) -> list[str]:
    """Emit the value and std_dev propagation adapters over the C uncertainty ABI."""
    grad = reals * outputs
    head = (
        "(size_t n, const double *v, const double *s, double *ov, double *os, "
        "double *g, uint32_t *note, rm_orthopoly_error *detail)"
    )
    return [
        (
            f"static int32_t measured_{name}{head} {{\n"
            f"    return rm_orthopoly_{name}_propagate(n, v, s, NULL, ov, os, note, g, detail);\n}}"
        ),
        (
            f"static int32_t measured_{name}_f32{head} {{\n"
            f"    float fv[{reals}], fs[{reals}], fov[{outputs}], fos[{outputs}], fg[{grad}];\n"
            f"    for (int i = 0; i < {reals}; ++i) {{ fv[i] = (float)v[i]; "
            "fs[i] = (float)s[i]; }\n"
            f"    const int32_t status = rm_orthopoly_{name}_propagate_f32"
            "(n, fv, fs, NULL, fov, fos, "
            "note, fg, detail);\n"
            f"    for (int i = 0; i < {outputs}; ++i) {{ ov[i] = (double)fov[i]; "
            "os[i] = (double)fos[i]; }\n"
            f"    for (int i = 0; i < {grad}; ++i) {{ g[i] = (double)fg[i]; }}\n"
            "    return status;\n}"
        ),
    ]


def slice_value(
    ctype: str,
    name: str,
    inputs: list[tuple[str, str]],
    vectors: list[str],
    outputs: list[str],
) -> str:
    """Map a C argument to a scalar, inferred length or gateway buffer."""
    storage = {"detail": "detail", "work": "(double *)s->work", "nwork": "s->work_count"}
    if name in storage:
        return storage[name]
    if name in vectors:
        return f"(const double *)s->vectors[{vectors.index(name)}]"
    if name in outputs:
        return f"(double *)s->outputs[{outputs.index(name)}]"
    names = [n for _, n in inputs]
    if name not in names:
        return "s->count" if vectors else "s->length"
    return f"({ctype})s->scalars[{names.index(name)}]"


def slice_adapter(
    name: str,
    args: list[tuple[str, str]],
) -> tuple[list[str], str, list[tuple[str, str]], list[str]]:
    """Derive slice lengths, scratch storage and outputs from the C contract."""
    vectors = [n for t, n in args if t.startswith("const")]
    inputs = [(t, n) for t, n in args if t.startswith("const") or "*" not in t]
    fit = name == "zernike_fit"
    triangle = name.startswith("assoc_legendre") and name.endswith("_all")
    inferred = {"n", "len", "npoints", "nwork"}
    if not fit:
        inferred.add("ncoeffs")
    inputs = [(t, n) for t, n in inputs if not (vectors and n in inferred)]
    if triangle:
        inputs = [(t, n) for t, n in inputs if n != "len"]
    outputs = [
        n for t, n in args if "*" in t and not t.startswith("const") and n not in {"detail", "work"}
    ]
    series = name.endswith("_series")
    discrete = name in {"stieltjes", "lanczos"}
    code = []
    for precision, suffix in (("double", ""), ("float", "_f32")):
        call = []
        for t, n in args:
            value = slice_value(t, n, inputs, vectors, outputs)
            call.append(value.replace("double", precision))
        code.append(
            f"static int32_t slice_{name}{suffix}(const slice_data *s, "
            "rm_orthopoly_error *detail) {\n"
            f"    return rm_orthopoly_{name}{suffix}({', '.join(call)});\n}}"
        )
    kinds = "".join(
        "v" if t.startswith("const") else {"size_t": "n", "int32_t": "i", "double": "d"}[t]
        for t, _ in inputs
    )
    length_index = next(
        (i for i, (_, n) in enumerate(inputs) if n in {"n", "len", "m", "lmax", "ncoeffs"}), -1
    )
    scalar = series or (name.startswith("zernike_") and not fit)
    work = 3 if fit else 2 if discrete else int(any(n == "work" for _, n in args))
    labels = ", ".join(f'"{n}"' for n in outputs)
    entry = (
        f'    {{"{name}", "{kinds}", {{{labels}}}, slice_{name}, slice_{name}_f32, '
        f"{len(outputs)}, {length_index}, {int(scalar)}, {work}, {int(triangle)}}}"
    )
    return code, entry, inputs, outputs


def add_work_length(
    files: dict[str, str], code: list[str], entries: list[str], names: list[str]
) -> None:
    """Expose the size-returning C workspace query as a checked double result."""
    name = "zernike_fit_work_len"
    code.append(
        "static int32_t call_zernike_fit_work_len(const double *in, double *results, "
        "rm_orthopoly_error *detail) {\n"
        "    (void)detail;\n"
        "    const size_t length = rm_orthopoly_zernike_fit_work_len((size_t)in[0]);\n"
        "    if (length > 9007199254740991ULL) { return RM_ORTHOPOLY_ORDER_TOO_LARGE; }\n"
        "    results[0] = (double)length;\n    return 0;\n}"
    )
    entries.append(
        '    {"zernike_fit_work_len", "n", 1, {"out"}, '
        "call_zernike_fit_work_len, call_zernike_fit_work_len}"
    )
    names.append(name)
    files[f"+ricemath/+orthopoly/{name}.m"] = (
        f"function result = {name}(ncoeffs)\n"
        "% ZERNIKE_FIT_WORK_LEN Number of real elements needed by the C fit workspace.\n"
        + COPYRIGHT
        + f"    result = ricemath_orthopoly_call('{name}', false, ncoeffs);\nend\n"
    )


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Return deterministic output text, bound names, and skipped names."""
    header = (ROOT / "capi/include/ricemath_orthopoly.h").read_text()
    files = {"miss_hit.cfg": "enable: false\n"}
    code, entries, skipped = [], [], []
    uncertain = (ROOT / "capi/include/ricemath_orthopoly_uncertain.h").read_text()
    propagated = set(re.findall(r"int32_t rm_orthopoly_(\w+)_propagate\(size_t n,", uncertain))
    measured = []
    slice_entries = []
    names = ["version", "max_order", "status_name"]
    for name, signature in re.findall(r"int32_t rm_orthopoly_(\w+)\(([^;]+)\);", header):
        # The ratio and integer forms of this language come with its own task.
        if name.endswith("_f32") or (
            name.endswith(("_ratio", "_i64"))
            and f"rm_orthopoly_{name.rsplit("_", 1)[0]}(" in header
        ):
            continue
        args: list[tuple[str, str]] = []
        for argument in signature.split(","):
            match = re.fullmatch(r"(.+?)\s*\b(\w+)", argument.strip())
            if match is None:
                raise InvalidParameterError(argument)
            args.append((match[1], match[2]))
        is_slice = any(
            t.startswith("const") or n in {"len", "nodes", "work", "coeffs"} for t, n in args
        )
        if is_slice:
            generated, entry, inputs, fields = slice_adapter(name, args)
            code.extend(generated)
            slice_entries.append(entry)
        else:
            inputs = [(t, n) for t, n in args if "*" not in t]
            outputs = [(t, n) for t, n in args if "*" in t and n != "detail"]
            fields = [n for _, n in outputs] or ["status"]
            code.extend(adapters(name, args, outputs, fields))
            kinds = "".join(KIND[t] for t, _ in inputs)
            field_text = ", ".join(f'"{f}"' for f in fields)
            entries.append(
                f'    {{"{name}", "{kinds}", {len(fields)}, '
                f"{{{field_text}}}, call_{name}, call_{name}_f32}}"
            )
        names.append(name)
        if name in propagated:
            reals = [n for t, n in inputs if t == "double"]
            code.extend(measured_adapters(name, len(reals), len(fields)))
            labels = ",".join(reals)
            measured.append(
                f'    {{"{name}", {len(reals)}, {len(fields)}, "{labels}", '
                f"measured_{name}, measured_{name}_f32}}"
            )
        usage = ", ".join(n for _, n in inputs)
        help_inputs = "".join(
            f"%   {n}: real "
            f"{'vector' if t.startswith('const') else 'scalar' if is_slice else 'array'}, "
            f"dimensionless ({t}).\n"
            for t, n in inputs
        )
        if is_slice:
            help_inputs += "%   Slice lengths are inferred; n, m or len sizes the output columns.\n"
            help_inputs += {
                "zernike_fit": "%   ncoeffs sizes the result; gateway manages workspace.\n",
                "assoc_legendre_p_all": "%   Packed index (l,m): l*(l+1)/2+m+1.\n",
                "assoc_legendre_p_orthonormal_all": "%   Packed index (l,m): l*(l+1)/2+m+1.\n",
                "assoc_legendre_p_schmidt_all": "%   Packed index (l,m): l*(l+1)/2+m+1.\n",
            }.get(name, "")
        files[f"+ricemath/+orthopoly/{name}.m"] = (
            f"function result = {name}({usage})\n% {name.upper()} C library binding.\n"
            f"%   result = ricemath.orthopoly.{name}({usage})\n{help_inputs}"
            f"%   Output: {', '.join(fields)}; multiple fields form a struct.\n"
            + (
                "%   Index results are double. Errors: ricemath:orthopoly:<C status name>.\n"
                if "_to_" in name
                else "%   Single inputs select f32. Errors: ricemath:orthopoly:<C status name>.\n"
            )
            + COPYRIGHT
            + f"    result = ricemath_orthopoly_call('{name}', {str(is_slice).lower()}, "
            + f"{usage});\nend\n"
        )
    add_work_length(files, code, entries, names)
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
            "static const slice_binding slice_bindings[] = {\n"
            + ",\n".join(slice_entries)
            + "\n};",
            "static const measured_binding measured_bindings[] = {\n"
            + ",\n".join(measured)
            + "\n};",
            "static const binding bindings[] = {\n" + ",\n".join(entries) + "\n};",
            "static const char *const names[] = {" + ", ".join(f'"{n}"' for n in names) + "};",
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
        values = skipped if options.list_skipped else names
        if values:
            print("\n".join(values))
        return 0
    existing = {str(p.relative_to(DEST)): p.read_text() for p in DEST.rglob("*") if p.is_file()}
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
