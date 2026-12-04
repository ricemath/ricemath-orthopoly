"""Check lint standard v1 and its counted exception baseline using only the standard library."""

import argparse
import json
import os
import re
import shutil
import sys
import tempfile
import tomllib
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SKIP = {"target", ".git", "node_modules", ".codegraph", "__pycache__"}
RUST = (
    'rust_2018_idioms = { level = "deny", priority = -1 }\n'
    'missing_docs = "deny"\n'
    'missing_debug_implementations = "deny"\n'
    'unreachable_pub = "deny"\n'
    'trivial_casts = "deny"\n'
    'trivial_numeric_casts = "deny"\n'
    'unused_qualifications = "deny"\n'
    'unsafe_op_in_unsafe_fn = "deny"\n'
)
CLIPPY = (
    'all = { level = "deny", priority = -1 }\n'
    'pedantic = { level = "deny", priority = -1 }\n'
    'many_single_char_names = "allow"\n'
    'allow_attributes = "deny"\n'
    'allow_attributes_without_reason = "deny"\n'
    'cognitive_complexity = "deny"\n'
    'dbg_macro = "deny"\n'
    'expect_used = "deny"\n'
    'float_cmp_const = "deny"\n'
    'indexing_slicing = "deny"\n'
    'lossy_float_literal = "deny"\n'
    'multiple_unsafe_ops_per_block = "deny"\n'
    'panic = "deny"\n'
    'print_stderr = "deny"\n'
    'print_stdout = "deny"\n'
    'std_instead_of_core = "deny"\n'
    'todo = "deny"\n'
    'undocumented_unsafe_blocks = "deny"\n'
    'unimplemented = "deny"\n'
    'unreachable = "deny"\n'
    'unwrap_used = "deny"\n'
)
CONFIGS = {
    ".cargo/config.toml": ('[env]\nCLIPPY_CONF_DIR = { value = "tools/lint", relative = true }\n'),
    "tools/lint/clippy.toml": (
        "cognitive-complexity-threshold = 20\n"
        "too-many-lines-threshold = 80\n"
        "too-many-arguments-threshold = 8\n"
        "allow-unwrap-in-tests = true\n"
        "allow-expect-in-tests = true\n"
        "allow-panic-in-tests = true\n"
        "allow-indexing-slicing-in-tests = true\n"
        "allow-print-in-tests = true\n"
    ),
    "tools/lint/ruff.toml": (
        "line-length = 100\n"
        "\n"
        "[lint]\n"
        'select = ["ALL"]\n'
        'ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", '
        '"PLR2004", "CPY001", "INP001", "S101", "T201"]\n'
    ),
    "tools/lint/clang-tidy.yaml": (
        "Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portabili"
        "ty-*,readability-*,-bugprone-easily-swappable-parameters,-readability-"
        "identifier-length,-readability-magic-numbers,-readability-math-missing"
        "-parentheses,-readability-uppercase-literal-suffix,-cert-err33-c,-clan"
        "g-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'\n"
        "WarningsAsErrors: '*'\n"
        "HeaderFilterRegex: 'capi/'\n"
        "CheckOptions:\n"
        "  readability-function-cognitive-complexity.Threshold: 20\n"
        "  readability-function-size.LineThreshold: 80\n"
    ),
}
Fault = Callable[[str | Path, str], None]

OPTIONS = {
    "strict": True,
    "allowJs": True,
    "checkJs": True,
    "noEmit": True,
    "noUnusedLocals": True,
    "noUnusedParameters": True,
    "noImplicitReturns": True,
    "noFallthroughCasesInSwitch": True,
    "exactOptionalPropertyTypes": True,
    "noImplicitOverride": True,
    "target": "es2022",
    "lib": ["es2022", "dom"],
    "module": "nodenext",
    "moduleResolution": "nodenext",
    "types": [],
}


def normalized(text: str) -> list[str]:
    """Ignore only blank lines and full-line comments."""
    return [
        line.strip()
        for line in text.splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]


