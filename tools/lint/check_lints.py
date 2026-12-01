"""Check lint standard v1 without third-party Python dependencies."""

import argparse
from collections import Counter
import io
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import tokenize
import tomllib

ROOT = Path(__file__).resolve().parents[2]
SKIP = {"target", ".git", "node_modules", ".codegraph"}
EXPECTED = {'.cargo/config.toml': '[env]\nCLIPPY_CONF_DIR = { value = "tools/lint", relative = true }\n', 'tools/lint/clippy.toml': 'cognitive-complexity-threshold = 20\ntoo-many-lines-threshold = 80\ntoo-many-arguments-threshold = 8\nallow-unwrap-in-tests = true\nallow-expect-in-tests = true\nallow-panic-in-tests = true\nallow-indexing-slicing-in-tests = true\nallow-print-in-tests = true\n', 'tools/lint/ruff.toml': 'line-length = 100\n\n[lint]\nselect = ["ALL"]\nignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", "CPY001", "INP001", "S101", "T201"]\n', 'tools/lint/clang-tidy.yaml': "Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,readability-*,-bugprone-easily-swappable-parameters,-readability-identifier-length,-readability-magic-numbers,-readability-math-missing-parentheses,-readability-uppercase-literal-suffix,-cert-err33-c,-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'\nWarningsAsErrors: '*'\nHeaderFilterRegex: 'capi/'\nCheckOptions:\n  readability-function-cognitive-complexity.Threshold: 20\n  readability-function-size.LineThreshold: 80\n", 'tools/lint/tsconfig.lint.json': '{"compilerOptions":{"strict":true,"allowJs":true,"checkJs":true,"noEmit":true,"noUnusedLocals":true,"noUnusedParameters":true,"noImplicitReturns":true,"noFallthroughCasesInSwitch":true,"exactOptionalPropertyTypes":true,"noImplicitOverride":true,"target":"es2022","lib":["es2022","dom"],"module":"nodenext","moduleResolution":"nodenext","types":[]},\n"include":["../../wasm/js/*.js","../../wasm/js/*.d.ts"]}\n'}
RUST = "missing_docs missing_debug_implementations unreachable_pub trivial_casts trivial_numeric_casts unused_qualifications unsafe_op_in_unsafe_fn".split()
CLIPPY = "allow_attributes allow_attributes_without_reason cognitive_complexity dbg_macro expect_used float_cmp_const indexing_slicing lossy_float_literal multiple_unsafe_ops_per_block panic print_stderr print_stdout std_instead_of_core todo undocumented_unsafe_blocks unimplemented unreachable unwrap_used".split()
GROUP = {"level": "deny", "priority": -1}


def files(root):
    """Walk source files, pruning build and dependency directories."""
    for item in sorted(root.iterdir()):
        if item.name in SKIP or item.is_symlink():
            continue
        if item.is_dir():
            yield from files(item)
        elif item.is_file():
            yield item


def normalized(text):
    """Ignore blank and full-line comments in configuration text."""
    return [line.strip() for line in text.splitlines() if line.strip() and not line.lstrip().startswith("#")]


def attributes(text):
    """Extract Rust attributes while skipping comments and string literals."""
    token = re.compile(r'//[^\n]*|/\*|r(#*)"|"|#!?\s*\[')
    i = 0
    while match := token.search(text, i):
        i = match.end()
        value = match.group()
        if value.startswith("//"):
            continue
        if value == "/*":
            depth = 1
            while depth and i < len(text):
                nested = re.search(r"/\*|\*/", text[i:])
                if nested is None:
                    i = len(text)
                    break
                depth += 1 if nested.group() == "/*" else -1
                i += nested.end()
        elif value.startswith('r'):
            end = text.find('"' + match.group(1), i)
            i = len(text) if end < 0 else end + 1 + len(match.group(1))
        elif value == '"':
            string = re.match(r'(?:[^"\\]|\\.)*"', text[i:], re.DOTALL)
            i = i + string.end() if string else len(text)
        else:
            start = i
            depth = 1
            quoted = False
            while i < len(text) and depth:
                char = text[i]
                if char == "\\" and quoted:
                    i += 2
                    continue
                if char == '"':
                    quoted = not quoted
                elif not quoted:
                    depth += (char == "[") - (char == "]")
                i += 1
            yield text[start:i - 1]


def exception_count(text):
    """Count expected lint names and C-style suppression markers."""
    count = 0
    for attr in attributes(text):
        for match in re.finditer(r"\bexpect\s*\((.*?)\)", attr, re.DOTALL):
            names = match.group(1).split("reason", 1)[0]
            count += len([name for name in names.split(",") if name.strip()])
    count += len(re.findall(r"\bNOLINT(?:NEXTLINE)?\b|\bcppcheck-suppress\b|//\s*nolint:", text))
    return count


def ruff_pairs(root):
    """Get unsuppressed Python findings with the strict configuration."""
    sources = [str(p.relative_to(root)) for p in files(root) if p.suffix == ".py" and p.relative_to(root).parts[0] in {"tools", "tests"}]
    result = subprocess.run(["ruff", "check", "--config", "tools/lint/ruff.toml", "--output-format", "json", *sources], cwd=root, capture_output=True, text=True, check=False)
    if result.returncode not in {0, 1}:
        raise ValueError("ruff failed: " + result.stderr.strip())
    return {(Path(item["filename"]).relative_to(root).as_posix(), item["code"]) for item in json.loads(result.stdout)}


