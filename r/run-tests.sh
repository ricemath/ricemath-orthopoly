#!/usr/bin/env bash
# Build the R package against the C library and run its tests.
# Usage: r/run-tests.sh   (run from the repository root; needs target/release/libricemath_orthopoly_capi.so
# and a transcript in RICEMATH_ORTHOPOLY_TRANSCRIPT)
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$PATH"
root=$(cd "$(dirname "$0")/.." && pwd)
work="$root/target/r/work-$$"
mkdir -p "$work/lib" "$work/pkg"
cp -R "$root/r/." "$work/pkg/"
export RICEMATH_ORTHOPOLY_INCLUDE="$root/capi/include"
export RICEMATH_ORTHOPOLY_LIBDIR="$root/target/release"
R CMD INSTALL --no-docs --library="$work/lib" "$work/pkg" >"$work/install.log" 2>&1 || { cat "$work/install.log"; exit 1; }
R CMD Rd2txt "$root/r/man/ricemathorthopoly.Rd" >/dev/null 2>&1 || { echo "man page does not parse"; exit 1; }
export RICEMATH_R_ROOT="$root"
export RICEMATH_ORTHOPOLY_TRANSCRIPT="${RICEMATH_ORTHOPOLY_TRANSCRIPT:-$root/target/python/fixture_results.tsv}"
R_LIBS="$work/lib" Rscript -e 'library(testthat); library(ricemathorthopoly); test_dir(file.path(Sys.getenv("RICEMATH_R_ROOT"), "r/tests/testthat"), reporter = "summary", stop_on_failure = TRUE)'