def check_excluded(root: Path, lints: dict, fault: Fault) -> None:
    """Require workspace-equivalent lints and safe code in the isolated pyo3 package."""
    excluded = root / "python/pyo3/Cargo.toml"
    if excluded.exists():
        if tomllib.loads(excluded.read_text()).get("lints") != lints:
            fault("python/pyo3/Cargo.toml", "excluded package lint tables differ")
        if "#![forbid(unsafe_code)]" not in (excluded.parent / "src/lib.rs").read_text():
            fault("python/pyo3/src/lib.rs", "requires forbid(unsafe_code)")


def check_configs(root: Path, fault: Fault) -> None:
    """Check the exact standard configurations and workspace inheritance."""
    for path, expected in CONFIGS.items():
        if normalized((root / path).read_text()) != normalized(expected):
            fault(path, "configuration differs from lint standard v1")
    cargo_text = (root / "Cargo.toml").read_text()
    cargo = tomllib.loads(cargo_text)
    for name, expected in (("rust", RUST), ("clippy", CLIPPY)):
        match = re.search(r"\[workspace\.lints\." + name + r"\]([^\[]*)", cargo_text)
        if not match or normalized(match[1]) != normalized(expected):
            fault("Cargo.toml", f"workspace {name} lint table differs")
    manifests = {root / "Cargo.toml"}
    for pattern in cargo["workspace"]["members"]:
        manifests.update(directory / "Cargo.toml" for directory in root.glob(pattern))
    for path in sorted(manifests):
        data = tomllib.loads(path.read_text())
        if data.get("lints") != {"workspace": True}:
            fault(path.relative_to(root), "requires only [lints] workspace = true")
    check_excluded(root, cargo["workspace"]["lints"], fault)
    lib = (root / "src/lib.rs").read_text()
    # Commented attributes cannot establish the crate's unsafe policy.
    lib = re.sub(r"/\*.*?\*/|//[^\n]*", "", lib, flags=re.DOTALL)
    exceptions = [
        path for path in sorted((root / "src").rglob("*.rs"))
        for _ in re.finditer(r"\bexpect\s*\(\s*unsafe_code\b", path.read_text())
    ]
    simd = re.search(
        r'#\[cfg\(feature = "simd"\)\]\s*'
        r'#\[cfg_attr\(\s*'
        r'any\(\s*target_arch = "x86_64"\s*,\s*target_arch = "aarch64"\s*\),'
        r'\s*expect\(\s*unsafe_code,\s*reason = "[^"]+"\s*\)\s*\)\]'
        r'\s*mod simd;', lib,
    )
    policy = (
        '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]\n'
        '#![cfg_attr(feature = "simd", deny(unsafe_code))]'
    )
    if (
        policy not in lib
        or any(lib.count(line) != 1 for line in policy.splitlines())
        or "#![deny(unsafe_code)]" in lib
        or exceptions != [root / "src/lib.rs"] or not simd
    ):
        fault(
            "src/lib.rs", "requires default forbid and feature-gated deny with one SIMD exception"
        )
    ts = json.loads((root / "tools/lint/tsconfig.lint.json").read_text())
    if ts.get("compilerOptions") != OPTIONS or ts.get("include") != [
        "../../wasm/js/*.js",
        "../../wasm/js/*.d.ts",
    ]:
        fault("tools/lint/tsconfig.lint.json", "configuration differs")


