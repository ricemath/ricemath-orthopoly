"""Check lint standard v1 and its counted exception baseline using only the standard library."""

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from collections.abc import Callable, Iterator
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


def files(root: Path) -> Iterator[Path]:
    """Walk project files without build artifacts or dependency trees."""
    for directory, dirs, names in os.walk(root):
        dirs[:] = sorted(name for name in dirs if name not in SKIP)
        for name in sorted(names):
            yield Path(directory) / name


def exceptions(text: str, suffix: str) -> int:
    """Count each lint name and each foreign-language suppression marker."""
    count = 0
    if suffix == ".rs":
        for attribute in re.findall(r"#\s*!?\s*\[(.*?)\]", text, re.DOTALL):
            for body in re.findall(r"\bexpect\s*\((.*?)\)", attribute, re.DOTALL):
                count += len(
                    [name for name in body.split("reason", 1)[0].split(",") if name.strip()]
                )
    if suffix in {".c", ".h", ".cpp", ".hpp", ".js", ".mjs", ".ts", ".go", ".rs"}:
        count += len(
            re.findall(r"\bNOLINT(?:NEXTLINE)?\b|\bcppcheck-suppress\b|//\s*nolint:", text)
        )
    return count


def ruff_pairs(root: Path, python_files: list[Path]) -> set[tuple[str, str]]:
    """Return actual unsuppressed (path, diagnostic code) pairs."""
    executable = shutil.which("ruff")
    if executable is None:
        message = "ruff is not installed"
        raise ValueError(message)
    result = subprocess.run(
        [
            executable,
            "check",
            "--config",
            str(root / "tools/lint/ruff.toml"),
            "--output-format",
            "json",
            *map(str, python_files),
        ],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode not in (0, 1):
        raise ValueError(result.stderr.strip())
    return {
        (Path(item["filename"]).resolve().relative_to(root).as_posix(), item["code"])
        for item in json.loads(result.stdout)
    }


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
    if "#![forbid(unsafe_code)]" not in (root / "src/lib.rs").read_text():
        fault("src/lib.rs", "missing forbid(unsafe_code)")
    ts = json.loads((root / "tools/lint/tsconfig.lint.json").read_text())
    if ts.get("compilerOptions") != OPTIONS or ts.get("include") != [
        "../../wasm/js/*.js",
        "../../wasm/js/*.d.ts",
    ]:
        fault("tools/lint/tsconfig.lint.json", "configuration differs")


def check_attributes(text: str, relative: str, fault: Fault) -> None:
    """Reject Rust allow attributes and expects without a reason."""
    for attribute in re.findall(r"#\s*!?\s*\[(.*?)\]", text, re.DOTALL):
        if re.search(r"\ballow\s*\(", attribute):
            fault(relative, "allow attribute is forbidden")
        for body in re.findall(r"\bexpect\s*\((.*?)\)", attribute, re.DOTALL):
            if not re.search(r'\breason\s*=\s*"', body):
                fault(relative, "expect attribute requires a reason string")


def scan_sources(root: Path, fault: Fault) -> tuple[dict[str, int], list[Path]]:
    """Collect exception counts and Python paths, checking source suppressions."""
    actual = {}
    python_files = []
    for path in files(root):
        if path.suffix not in {
            ".rs",
            ".py",
            ".c",
            ".h",
            ".cpp",
            ".hpp",
            ".js",
            ".mjs",
            ".ts",
            ".go",
        }:
            continue
        text = path.read_text(encoding="utf-8")
        relative = path.relative_to(root).as_posix()
        if path.suffix == ".rs":
            check_attributes(text, relative, fault)
        if path.suffix == ".py":
            if re.search(r"#\s*noqa\b", text, re.IGNORECASE):
                fault(relative, "noqa is forbidden")
            if path.relative_to(root).parts[0] in {"tools", "tests"}:
                python_files.append(path)
        count = exceptions(text, path.suffix)
        if count:
            actual[relative] = count
    return actual, python_files


def check_counts(root: Path, actual: dict[str, int], fault: Fault) -> None:
    """Compare counted exceptions with the shrink-only baseline."""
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


def check_ruff(root: Path, python_files: list[Path], fault: Fault) -> None:
    """Check the shape and exact diagnostic pairs of the Ruff baseline."""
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
    if shutil.which("ruff"):
        actual_pairs = ruff_pairs(root, python_files)
        for path, code in sorted(actual_pairs ^ expected_pairs):
            fault(path, f"ruff baseline differs for {code}")


def check(root: Path) -> bool:
    """Check exact configuration, suppression rules and both baselines."""
    faults = []

    def fault(path: str | Path, message: str) -> None:
        faults.append(f"check_lints: {path}: {message}")

    check_configs(root, fault)
    actual, python_files = scan_sources(root, fault)
    check_counts(root, actual, fault)
    check_ruff(root, python_files, fault)
    for message in faults:
        print(message)
    if not faults:
        print(f"lint standard v1: ok, {sum(actual.values())} baseline exceptions")
    return not faults


def self_test() -> bool:
    """Given a passing copy, reject each independent weakening of the standard."""
    with tempfile.TemporaryDirectory(prefix="orthopoly-lint-") as directory:
        root = Path(directory) / "repo"
        shutil.copytree(ROOT, root, ignore=lambda _path, names: set(names) & SKIP)
        if not check(root):
            return False
        mutations = [
            ("src/lib.rs", lambda text: text + "\n#[allow(dead_code)]\nfn lint_probe() {}\n"),
            (
                "Cargo.toml",
                lambda text: text.replace(
                    'pedantic = { level = "deny", priority = -1 }', 'pedantic = "warn"'
                ),
            ),
            (
                "src/lib.rs",
                lambda text: (
                    text + '\n#[expect(clippy::unwrap_used, reason = "x")]\nfn lint_probe() {}\n'
                ),
            ),
        ]
        for filename, mutate in mutations:
            path = root / filename
            original = path.read_text()
            path.write_text(mutate(original))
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