def validate(root, *, run_ruff=True):
    """Return all standard violations and the baseline exception total."""
    faults = []
    def fault(path, message):
        faults.append(f"check_lints: {path}: {message}")
    def read(path):
        return (root / path).read_text(encoding="utf-8")
    def toml(path):
        return tomllib.loads(read(path))
    try:
        manifest = toml("Cargo.toml")
        expected = {"rust": {"rust_2018_idioms": GROUP, **dict.fromkeys(RUST, "deny")}, "clippy": {"all": GROUP, "pedantic": GROUP, "many_single_char_names": "allow", **dict.fromkeys(CLIPPY, "deny")}}
        if manifest.get("workspace", {}).get("lints") != expected:
            fault("Cargo.toml", "workspace lint tables differ from standard v1")
        members = manifest["workspace"].get("members", [])
        manifests = [root / "Cargo.toml"]
        for member in members:
            manifests.extend(p / "Cargo.toml" for p in root.glob(member))
        for path in manifests:
            if tomllib.loads(path.read_text()).get("lints") != {"workspace": True}:
                fault(path.relative_to(root), "must inherit workspace lints without overrides")
        if "#![forbid(unsafe_code)]" not in read("src/lib.rs"):
            fault("src/lib.rs", "missing unsafe_code forbid")
        for path, expected_text in EXPECTED.items():
            actual = read(path)
            if path.endswith(".json"):
                equal = json.loads(actual) == json.loads(expected_text)
            else:
                equal = normalized(actual) == normalized(expected_text)
            if not equal:
                fault(path, "configuration differs from standard v1")
        counts = {}
        for path in files(root):
            if path.suffix not in {".rs", ".py", ".c", ".h", ".cc", ".cpp", ".hpp", ".js", ".mjs", ".ts", ".go"}:
                continue
            name = path.relative_to(root).as_posix()
            text = path.read_text(encoding="utf-8")
            if path.suffix == ".rs":
                for attr in attributes(text):
                    if re.search(r"\ballow\s*\(", attr):
                        fault(name, "allow lint attribute is forbidden")
                    for match in re.finditer(r"\bexpect\s*\((.*?)\)", attr, re.DOTALL):
                        if not re.search(r'reason\s*=\s*"', match.group(1)):
                            fault(name, "expect attribute requires a reason")
            if path.suffix == ".py":
                for token in tokenize.generate_tokens(io.StringIO(text).readline):
                    if token.type == tokenize.COMMENT and re.search(r"#\s*noqa\b", token.string, re.IGNORECASE):
                        fault(name, "noqa comment is forbidden")
            count = exception_count(text) if path.suffix != ".py" else 0
            if count:
                counts[name] = count
        baseline = {}
        for line in read("tools/lint/baseline.txt").splitlines():
            if not line.strip() or line.lstrip().startswith("#"):
                continue
            name, number = line.split()
            if name in baseline or int(number) <= 0:
                fault("tools/lint/baseline.txt", "duplicate or nonpositive entry")
            baseline[name] = int(number)
        for name in sorted(counts.keys() | baseline.keys()):
            if counts.get(name, 0) != baseline.get(name, 0):
                fault(name, "exception count differs from baseline")
        python_baseline = toml("tools/lint/ruff-baseline.toml")
        if set(python_baseline) != {"extend", "lint"} or python_baseline["extend"] != "ruff.toml" or set(python_baseline["lint"]) != {"extend-per-file-ignores"}:
            fault("tools/lint/ruff-baseline.toml", "unexpected baseline settings")
        else:
            pairs = {(name, code) for name, codes in python_baseline["lint"]["extend-per-file-ignores"].items() for code in codes}
            if run_ruff and shutil.which("ruff") and pairs != ruff_pairs(root):
                fault("tools/lint/ruff-baseline.toml", "file/code pairs differ from strict ruff findings")
        return faults, sum(baseline.values())
    except (OSError, ValueError, KeyError, tokenize.TokenError) as error:
        fault("configuration", str(error))
        return faults, 0


def self_test(root):
    """Given a valid copy, reject independent policy mutations."""
    with tempfile.TemporaryDirectory(prefix="orthopoly-lints-") as directory:
        copy = Path(directory) / "repo"
        shutil.copytree(root, copy, ignore=lambda _path, names: [name for name in names if name in SKIP])
        faults, _ = validate(copy)
        if faults:
            return faults
        mutations = [
            ("src/lib.rs", lambda text: text + "\n#[allow(dead_code)]\nfn lint_probe() {}\n"),
            ("Cargo.toml", lambda text: text.replace('pedantic = { level = "deny", priority = -1 }', 'pedantic = "warn"')),
            ("src/lib.rs", lambda text: text + '\n#[expect(clippy::unwrap_used, reason = "x")]\nfn lint_probe() {}\n'),
        ]
        for path, mutate in mutations:
            target = copy / path
            original = target.read_text()
            target.write_text(mutate(original))
            failures, _ = validate(copy, run_ruff=False)
            target.write_text(original)
            if not failures:
                return [f"check_lints: {path}: self-test accepted a policy mutation"]
    return []


def main():
    """Validate this checkout and optionally run isolated mutation tests."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    faults, total = validate(ROOT)
    if not faults and args.self_test:
        faults = self_test(ROOT)
    for message in faults:
        print(message)
    if faults:
        return 1
    print(f"lint standard v1: ok, {total} baseline exceptions")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