def scan_sources(root: Path, fault: Fault) -> dict[str, int]:
    """Count source exceptions and reject unauthorized suppression attributes."""
    actual = {}
    suffixes = {".rs", ".c", ".h", ".cpp", ".hpp", ".js", ".mjs", ".ts", ".go"}
    for directory, dirs, names in os.walk(root):
        dirs[:] = sorted(name for name in dirs if name not in SKIP)
        for name in sorted(name for name in names if Path(name).suffix in suffixes | {".py"}):
            path = Path(directory) / name
            text = path.read_text(encoding="utf-8")
            relative = path.relative_to(root).as_posix()
            count = 0
            if path.suffix == ".rs":
                for attribute in re.findall(r"#\s*!?\s*\[(.*?)\]", text, re.DOTALL):
                    if re.search(r"\ballow\s*\(", attribute):
                        fault(relative, "allow attribute is forbidden")
                    for body in re.findall(r"\bexpect\s*\((.*?)\)", attribute, re.DOTALL):
                        if not re.search(r'\breason\s*=\s*"', body):
                            fault(relative, "expect attribute requires a reason string")
                        count += sum(
                            bool(name.strip()) for name in body.split("reason", 1)[0].split(",")
                        )
            if path.suffix == ".py" and re.search(r"#\s*noqa\b", text, re.IGNORECASE):
                fault(relative, "noqa is forbidden")
            if path.suffix in suffixes:
                count += len(
                    re.findall(r"\bNOLINT(?:NEXTLINE)?\b|\bcppcheck-suppress\b|//\s*nolint:", text)
                )
            actual[relative] = count
    return {path: count for path, count in actual.items() if count}


def check_ruff(root: Path, fault: Fault) -> None:
    """Check the shape of the Ruff baseline; the gate runs Ruff itself."""
    ruff = tomllib.loads((root / "tools/lint/ruff-baseline.toml").read_text())
    if (
        set(ruff) != {"extend", "lint"}
        or ruff.get("extend") != "ruff.toml"
        or set(ruff.get("lint", {})) != {"extend-per-file-ignores"}
    ):
        fault("tools/lint/ruff-baseline.toml", "unexpected baseline configuration")
    expected_pairs = set()
    for path, codes in ruff.get("lint", {}).get("extend-per-file-ignores", {}).items():
        for code in codes:
            pair = (path, code)
            if pair in expected_pairs:
                fault("tools/lint/ruff-baseline.toml", "duplicate diagnostic")
            expected_pairs.add(pair)


def check(root: Path) -> bool:
    """Check exact configuration, suppression rules and both baselines."""
    faults = []

    def fault(path: str | Path, message: str) -> None:
        faults.append(f"check_lints: {path}: {message}")

    check_configs(root, fault)
    actual = scan_sources(root, fault)
    baseline = {}
    for line in (root / "tools/lint/baseline.txt").read_text().splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        path, count = line.split()
        if path in baseline or int(count) <= 0:
            fault("tools/lint/baseline.txt", "duplicate path or nonpositive count")
        baseline[path] = int(count)
    for path in sorted(actual.keys() | baseline.keys()):
        if actual.get(path, 0) != baseline.get(path, 0):
            fault(
                path,
                f"exception count {actual.get(path, 0)} differs from baseline "
                f"{baseline.get(path, 0)}",
            )
    check_ruff(root, fault)
    for message in faults:
        print(message)
    if not faults:
        print(f"lint standard v1: ok, {sum(actual.values())} baseline exceptions")
    return not faults


