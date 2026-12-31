#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH:$HOME/.local/rlang/bin:$HOME/.local/go/bin:$HOME/go/bin"
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  export PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
fi
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/perl5/bin:$PATH"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
cd "$(dirname "$0")/.."
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
# Check the complete list before any build; report every missing prerequisite together.
check_tools() {
  local tool name found sources installed py_inc line msrv missing=0
  for tool in "$@"; do
    found=0
    name="$tool"
    case "$tool" in
      target:*)
        name="Rust target ${tool#target:}"
        if command -v rustup >/dev/null 2>&1; then
          installed=$(rustup target list --installed 2>/dev/null) || installed=
          case $'\n'"$installed"$'\n' in *$'\n'"${tool#target:}"$'\n'*) found=1 ;; esac
        fi ;;
      python:*)
        name="Python module ${tool#python:}"
        if command -v python3 >/dev/null 2>&1; then
          python3 -c "import ${tool#python:}" >/dev/null 2>&1 && found=1
        fi ;;
      perl:*)
        name="Perl module ${tool#perl:}"
        if command -v perl >/dev/null 2>&1; then
          perl -e "use ${tool#perl:}; 1" >/dev/null 2>&1 && found=1
        fi ;;
      r:*)
        name="R package ${tool#r:}"
        if command -v Rscript >/dev/null 2>&1; then
          Rscript -e "quit(status = if (requireNamespace('${tool#r:}', quietly = TRUE)) 0 else 1)" >/dev/null 2>&1 && found=1
        fi ;;
      js:*)
        name="JavaScript package ${tool#js:}"
        [ -d "$JS_TOOLS/node_modules/${tool#js:}" ] && found=1 ;;
      Python.h)
        if command -v python3 >/dev/null 2>&1; then
          py_inc=$(python3 -c 'import sysconfig; print(sysconfig.get_paths()["include"])') || py_inc=
          [ -f "$py_inc/Python.h" ] && found=1
        fi ;;
      rustfmt|clippy)
        if command -v cargo >/dev/null 2>&1; then
          if [ "$tool" = rustfmt ]; then
            cargo fmt --version >/dev/null 2>&1 && found=1
          else
            cargo clippy --version >/dev/null 2>&1 && found=1
          fi
        fi ;;
      msrv)
        msrv=
        while IFS= read -r line; do
          if [[ "$line" =~ ^rust-version\ =\ \"([^\"]+)\" ]]; then msrv="${BASH_REMATCH[1]}.0"; break; fi
        done < Cargo.toml
        name="Rust toolchain $msrv"
        if command -v rustup >/dev/null 2>&1; then
          installed=$(rustup toolchain list 2>/dev/null) || installed=
          case $'\n'"$installed" in *$'\n'"$msrv-"*) found=1 ;; esac
        fi ;;
      AUnit)
        if command -v AUnit >/dev/null 2>&1; then
          AUnit >/dev/null 2>&1 && found=1
        elif command -v gprls >/dev/null 2>&1; then
          sources=$(gprls -P aunit -v -s 2>/dev/null) || sources=
          [[ "$sources" == */aunit/* ]] && found=1
        fi ;;
      /usr/aarch64-linux-gnu) [ -d "$tool" ] && found=1 ;;
      *) command -v "$tool" >/dev/null 2>&1 && found=1 ;;
    esac
    if [ "$found" -eq 0 ]; then
      printf 'MISSING TOOL: %s\n' "$name" >&2
      missing=1
    fi
  done
  return "$missing"
}
require_tool() { check_tools "$@" || exit 1; }
require_target() { check_tools "target:$1" || exit 1; }

require_tool aarch64-linux-gnu-gcc c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint gnat gprbuild gprls gnatformat gnatcheck gnatprove AUnit maturin node dotnet javac java javadoc python3 qemu-aarch64 R Rscript ruff rustup staticcheck tsc \
  gfortran fpm cobc perl podchecker perlcritic perltidy prove make mkoctfile octave \
  mh_style mh_lint mh_metric eslint prettier x86_64-w64-mingw32-gcc wine \
  bash sh git find sort sed grep awk cat cmp cp diff dirname env head tail mkdir mktemp mv tar readlink realpath nice rm ls \
  python:pytest python:setuptools python:wheel python:pip python:venv Python.h \
  'perl:FFI::Platypus 2.00' perl:Test2::V0 perl:Perl::Tidy r:testthat r:codetools \
  js:typescript-eslint js:@types/node rustfmt clippy msrv /usr/aarch64-linux-gnu \
  target:aarch64-unknown-linux-gnu target:thumbv7em-none-eabihf target:wasm32-unknown-unknown target:x86_64-pc-windows-gnu
# Only packages present in this checkout need their language tools.
LANGUAGE_TOOLS=()
[ ! -f kotlin/gate.sh ] || LANGUAGE_TOOLS+=(kotlinc)
[ ! -f php/gate.sh ] || LANGUAGE_TOOLS+=(php)
[ ! -f swift/gate.sh ] || LANGUAGE_TOOLS+=(swift)
require_tool "${LANGUAGE_TOOLS[@]}"

# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
J="-j 2"


step() { printf '\n== %s\n' "$*"; }

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "basics: files, one version, workflows, links, words, package (standard-library check)"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py
step "vendored core copy matches its SNAPSHOT (standard-library check)"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py

step "NOTICE has the licence texts of the compiled crates (standard-library check)"
python3 -I tools/third_party_notices.py --check

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
node .github/workflows/gate-prerequisites.mjs --check-workflows .github/workflows
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "npm.yml publishes only on an npm-v tag, in environment npm; a manual run is a dry run"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "wheels.yml publishes only on a py-v tag, through PyPI trusted publishing (standard-library check)"
python3 -I - <<'PY'
import re
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit(f"wheels.yml: {message}")


text = Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
lines = text.splitlines()
require(re.search(r"^  push:\s*$", text, re.M) is not None, "push trigger is missing")
triggers = re.findall(r"^    tags: \[(.*)\]\s*$", text, re.M)
require(triggers == ["'py-v*'"], "the only tag trigger must be 'py-v*'")
require(re.search(r"^  workflow_dispatch:\s*$", text, re.M) is not None, "workflow_dispatch trigger is missing")
jobs = {}
current = None
for line in lines:
    job = re.fullmatch(r"  (\w[\w-]*):", line)
    if job:
        current = job[1]
        jobs[current] = []
    elif current is not None:
        jobs[current].append(line)
require("publish" in jobs, "publish job is missing")
publish = "\n".join(jobs["publish"])
require(re.search(r"^    needs: wheels\s*$", publish, re.M) is not None, "publish must need the build job wheels")
require("if: startsWith(github.ref, 'refs/tags/py-v')" in publish, "publish must run only on refs/tags/py-v")
require(re.search(r"^      name: pypi\s*$", publish, re.M) is not None, "publish environment must be pypi")
require(re.search(r"^      url: https://pypi\.org/p/pyrmathorthopoly\s*$", publish, re.M) is not None,
        "publish environment url must be https://pypi.org/p/pyrmathorthopoly")
require("pypa/gh-action-pypi-publish@" in publish, "publish must use pypa/gh-action-pypi-publish")
require("GITHUB_REF_NAME" in publish and "python/pyproject.toml" in publish and "exit 1" in publish,
        "publish must check the version against the tag and fail on a mismatch")
require("pyrmathorthopoly-*" in publish, "publish must check that dist files start with pyrmathorthopoly-")
require(len(re.findall(r"id-token: write", text)) == 1, "id-token: write must appear only once")
require("id-token: write" in publish, "id-token: write must be in publish")
for name, body in jobs.items():
    if name != "publish":
        require("id-token" not in "\n".join(body), f"job {name} may not request id-token")
for line in lines:
    if re.match(r"^\s*(?:-\s*)?uses\s*:", line):
        require(re.fullmatch(r"\s*(?:-\s*)?uses: [\w.-]+/[\w.-]+(?:/[\w./-]+)?@[a-fA-F0-9]{40} # \S.*", line),
                f"action is not pinned to a 40-hex commit: {line.strip()}")
print("wheels.yml: publish job, trigger, version check and pins are in place")
PY

step "python/pyproject.toml has the version of the root Cargo.toml (standard-library check)"
python3 -I tools/check_versions.py --self-test
python3 -I tools/check_versions.py

step "function coverage: each C function in COBOL, Fortran and R or listed with a reason"
python3 -I tools/check_function_coverage.py --self-test
python3 -I tools/check_function_coverage.py

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY'
import json
from pathlib import Path
import re


def require(condition, message):
    if not condition:
        raise SystemExit(message)


cff = Path("CITATION.cff").read_text(encoding="utf-8")
# Read the seed's top-level scalar fields without a YAML dependency.
fields = {}
for line in cff.splitlines():
    scalar = re.fullmatch(r"([a-z-]+):\s*(.*?)\s*", line)
    if scalar:
        key, value = scalar.groups()
        require(key not in fields, f"CITATION.cff: duplicate {key}")
        fields[key] = value
    owner = re.fullmatch(r"\s*(?:-\s*)?(orcid|doi|date-released):\s*(.*?)\s*", line)
    if owner:
        require(owner[2] == '""', f"CITATION.cff: {owner[1]} must be absent or an empty string")
require(fields.get("cff-version") == "1.2.0", "CITATION.cff: cff-version must be 1.2.0")
require(fields.get("license") == '"MIT OR Apache-2.0"', "CITATION.cff: invalid license")
title = fields.get("title", "")
if title.startswith('"'):
    title = json.loads(title)
require(isinstance(title, str) and bool(title.strip()), "CITATION.cff: title is required")

metadata = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
require(isinstance(metadata, dict), ".zenodo.json: expected an object")
require(metadata.get("title") == title, ".zenodo.json: title must match CITATION.cff")
require(metadata.get("license") == "MIT OR Apache-2.0", ".zenodo.json: invalid license")
for field in ("doi", "publication_date"):
    require(metadata.get(field) == "", f".zenodo.json: {field} must be an empty string")
creators = metadata.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json: creators must be a nonempty list")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", ".zenodo.json: each creator orcid must be an empty string")
PY

step "crates.io package: file list and size"
python3 -I - <<'PY'
import os
import subprocess
import tarfile
import tempfile

BASE = ("Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
        "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff")
FOLDERS = ("src/", "tests/", "examples/", "benches/")
# Extra paths of the Cargo.toml include list; a path that ends in / is a folder.
EXTRA = ()
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000

run = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                     capture_output=True, text=True, check=False)
if run.returncode != 0:
    raise SystemExit(f"crates.io package: cargo package --list failed ({run.returncode}): {run.stderr.strip()}")
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]


def allowed(path):
    if path in BASE or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


for path in paths:
    if not allowed(path):
        raise SystemExit(f"crates.io package: path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        raise SystemExit(f"crates.io package: required file missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if os.path.isfile(path):
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    raise SystemExit(f"crates.io package: archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY

step "crates.io package: unpack the .crate file and run its tests with no python3, node or git"
python3 -I - <<'PY' || fail "package test failed"
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

repo = os.getcwd()
target = os.path.join(repo, "target", "package-test")
for old in glob.glob(os.path.join(repo, "target", "package", "ricemath-orthopoly-*.crate")):
    os.remove(old)
run = subprocess.run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline", "--exclude-lockfile"],
                     capture_output=True, text=True, check=False)
if run.returncode != 0:
    raise SystemExit(f"package test: cargo package failed ({run.returncode}): {run.stderr.strip()}")
crates = glob.glob(os.path.join(repo, "target", "package", "ricemath-orthopoly-*.crate"))
if len(crates) != 1:
    raise SystemExit(f"package test: expected exactly one .crate file, found {len(crates)}")
work = tempfile.mkdtemp(prefix="orthopoly-package-")
try:
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(work, filter="data")
    dirs = glob.glob(os.path.join(work, "ricemath-orthopoly-*"))
    if len(dirs) != 1:
        raise SystemExit("package test: the .crate file holds no single package folder")
    # A thin PATH: links to the build tools, and stubs that end with 127.
    bin_dir = os.path.join(work, "bin")
    os.mkdir(bin_dir)
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found is None:
            if tool in ("cargo", "rustc", "cc"):
                raise SystemExit(f"package test: required tool {tool} is missing")
            continue
        os.symlink(found, os.path.join(bin_dir, tool))
    for tool in ("python3", "node", "git"):
        path = os.path.join(bin_dir, tool)
        with open(path, "w") as stub:
            stub.write(f"#!/bin/sh\necho '{tool} is not available in the package test' >&2\nexit 127\n")
        os.chmod(path, 0o755)
    env = dict(os.environ, PATH=bin_dir, CARGO_TARGET_DIR=target)
    env.pop("RICEMATH_REPO_TESTS", None)
    # Test binaries hold the folder of the package in env!(CARGO_MANIFEST_DIR); cargo reuses them for a
    # new folder, so drop the old build of this package first.
    # (cargo clean -p does not drop them for a new folder, so remove the whole build folder.)
    shutil.rmtree(target, ignore_errors=True)
    # Offline, ricemath-core 0.1.3 is not in the registry index: use the vendored copy, as the workspace does.
    patch = 'patch.crates-io.ricemath-core.path="' + os.path.join(repo, "vendor", "generated", "num-core") + '"'
    test = subprocess.run(["cargo", "test", "--offline", "--config", patch], cwd=dirs[0], env=env,
                          capture_output=True, text=True, check=False)
    if test.returncode != 0:
        sys.stdout.write(test.stdout[-20000:])
        sys.stderr.write(test.stderr[-20000:])
        raise SystemExit(f"package test: cargo test failed ({test.returncode})")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", test.stdout))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        raise SystemExit("package test: no test ran")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public routine is in a spec, each spec names a routine module (standard-library check)"
python3 -I tools/check_specs.py
step "each public function shows its sources and its method (or is in the gap list)"
python3 -I tools/bibliography.py --check

step "each function the uncertainty scope page puts in scope has a _u and _propagate form in the C headers"
python3 -I tools/check_uncertainty_scope.py --self-test
python3 -I tools/check_uncertainty_scope.py

step "cargo fmt --check"
cargo fmt --all --check

step "minimum Rust version workspace library check"
MSRV=$(sed -n 's/^rust-version = "\([0-9.]*\)"$/\1/p' Cargo.toml)
MSRV_TOOLCHAIN="${MSRV}.0"
if rustup toolchain list | grep -q "^${MSRV_TOOLCHAIN}-"; then
  RUSTUP_TOOLCHAIN="$MSRV_TOOLCHAIN" CARGO_TARGET_DIR=target/msrv cargo check --offline --locked --release --workspace --lib
else
  printf 'MISSING TOOL: Rust toolchain %s\n' "$MSRV_TOOLCHAIN" >&2
  exit 1
fi

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "every public function has Usage, Examples, See also (and Errors) rustdoc sections"
python3 -I tools/lint/check_fn_docs.py
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort)
if [ -z "$C_FILES" ]; then echo "No C files in this checkout"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC;
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES;
fi
step "JavaScript lint v1"
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true); do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'; b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort);
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

# The gate needs every program: a missing one fails the tests, it does not skip them.
export RICEMATH_REPO_TESTS=1
step "cargo test"
cargo test --offline --locked $J --workspace

step "COBOL: each function with an uncertainty form has a -U entry in cobol/"
cargo test --offline --locked $J --test cobol_uncertain_coverage

step "validation report matches committed output"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf


step "SIMD feature: clippy and tests with --features simd"
cargo clippy --offline --locked $J -p ricemath-orthopoly --all-targets --features simd -- -D warnings
cargo test --offline --locked $J -p ricemath-orthopoly --features simd
cargo build --offline --locked $J -p ricemath-orthopoly --no-default-features --features simd

step "SIMD: batch tests with the scalar kernel forced"
RICEMATH_ORTHOPOLY_BATCH_KERNEL=scalar cargo test --offline --locked $J -p ricemath-orthopoly --features simd --test batch --test batch_kernels

step "SIMD: aarch64 NEON kernels pass clippy and build without std (aarch64-unknown-linux-gnu)"
cargo clippy --offline --locked $J -p ricemath-orthopoly --features simd --target aarch64-unknown-linux-gnu --all-targets -- -D warnings
cargo build --offline --locked $J -p ricemath-orthopoly --features simd --lib --no-default-features --target aarch64-unknown-linux-gnu

step "SIMD: aarch64 batch tests under qemu-user"
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu" cargo test --offline --locked $J -p ricemath-orthopoly --features simd --target aarch64-unknown-linux-gnu --lib --test batch --test batch_kernels

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-orthopoly-capi
mkdir -p target/capi

step "C library: header is valid C99"
printf '#include "ricemath_orthopoly.h"\n' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -

step "C library: header is valid C++11"
printf '#include "ricemath_orthopoly.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_orthopoly_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_orthopoly_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_orthopoly_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marked = 1; next }
  marked && $0 == "```text" { output = 1; next }
  output && $0 == "```" { exit }
  output { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "C library: parts list, pkg-config file and an example built with its flags"
SBOM_TMP=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-orthopoly-capi "$SBOM_TMP/capi.cdx.json"
test -s "$SBOM_TMP/capi.cdx.json"
PKG_TMP=$(mktemp -d)
mkdir -p "$PKG_TMP/include" "$PKG_TMP/lib"
cp capi/include/*.h "$PKG_TMP/include/"
cp target/release/libricemath_orthopoly_capi.so "$PKG_TMP/lib/"
python3 -I tools/c_pkg_config.py "$PKG_TMP" ricemath_orthopoly_capi
export PKG_CONFIG_PATH="$PKG_TMP/lib/pkgconfig"
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c $(pkg-config --cflags --libs ricemath_orthopoly_capi) -o "$PKG_TMP/example"
LD_LIBRARY_PATH="$PKG_TMP/lib" "$PKG_TMP/example" > "$PKG_TMP/example.actual"
diff -u target/capi/example.expected "$PKG_TMP/example.actual"
unset PKG_CONFIG_PATH

step "Fortran: module builds over the C library; tests replay the fixtures; example output as in fortran/README.md"
for ftool in gfortran fpm; do require_tool "$ftool"; done
FORTRAN_LIB="$PWD/target/release"
(
  cd fortran
  export LD_LIBRARY_PATH="$FORTRAN_LIB${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
  fpm test --link-flag "-L$FORTRAN_LIB" -- ../tests/fixtures
  fpm run --example demo --link-flag "-L$FORTRAN_LIB" > ../target/capi/fortran-demo.actual
)
awk '
  $0 == "<!-- expected output of fortran/example/demo.f90 -->" { marked = 1; next }
  marked && $0 == "```text" { output = 1; next }
  output && $0 == "```" { exit }
  output { print }
' fortran/README.md > target/capi/fortran-demo.expected
test -s target/capi/fortran-demo.expected
diff -u target/capi/fortran-demo.expected target/capi/fortran-demo.actual

step "COBOL: tests of cobol/tests build over the C library and replay the fixtures; examples print their recorded output"
require_tool cobc
mkdir -p target/cobol
for cobsrc in cobol/tests/*.cob; do
  cobname=$(basename "$cobsrc" .cob)
  cobc -x -free -static -Wall -I cobol/copy -o "target/cobol/$cobname" "$cobsrc" target/release/libricemath_orthopoly_capi.a -lm -lpthread -ldl
  "target/cobol/$cobname" tests/fixtures
done
for cobex in example uncertain error; do
  cobc -x -free -static -I cobol/copy -o "target/cobol/ex-$cobex" "cobol/examples/$cobex.cob" target/release/libricemath_orthopoly_capi.a -lm -lpthread -ldl
  "target/cobol/ex-$cobex" > "target/cobol/ex-$cobex.actual"
  diff -u "cobol/examples/$cobex.out" "target/cobol/ex-$cobex.actual"
done

step "WebAssembly: module builds; wrapper smoke test and types check under Node"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-orthopoly-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_orthopoly_wasm.wasm target/wasm/ricemath_orthopoly_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_orthopoly_wasm.wasm
node wasm/tests/smoke.mjs target/wasm/ricemath_orthopoly_wasm.wasm
node wasm/tests/measured.mjs target/wasm/ricemath_orthopoly_wasm.wasm
RICEMATH_ORTHOPOLY_WASM="$PWD/target/wasm/ricemath_orthopoly_wasm.wasm" node --test wasm/tests/readme.mjs

step "WebAssembly: fixture replay under Node, same bits as the Rust core (f64 and f32)"
cargo run --offline --locked $J --quiet --release -p ricemath-orthopoly-wasm --example fixture_results > target/wasm/fixture_results.tsv
cargo run --offline --locked $J --quiet --release -p ricemath-orthopoly-wasm --example special_results > target/wasm/special_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_orthopoly_wasm.wasm target/wasm/special_results.tsv < target/wasm/fixture_results.tsv

step "WebAssembly: example of docs/wasm.md, output as in the document"
  node wasm/js/example.mjs target/wasm/ricemath_orthopoly_wasm.wasm > target/wasm/example.actual
  awk '
    $0 == "<!-- expected output of wasm/js/example.mjs -->" { marked = 1; next }
    marked && $0 == "```text" { output = 1; next }
    output && $0 == "```" { exit }
    output { print }
  ' docs/wasm.md > target/wasm/example.expected
  test -s target/wasm/example.expected
  diff -u target/wasm/example.expected target/wasm/example.actual

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
# Keep validation caches writable when the home directory is read-only.
export XDG_CACHE_HOME="$PWD/target/cache"
export GOCACHE="$XDG_CACHE_HOME/go-build"
export GOLANGCI_LINT_CACHE="$XDG_CACHE_HOME/golangci-lint"
mkdir -p "$XDG_CACHE_HOME" "$GOCACHE" "$GOLANGCI_LINT_CACHE"

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for copy in go/testdata/fixtures/*; do
  orig="tests/fixtures/$(basename "$copy")"
  cmp -s "$copy" "$orig" || fail "fixture copy differs: $copy and $orig"
done
step "Go: tests with the race detector, benchmarks once"
  (cd go && CGO_ENABLED=1 go test -race -tags ricemath_capi -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar --output="$tmp/go.tar" HEAD go
tar -xf "$tmp/go.tar" -C "$tmp"
(
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/orthopoly
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$tmp"

step "Ada: build with warnings as errors"
export ADA_BUILD_DIR="$PWD/target/ada"
nice -n 10 gprbuild -p -j2 -P ada/ricemath_orthopoly.gpr
step "Ada: gnatformat --check"
gnatformat --check ada/src/*.ad? ada/tests/*.ad?
step "Ada: gnatprove level 2, silver"
prove_path="$PATH"
for alire_gnat in "${HOME:-/nonexistent}"/.local/share/alire/toolchains/gnat_native_*/bin /home/*/.local/share/alire/toolchains/gnat_native_*/bin; do
  # gnatprove needs a GNAT of its own version; a older system GNAT makes it fail.
  if [ -x "$alire_gnat/gnat" ]; then prove_path="$alire_gnat:$PATH"; fi
done
PATH="$prove_path" nice -n 10 gnatprove -P ada/ricemath_orthopoly.gpr -j2 --level=2 --mode=silver --warnings=error --checks-as-errors=on --timeout=5 --counterexamples=off
step "Ada: AUnit tests for Float and Long_Float"
nice -n 10 gprbuild -p -j2 -eI3 -P ada/tests/tests.gpr run_tests.adb
target/ada/bin/run_tests
step "Ada: build output stays outside ada/"
if find ada -type f \( -name '*.o' -o -name '*.ali' -o -name '*.a' -o -name '*.lexch' \) | grep -q .; then
  fail "Ada build output found under ada/"
fi

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet --release -p ricemath-orthopoly-wasm --example fixture_results > target/python/fixture_results.tsv
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ORTHOPOLY_LIB="$PWD/target/release/libricemath_orthopoly_capi.so" RICEMATH_ORTHOPOLY_TRANSCRIPT="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: wheel build (maturin, pyo3 module), install and replay"
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
python3 -c 'import shutil; [shutil.rmtree(p, ignore_errors=True) for p in ("target/wheels", "target/wheel-venv", "target/wheel-run")]'
CARGO_TARGET_DIR="$PWD/target/pyo3" maturin build --offline --locked --release -m python/pyo3/Cargo.toml -i python3 -o target/wheels
python3 -I - <<'PY' || fail "wheel check failed"
import pathlib, sys, zipfile
wheels = sorted(pathlib.Path("target/wheels").glob("*.whl"))
names = [w.name for w in wheels]
if len(wheels) != 1 or not names[0].startswith("pyrmathorthopoly-0.1.2-cp311-abi3-") or names[0].endswith("-any.whl"):
  sys.exit(f"expected one pyrmathorthopoly-0.1.2-cp311-abi3-<platform> wheel, found {names}")
content = zipfile.ZipFile(wheels[0]).namelist()
if not any(n.startswith("pyrmathorthopoly/_native_pyo3.") and n.endswith((".so", ".pyd")) for n in content):
  sys.exit(f"{names[0]} holds no compiled module pyrmathorthopoly/_native_pyo3")
if "pyrmathorthopoly/_ctypes_api.py" not in content:
  sys.exit(f"{names[0]} holds no ctypes fallback layer")
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
  member = "pyrmathorthopoly-0.1.2.dist-info/licenses/" + name
  if member not in content or zipfile.ZipFile(wheels[0]).read(member) != pathlib.Path(name).read_bytes():
    sys.exit(f"{names[0]} does not carry {name} equal to the root file")
print(names[0])
PY
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install -q --no-deps --no-index target/wheels/pyrmathorthopoly-0.1.2-cp311-abi3-*.whl
mkdir -p target/wheel-run
(
  root=$PWD; cd target/wheel-run
  env -u RICEMATH_ORTHOPOLY_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 "$root/target/wheel-venv/bin/python" -c 'import pyrmathorthopoly as p, sys; f = p._native_pyo3.__file__; print(p.BACKEND, f); sys.exit(0 if "wheel-venv" in f and p.BACKEND == "pyo3" and p.legendre_p is p._native_pyo3.legendre_p else "the installed compiled module is not in use")'
  env -u RICEMATH_ORTHOPOLY_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 RICEMATH_ORTHOPOLY_TRANSCRIPT="$root/target/python/fixture_results.tsv" "$root/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider "$root/python/tests/test_replay.py"
)

step "Python: pyo3 package (python/pyo3): fmt, clippy, build, wheel, tests"
(
  export CARGO_TARGET_DIR="$PWD/target/pyo3"
  cargo fmt --manifest-path python/pyo3/Cargo.toml --check
  cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
  cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml
  python3 -c 'import shutil; shutil.rmtree("target/pyo3/wheels", ignore_errors=True); shutil.rmtree("target/pyo3/site", ignore_errors=True)'
  maturin build --offline --locked --release -m python/pyo3/Cargo.toml -i python3 -o target/pyo3/wheels
  python3 -I -m zipfile -e target/pyo3/wheels/*.whl target/pyo3/site
    PYTHONPATH="$PWD/target/pyo3/site:$PWD/python" PYTHONDONTWRITEBYTECODE=1 RICEMATH_ORTHOPOLY_LIB="$PWD/target/release/libricemath_orthopoly_capi.so" RICEMATH_ORTHOPOLY_TRANSCRIPT="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/pyo3/tests
    PYTHONPATH="$PWD/target/pyo3/site:$PWD/python" PYTHONDONTWRITEBYTECODE=1 RICEMATH_ORTHOPOLY_LIB="$PWD/target/release/libricemath_orthopoly_capi.so" python3 -m pytest -q -p no:cacheprovider python/tests/test_readme.py::test_example_outputs
)

step "Python: keep.rs lists every exported C function (tools/gen_keep.py --check)"
python3 -I tools/gen_keep.py --check || fail "python/pyo3/src/keep.rs is out of date: run tools/gen_keep.py"

step "Python: free-threaded feature checks with the normal Python"
CARGO_TARGET_DIR="$PWD/target/pyo3" cargo check --offline --locked --no-default-features --features free-threaded --manifest-path python/pyo3/Cargo.toml

step "Python: source package holds the sources and no built library, and installs with no C library"
python3 -c 'import shutil; shutil.rmtree("target/sdist-out", ignore_errors=True)'
bash tools/python/build_sdist.sh target/sdist-out
python3 -I - <<'PY' || fail "source package check failed"
import glob
import tarfile

names = tarfile.open(glob.glob("target/sdist-out/*.tar.gz")[0]).getnames()
base = names[0].split("/")[0]
need = ("src/lib.rs", "capi/src/lib.rs", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
        "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE")
missing = [n for n in need if f"{base}/{n}" not in names]
built = [n for n in names if n.lower().endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if missing or built:
    raise SystemExit(f"source package: missing {missing}, built files {built}")
print("source package:", len(names), "files, no built library")
PY
bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv

PATH="$HOME/perl5/bin:$PATH"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
PERL_FILES=$(find perl \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) 2>/dev/null | sort)
for tool in perl podchecker perlcritic perltidy prove; do
  require_tool "$tool"
done
perl -e 'use FFI::Platypus 2.00; 1' 2>/dev/null || { printf 'MISSING TOOL: Perl module FFI::Platypus 2.00\n' >&2; exit 1; }
perl -e 'use Test2::V0; 1' 2>/dev/null || { printf 'MISSING TOOL: Perl module Test2::V0\n' >&2; exit 1; }
step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do perl -Iperl/lib -c "$f"; done
for f in $(find perl -name '*.pm' | sort); do
  pod=$(podchecker -warnings -warnings "$f" 2>&1) || fail "podchecker: $pod"
  case $pod in *WARNING*) fail "podchecker: $pod" ;; esac
done
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if [ -n "$PERL_FILES" ] && grep -nE '## *no critic' $PERL_FILES | grep -vE '## *no critic \([A-Za-z]+::[A-Za-z:]+\) -- .+'; then
  fail "a no critic line needs a named policy and a ' -- ' reason"
fi
step "Perl: perltidy 20260826 -st shows no change"
perl -MPerl::Tidy -e 'exit($Perl::Tidy::VERSION eq "20260826" ? 0 : 1)' || fail "required Perl::Tidy version is 20260826"
for f in $PERL_FILES; do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done
step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-orthopoly-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-orthopoly-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_ORTHOPOLY_LIB="$PWD/target/release/libricemath_orthopoly_capi.so" RICEMATH_ORTHOPOLY_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
step "Perl: standalone tarball test outside the repository"
(
  perl_lib="$PWD/target/release/libricemath_orthopoly_capi.so"
  src_tmp=$(mktemp -d); out_tmp=$(mktemp -d)
  trap 'rm -rf "$src_tmp" "$out_tmp"' EXIT
  cp -R perl "$src_tmp/perl"
  (cd "$src_tmp/perl" && perl Makefile.PL && make distcheck && make dist)
  tar -xzf "$src_tmp/perl/Math-RiceMath-Orthopoly-v0.1.2.tar.gz" -C "$out_tmp"
  cd "$out_tmp/Math-RiceMath-Orthopoly-v0.1.2"
  unset RICEMATH_ORTHOPOLY_RESULTS
  perl Makefile.PL && RICEMATH_ORTHOPOLY_LIB="$perl_lib" make test
)

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
if grep -rnE 'mh:ignore_style|pragma Justify' matlab --include='*.m' | grep -vE 'mh:ignore_style -- .+|pragma Justify\(mh_metric, "[^"]+", "[^"]+"\);'; then
  fail "MATLAB lint exceptions need a reason"
fi
step "MATLAB: MEX gateway C lint"
require_tool mkoctfile
if :; then
  M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
  M_SYS=$(mkoctfile -p OCTINCLUDEDIR)
  M_WARN="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla"
  gcc -std=c99 $M_WARN -fanalyzer $M_INC -isystem "$M_SYS" -c matlab/src/mex_core.c -o /dev/null
  if command -v clang-tidy >/dev/null 2>&1; then
    clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_WARN $M_INC -isystem "$M_SYS"
  else require_tool clang-tidy; fi
  if command -v cppcheck >/dev/null 2>&1; then
    cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_INC -I "$M_SYS" --config-exclude="$M_SYS" matlab/src/mex_core.c
  else require_tool cppcheck; fi
fi
step "MATLAB: mkoctfile --mex build and Octave tests"
require_tool octave mkoctfile
if :; then
  cargo build --offline --locked $J --release -p ricemath-orthopoly-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_orthopoly_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_orthopoly_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-orthopoly-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_ORTHOPOLY_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
PATH="$JS_TOOLS/node_modules/.bin:$PATH"

for tool in eslint prettier tsc; do
  require_tool "$tool"
done
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "required package typescript-eslint is missing under $JS_TOOLS"
[ -d "$JS_TOOLS/node_modules/@types/node" ] || fail "required package @types/node is missing under $JS_TOOLS"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then node excel/tools/addin.mjs functions-json --check; fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'EXCEL_PY'
from pathlib import Path
import re

for path in sorted(Path("excel").rglob("*")):
    if path.suffix not in {".ts", ".js", ".mjs"}:
        continue
    for line_number, line in enumerate(path.read_text().splitlines(), 1):
        if "eslint-disable" in line and not re.fullmatch(
            r"\s*// eslint-disable-next-line [@\w/.-]+ -- \S.*", line
        ):
            raise SystemExit(f"{path}:{line_number}: lint exception needs a named rule and ' -- ' reason")
EXCEL_PY
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then node excel/tools/addin.mjs check-manifest; fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_ORTHOPOLY_WASM="$PWD/target/wasm/ricemath_orthopoly_wasm.wasm" RICEMATH_ORTHOPOLY_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then node excel/tools/addin.mjs build target/excel/dist; fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_available() {
  require_tool "$XLL_CC"
  require_target "$XLL_TARGET"
}

XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
if xll_available; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-orthopoly-capi
fi
step "XLL: cross build with -Werror"
if xll_available; then
  mkdir -p target/xll
  XLL_LIB="target/$XLL_TARGET/release/libricemath_orthopoly_capi.a"
  XLL_NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-orthopoly-capi --crate-type staticlib -- --print native-static-libs 2>&1) || fail "XLL native library query failed"
  NATIVE=$(printf '%s\n' "$XLL_NATIVE" | sed -n 's/.*native-static-libs: //p' | tail -n 1)
  NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  "$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_orthopoly.xll
  "$XLL_CC" $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
fi
step "XLL: clang-tidy and cppcheck"
if xll_available; then
  XLL_SYS=$("$XLL_CC" -print-sysroot)
  XLL_INCLUDE="${XLL_SYS%/}/usr/x86_64-w64-mingw32/include"
  if [ ! -d "$XLL_INCLUDE" ]; then XLL_INCLUDE=/usr/x86_64-w64-mingw32/include; fi
  if command -v clang-tidy >/dev/null 2>&1; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_INCLUDE"
  else require_tool clang-tidy; fi
  if command -v cppcheck >/dev/null 2>&1; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -D_WIN64 -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
  else require_tool cppcheck; fi
fi
step "XLL: UDF harness under wine"
if xll_available; then
  if command -v wine >/dev/null 2>&1; then
    cargo run --offline --locked $J --quiet -p ricemath-orthopoly-wasm --example fixture_results > target/xll/fixture_results.tsv
    WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_orthopoly.xll target/xll/fixture_results.tsv tests/fixtures
  else require_tool wine; fi
fi

Rscript -e 'quit(status = if (requireNamespace("testthat", quietly = TRUE)) 0 else 1)' || { printf 'MISSING TOOL: R package testthat\n' >&2; exit 1; }
step "R: package build and testthat (r/)"
cargo build --offline --locked $J --release -p ricemath-orthopoly-capi
mkdir -p target/r
cargo run --offline --locked $J --quiet -p ricemath-orthopoly-wasm --example fixture_results > target/r/fixture_results.tsv
RICEMATH_ORTHOPOLY_TRANSCRIPT="$PWD/target/r/fixture_results.tsv" bash r/run-tests.sh

step "Java: javac, replay, coverage, errors and threads, javadoc (java/)"
cargo build --offline --locked $J --release -p ricemath-orthopoly-capi
rm -rf target/java
mkdir -p target/java/classes target/java/test target/java/doc
cargo run --offline --locked $J --quiet -p ricemath-orthopoly-wasm --example fixture_results > target/java/fixture_results.tsv
javac -Xlint:all -Werror --release 22 -d target/java/classes java/src/main/java/com/ricemath/orthopoly/*.java
javac -Xlint:all -Werror --release 22 -cp target/java/classes -d target/java/test java/src/test/java/com/ricemath/orthopoly/*.java
JAVA_RUN="java --enable-native-access=ALL-UNNAMED -Dricemath.orthopoly.lib=$PWD/target/release/libricemath_orthopoly_capi.so -cp target/java/classes:target/java/test"
$JAVA_RUN com.ricemath.orthopoly.ReplayTest target/java/fixture_results.tsv
$JAVA_RUN com.ricemath.orthopoly.CoverageTest capi/include/ricemath_orthopoly.h java/README.md
$JAVA_RUN com.ricemath.orthopoly.SpecialTest tests/fixtures
$JAVA_RUN com.ricemath.orthopoly.ErrorThreadTest
$JAVA_RUN com.ricemath.orthopoly.UncertainTest
$JAVA_RUN com.ricemath.orthopoly.OverloadTest tests/data/uncertain_reference.tsv
JAVADOC_OUT=$(javadoc -Xdoclint:all -quiet --release 22 -d target/java/doc java/src/main/java/com/ricemath/orthopoly/*.java 2>&1) || { printf '%s\n' "$JAVADOC_OUT"; fail "javadoc failed"; }
if printf '%s' "$JAVADOC_OUT" | grep -qi 'warning'; then printf '%s\n' "$JAVADOC_OUT"; fail "javadoc gave a warning"; fi

step "Java: jar with the library for this platform, replay from the jar, pom.xml, maven.yml"
$JAVA_RUN com.ricemath.orthopoly.LoaderTest
case "$(uname -m)" in
  x86_64|amd64) JAR_ARCH=x86_64 ;;
  aarch64|arm64) JAR_ARCH=aarch64 ;;
  *) fail "unknown machine type for the Java jar: $(uname -m)" ;;
esac
JAR_PLATFORM="linux-$JAR_ARCH"
rm -rf target/java-jar
mkdir -p "target/java-jar/root/native/$JAR_PLATFORM"
cp -r target/java/classes/. target/java-jar/root/
cp target/release/libricemath_orthopoly_capi.so "target/java-jar/root/native/$JAR_PLATFORM/"
jar --create --file target/java-jar/ricemath-orthopoly.jar -C target/java-jar/root .
env -u RICEMATH_ORTHOPOLY_LIB -u LD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED -cp target/java-jar/ricemath-orthopoly.jar:target/java/test com.ricemath.orthopoly.ReplayTest target/java/fixture_results.tsv
python3 -I - <<'PY'
import re
import xml.etree.ElementTree as ET
from pathlib import Path

def fail(message):
    raise SystemExit(f"java/pom.xml or maven.yml: {message}")

ns = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse("java/pom.xml").getroot()
def get(path):
    node = root.find(path, ns)
    return node.text.strip() if node is not None and node.text else None
for path, want in (("m:groupId", "com.ricemath"), ("m:artifactId", "ricemath-orthopoly"), ("m:url", "https://ricemath.com")):
    if get(path) != want:
        fail(f"{path} must be {want}")
for path in ("m:name", "m:description", "m:developers/m:developer/m:name", "m:scm/m:url", "m:scm/m:connection"):
    if not get(path):
        fail(f"{path} is missing")
names = " ".join(n.text for n in root.findall("m:licenses/m:license/m:name", ns))
if "MIT" not in names or "Apache" not in names:
    fail("both licences are needed")
if root.find("m:dependencies", ns) is not None:
    fail("no dependency is allowed")
text = Path("java/pom.xml").read_text(encoding="utf-8")
if "maven-source-plugin" not in text or "maven-javadoc-plugin" not in text:
    fail("source and javadoc jars are needed")
cargo = re.search(r'^version = "([^"]*)"', Path("Cargo.toml").read_text(encoding="utf-8"), re.M)
if not cargo or get("m:version") != cargo[1]:
    fail(f"version {get('m:version')} is not the Cargo.toml version {cargo and cargo[1]}")
wf = Path(".github/workflows/maven.yml").read_text(encoding="utf-8")
if "uses: ricemath/" in wf or re.search(r"uses:\s*\./", wf):
    fail("no uses: line may name a workflow of another repository")
for line in wf.splitlines():
    m = re.match(r"\s*(?:-\s*)?uses:\s*(\S+)", line)
    if m and not re.search(r"@[0-9a-f]{40}$", m[1]):
        fail(f"action not pinned to a full commit id: {m[1]}")
if wf.count("tags: ['v*']") != 1 or "environment: maven-central" not in wf:
    fail("publish needs the v* tag and the environment maven-central")
if "startsWith(github.ref_name, 'v')" not in wf or "github.ref_type == 'tag'" not in wf:
    fail("the publish job must run only on a v* tag")
if "workflow_dispatch" not in wf:
    fail("a manual start is needed")
print("pom.xml and maven.yml: fields, version, pins and publish rule are in place")
PY
python3 -I tools/check_action_pins.py

step "C#: build, format, replay, coverage, errors and threads (csharp/)"
rm -rf target/csharp
mkdir -p target/csharp
cargo run --offline --locked $J --quiet -p ricemath-orthopoly-wasm --example fixture_results > target/csharp/fixture_results.tsv
dotnet build csharp/tests/RiceMath.Orthopoly.Tests.csproj --configuration Release --no-incremental -nologo -v quiet
dotnet format csharp/tests/RiceMath.Orthopoly.Tests.csproj --verify-no-changes --no-restore
RICEMATH_ORTHOPOLY_LIB="$PWD/target/release/libricemath_orthopoly_capi.so" dotnet target/csharp/bin/RiceMath.Orthopoly.Tests/Release/net10.0/RiceMath.Orthopoly.Tests.dll target/csharp/fixture_results.tsv capi/include/ricemath_orthopoly.h csharp/README.md

step "C#: package this platform into target/, replay against the package alone (no library variable)"
case "$(uname -m)" in aarch64|arm64) CS_RID=linux-arm64 ;; *) CS_RID=linux-x64 ;; esac
CS_VERSION=$(python3 -I -c 'import re,sys; print(re.search(r"^version = \"([^\"]+)\"", open("Cargo.toml").read(), re.M)[1])')
mkdir -p "target/csharp/native/$CS_RID/native" target/csharp/pkg
cp target/release/libricemath_orthopoly_capi.so "target/csharp/native/$CS_RID/native/"
dotnet pack csharp/src/RiceMath.Orthopoly.csproj --configuration Release -nologo -v quiet -p:NativeDir="$PWD/target/csharp/native" -p:PackageVersion="$CS_VERSION" --output target/csharp/pkg
python3 -I - "$CS_VERSION" "$CS_RID" <<'PY'
import re
import sys
import zipfile
from pathlib import Path

version, rid = sys.argv[1], sys.argv[2]


def require(condition, message):
    if not condition:
        raise SystemExit(f"nuget package: {message}")


package = Path(f"target/csharp/pkg/RiceMath.Orthopoly.{version}.nupkg")
require(package.is_file(), f"{package} is missing (the version must equal Cargo.toml: {version})")
with zipfile.ZipFile(package) as z:
    names = z.namelist()
    spec = z.read("RiceMath.Orthopoly.nuspec").decode("utf-8")
require(f"runtimes/{rid}/native/libricemath_orthopoly_capi.so" in names, "the C library is not in runtimes/<rid>/native")
require("README.md" in names, "README.md is not in the package")
require(re.search(r"<id>RiceMath\.Orthopoly</id>", spec), "package id")
require(f"<version>{version}</version>" in spec, "version differs from Cargo.toml")
require(re.search(r'<license type="expression">MIT OR Apache-2\.0</license>', spec), "licence expression")
require("<readme>README.md</readme>" in spec, "readme field")
require(re.search(r"<repository [^>]*url=\"https://github.com/", spec), "repository field")
require(re.search(r"<projectUrl>https://ricemath\.com/?</projectUrl>", spec), "project url")
require("<dependency " not in spec, "the package lists no dependency")
print("nuget package: metadata, version and native library are in place")
PY
rm -rf target/csharp/pkgcache
dotnet build csharp/package-tests/RiceMath.Orthopoly.PackageTests.csproj --configuration Release --no-incremental -nologo -v quiet -p:PackageVersion="$CS_VERSION" -p:RestorePackagesPath="$PWD/target/csharp/pkgcache" -p:RestoreSources="$PWD/target/csharp/pkg"
env -u RICEMATH_ORTHOPOLY_LIB dotnet target/csharp/bin/RiceMath.Orthopoly.PackageTests/Release/net10.0/RiceMath.Orthopoly.Tests.dll target/csharp/fixture_results.tsv capi/include/ricemath_orthopoly.h csharp/README.md

step "C#: csharp/pack.sh builds the package, checks it and replays the fixtures from it"
bash csharp/pack.sh

step "nuget.yml has no publish job, no secret, contents: read only, pinned actions, a replay on each platform"
python3 -I - <<'PY'
import re
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit(f"nuget.yml: {message}")


text = Path(".github/workflows/nuget.yml").read_text(encoding="utf-8")
lines = text.splitlines()
require(re.search(r"^    tags: \['v\*'\]\s*$", text, re.M) is not None, "the tag trigger must include v*")
require(re.search(r"^  workflow_dispatch:\s*$", text, re.M) is not None, "a manual start is needed")
require(re.search(r"^  publish:", text, re.M) is None, "the workflow needs no publish job")
require("environment:" not in text, "no environment")
require("secrets." not in text and "NUGET_API_KEY" not in text, "no secret")
require("dotnet nuget push" not in text, "no push step")
require("id-token" not in text and re.search(r"^permissions:\n  contents: read\n\n", text, re.M) is not None, "permissions must be contents: read only")
require(len(re.findall(r"^\s+(?:contents|packages|id-token|actions):\s*write", text, re.M)) == 0, "no write permission")
for number, line in enumerate(lines, 1):
    m = re.match(r"^\s*(?:-\s*)?uses\s*:\s*(\S+)", line)
    if m:
        require(re.fullmatch(r"[\w.-]+/[\w./-]+@[0-9a-f]{40}", m[1]) is not None, f"line {number}: action needs a full commit id: {m[1]}")
        require(not m[1].startswith("ricemath/"), f"line {number}: no workflow of another repository")
require("bash csharp/pack.sh" in text, "the package is replayed on each platform by csharp/pack.sh")
require(re.search(r"^          name: nuget-package$", text, re.M) is not None, "the artifact nuget-package is uploaded")
print("nuget.yml: no publish job, no secret, pins and artifact are in place")
PY

step "no tracked scratch or build file (git ls-files; the copy's files without git)"
python3 -I tools/check_tracked_scratch.py --self-test
if git rev-parse --git-dir >/dev/null 2>&1; then
  git ls-files -z | python3 -I tools/check_tracked_scratch.py --null
else
  python3 -I tools/check_tracked_scratch.py
fi

step "install lines of the public pages name no version (standard-library check)"
python3 -I tools/check_install_versions.py

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
step "user pages: function sections, plain words, footer and banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py
printf '\nGATE GREEN\n'