def self_test() -> bool:
    """Given a passing copy, reject each independent weakening of the standard."""
    with tempfile.TemporaryDirectory(prefix="orthopoly-lint-") as directory:
        root = Path(directory) / "repo"
        shutil.copytree(ROOT, root, ignore=shutil.ignore_patterns(*SKIP))
        if not check(root):
            return False
        mutations = [
            ("src/lib.rs", '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]',
             ('#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]\n'
              '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]')),
            ("src/lib.rs", '#![cfg_attr(feature = "simd", deny(unsafe_code))]',
             ('#![cfg_attr(feature = "simd", deny(unsafe_code))]\n'
              '#![cfg_attr(feature = "simd", deny(unsafe_code))]')),
            ("src/lib.rs",
             ('#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]\n'
              '#![cfg_attr(feature = "simd", deny(unsafe_code))]'),
             ('/*\n#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]\n'
              '#![cfg_attr(feature = "simd", deny(unsafe_code))]\n*/')),
            ("src/lib.rs",
             ('#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]\n'
              '#![cfg_attr(feature = "simd", deny(unsafe_code))]'), "#![deny(unsafe_code)]"),
            ("src/lib.rs", 'any(target_arch = "x86_64", target_arch = "aarch64")',
             'target_arch = "x86_64"'),
            ("src/lib.rs", '#[cfg(feature = "simd")]\n', ""),
            ("src/lib.rs", '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]', ""),
            ("src/lib.rs", '#![cfg_attr(feature = "simd", deny(unsafe_code))]',
             "#![deny(unsafe_code)]"),
            ("python/pyo3/Cargo.toml", 'missing_docs = "deny"', 'missing_docs = "warn"'),
            ("python/pyo3/src/lib.rs", "#![forbid(unsafe_code)]", ""),
            ("src/lib.rs", "mod simd;", ('#[cfg_attr(target_arch = "aarch64", '
             'expect(unsafe_code, reason = "probe"))]\nmod simd;')),
            ("src/lib.rs", "mod simd;", ('#[cfg_attr(any(target_arch = "x86_64", '
             'target_arch = "aarch64", target_arch = "wasm32"), '
             'expect(unsafe_code, reason = "probe"))]\nmod simd;')),
            ("src/lib.rs", "mod simd;", ('#[cfg_attr(any(target_arch = "aarch64", '
             'target_arch = "x86_64"), expect(unsafe_code, reason = "probe"))]\nmod simd;')),
            ("src/lib.rs", "mod simd;", ('#[cfg_attr(target_arch = "x86_64", '
             'expect(unsafe_code, reason = "probe"))]\nmod simd;\n'
             '#[cfg_attr(target_arch = "x86_64", expect(unsafe_code, '
             'reason = "second"))]\nmod simd;')),
            ("src/simd/mod.rs", "", ('#[cfg_attr(target_arch = "x86_64", '
             'expect(unsafe_code, reason = "probe"))]\n')),
            ("src/lib.rs", "mod simd;", ('#[cfg_attr(target_arch = "x86_64", '
             'expect(unsafe_code))]\nmod simd;')),
            ("src/lib.rs", "mod simd;", ('#[cfg_attr(target_arch = "x86_64", '
             'expect(unsafe_code, reason = "probe"))]\nmod other;')),
            (
                "src/batch.rs",
                "",
                '\n#[expect(unsafe_code, reason = "probe")]\nfn lint_probe() {}\n',
            ),
            ("src/lib.rs", "", "\n#[allow(dead_code)]\nfn lint_probe() {}\n"),
            ("src/lib.rs", "", "\n#[cfg_attr(test, allow(dead_code))]\nfn lint_probe() {}\n"),
            ("src/lib.rs", "", "\n#[expect(dead_code)]\nfn lint_probe() {}\n"),
            (
                "capi/tests/smoke.c",
                "",
                "\n// NOLINTNEXTLINE\n// cppcheck-suppress unusedFunction\n",
            ),
            ("Cargo.toml", 'pedantic = { level = "deny", priority = -1 }', 'pedantic = "warn"'),
            (
                "src/lib.rs",
                "",
                '\n#[expect(clippy::unwrap_used, reason = "x")]\nfn lint_probe() {}\n',
            ),
        ]
        for filename, before, after in mutations:
            path = root / filename
            original = path.read_text()
            path.write_text(original.replace(before, after) if before else original + after)
            accepted = check(root)
            path.write_text(original)
            if accepted:
                print(f"check_lints: {filename}: self-test accepted a forbidden mutation")
                return False
    print("lint standard v1: self-test ok")
    return True


def main() -> int:
    """Run the regular check or the isolated mutation tests."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    try:
        good = self_test() if args.self_test else check(ROOT)
    except (OSError, ValueError, KeyError, TypeError) as error:
        print(f"check_lints: .: {error}")
        good = False
    return 0 if good else 1


if __name__ == "__main__":
    sys.exit(main())
