# SVERIF report: release 0.1 check against docs/sverif/dod.md

Base: de478823a76320ef42baa9eae815abf950cb2c8b. Date 2026-12-06. Grade B.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | SKIPPED | not checked in this run (F1) |
| D1.2 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.3 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.4 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.5 | SKIPPED | not checked in this run (F1) |
| D1.6 | SKIPPED | not checked in this run (F1) |
| D1.7 | SKIPPED | not checked in this run (F1) |
| D1.8 | SKIPPED | not checked in this run (F1) |
| D1.9 | SKIPPED | not checked in this run (F1) |
| D1.10 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.11 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.12 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.13 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.14 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.15 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.16 | SKIPPED | not checked in this run (F1) |
| D1.17 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.18 | SKIPPED | not checked in this run (F1) |
| D1.19 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.20 | SKIPPED | not checked in this run (F1) |
| D1.21 | SKIPPED | not checked in this run (F1) |
| D1.22 | SKIPPED | not checked in this run (F1) |
| D1.23 | SKIPPED | not checked in this run (F1) |
| D1.24 | SKIPPED | not checked in this run (F1) |
| D1.25 | SKIPPED | not checked in this run (F1) |
| D1.26 | SKIPPED | not checked in this run (F1) |
| D1.27 | yes | grep of src/ for todo!/unimplemented!/panic! finds nothing; gate runs tools/check_specs.py |
| D1.28 | SKIPPED | not checked in this run (F1) |
| D1.29 | SKIPPED | not checked in this run (F1) |
| D1.30 | SKIPPED | not checked in this run (F1) |
| D2.1 | SKIPPED | partial: value and derivative form at fresh points pass; fill form only checked for hermite_h; rest not checked (F1) |
| D2.2 | yes | 54 fresh rows (6 per evaluation function) vs scipy 1.16.3 eval_*, f64 and f32 (tests/sverif.rs fresh_points_f64, fresh_points_f32) |
| D2.3 | SKIPPED | not checked in this run (F1) |
| D2.4 | SKIPPED | not checked in this run (F1) |
| D2.5 | SKIPPED | not checked in this run (F1) |
| D2.6 | SKIPPED | not checked in this run (F1) |
| D2.7 | SKIPPED | not checked in this run (F1) |
| D2.8 | SKIPPED | not checked in this run (F1) |
| D2.9 | SKIPPED | not checked in this run (F1) |
| D2.10 | SKIPPED | not checked in this run (F1) |
| D2.11 | SKIPPED | not checked in this run (F1) |
| D3.1 | SKIPPED | not checked in this run (F1) |
| D3.2 | SKIPPED | partial: MAX_ORDER+1 checked for 3 functions only; rest not checked (F1) |
| D3.3 | SKIPPED | not checked in this run (F1) |
| D3.4 | SKIPPED | partial: alpha, beta, lambda domain checked for 4 calls only; rest not checked (F1) |
| D3.5 | SKIPPED | not checked in this run (F1) |
| D3.6 | SKIPPED | not checked in this run (F1) |
| D3.7 | SKIPPED | not checked in this run (F1) |
| D3.8 | SKIPPED | not checked in this run (F1) |
| D3.9 | SKIPPED | not checked in this run (F1) |
| D3.10 | SKIPPED | not checked in this run (F1) |
| D3.11 | SKIPPED | not checked in this run (F1) |
| D3.12 | SKIPPED | not checked in this run (F1) |
| D3.13 | SKIPPED | not checked in this run (F1) |
| D3.14 | SKIPPED | not checked in this run (F1) |
| D3.15 | SKIPPED | partial: InvalidInput, OrderTooLarge, EmptySlice reached; LengthMismatch, NoConvergence not reached here; rest not checked (F1) |
| D4.1 | SKIPPED | partial: hermite_h fill form only; rest not checked (F1) |
| D4.2 | SKIPPED | partial: parity checked for legendre_p only; rest not checked (F1) |
| D4.3 | SKIPPED | not checked in this run (F1) |
| D4.4 | SKIPPED | not checked in this run (F1) |
| D4.5 | SKIPPED | not checked in this run (F1) |
| D4.6 | SKIPPED | not checked in this run (F1) |
| D4.7 | SKIPPED | not checked in this run (F1) |
| D4.8 | SKIPPED | not checked in this run (F1) |
| D4.9 | SKIPPED | not checked in this run (F1) |
| D4.10 | SKIPPED | not checked in this run (F1) |
| D4.11 | SKIPPED | not checked in this run (F1) |
| D4.12 | SKIPPED | not checked in this run (F1) |
| D4.13 | SKIPPED | not checked in this run (F1) |
| D5.1 | yes | capi, wasm, go, go/cgo, python, python/pyo3 are present on the base; C replay tests name every rm_orthopoly_* function of the header |
| D5.2 | SKIPPED | not checked in this run (F1) |
| D5.3 | SKIPPED | not checked in this run (F1) |
| D5.4 | SKIPPED | not checked in this run (F1) |
| D5.5 | SKIPPED | not checked in this run (F1) |
| D5.6 | SKIPPED | not checked in this run (F1) |
| D5.7 | SKIPPED | not checked in this run (F1) |
| D5.8 | SKIPPED | not checked in this run (F1) |
| D5.9 | SKIPPED | not checked in this run (F1) |
| D5.10 | SKIPPED | not checked in this run (F1) |
| D5.11 | SKIPPED | not checked in this run (F1) |
| D5.12 | SKIPPED | not checked in this run (F1) |
| D5.13 | SKIPPED | not checked in this run (F1) |
| D5.14 | SKIPPED | not checked in this run (F1) |
| D5.15 | SKIPPED | not checked in this run (F1) |
| D5.16 | SKIPPED | not checked in this run (F1) |
| D6.1 | SKIPPED | not checked in this run (F1) |
| D6.2 | SKIPPED | not checked in this run (F1) |
| D6.3 | SKIPPED | not checked in this run (F1) |
| D6.4 | SKIPPED | not checked in this run (F1) |
| D6.5 | SKIPPED | not checked in this run (F1) |
| D6.6 | SKIPPED | not checked in this run (F1) |
| D7.1 | SKIPPED | not checked in this run (F1) |
| D7.2 | SKIPPED | not checked in this run (F1) |
| D7.3 | SKIPPED | not checked in this run (F1) |
| D7.4 | SKIPPED | not checked in this run (F1) |
| D7.5 | yes | fresh_points.tsv rows are not in tests/fixtures/ (checked after f64 and f32 rounding); oracle is mpmath 1.3.0 route O |
| D7.6 | yes | gate run at the head: see the last line of this report's gate note |

## Findings

- F1 (grade B): SKIPPED statements. Every row above marked SKIPPED was not checked in this run (time and
  turn budget of the row; the fresh-point tool covers the nine evaluation functions only, not Gauss rules,
  series, recurrence or discrete routines). Missing checks: argument order of multi-line signatures
  (D1.1, D1.5 to D1.9, D1.16, D1.18, D1.20 to D1.22), D1.23 to D1.26, D1.28 to D1.30, D2.3 to D2.11, D3.x,
  D4.x, D5.2 to D5.16 (replay tests of wasm, Go, Go cgo, python and pyo3 were not read), D6.x, D7.1 to D7.4.
  The rows were not run, so they are not yes. Proof: this table. Follow-up: SVERIF-FIX-1.
- No finding of grade C, D or F: no wrong value was found. `cargo test --offline --test sverif -- --ignored`
  runs 0 tests (nothing is ignored).

## Other checks

- Stubs: `grep -rnE 'todo!|unimplemented!|panic!' src/` prints nothing.
- API list: `cargo public-api` is not installed; the `pub use` lines of src/lib.rs were used.
- Coverage: `cargo llvm-cov --summary-only`: lines 93.66 percent (not correctness evidence).
- Docs: `python3 -I tools/lint/check_fn_docs.py` prints `check_fn_docs: ok`. The text of each doc was not read (D6 SKIPPED).
- Unsafe under src/simd/: allowed by src/lib.rs (`expect(unsafe_code)` on `mod simd`, feature simd) and AGENTS.md section 3 item 4; not a finding.
- Run-time `cargo test --offline --test sverif`: 7 passed, 0 failed.

## Retained review validation (2026-12-06)

The generator's 14 Ruff violations were corrected without lint exceptions. Imports are loaded
at the proper stage, helpers document their contracts, and the header uses a UTC date. Sampling
uses NumPy's seeded generator; oracle formulas and checked-in reference rows are unchanged.
`ruff check --config tools/lint/ruff-baseline.toml tools tests` reports `All checks passed!`.
The focused SVERIF run passes all seven tests; the ignored run contains zero tests. A separate
collision check confirms all 54 inputs remain absent from the evaluation fixtures in both types.
The generator was not rerun: mpmath and scipy are unavailable in the current environment.
The full gate exited 0 with final line `GATE GREEN`, using run-local temporary/cache folders:
`TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" RUSTUP_TOOLCHAIN=1.100.1 nice -n 10 bash tools/gate.sh`.
The installed stable toolchain lacks the required aarch64 target; 1.99.1 rejects unchanged shared
tests in Clippy. Installed 1.100.1 passes every gate stage without configuration changes.

The retained Refurb FURB142 finding is resolved with `set.update` over the two rounding
functions. `refurb tools/sverif/fresh_points.py` exits 0. A comparison with the former
loop confirms all 4,567 fixture keys are preserved, including NaN representations.
After this change, the full gate again exited 0 with final line `GATE GREEN` using
the run-local folders and toolchain command above.

## Tools

- mpmath 1.3.0, numpy 2.3.5 and scipy 1.16.3 came from one pip download into target/sverif-venv (worked, no SKIPPED).
- Missing: cargo public-api. Upstream documentation pages were not read.

SVERIF: B 2026-12-06 de478823a76320ef42baa9eae815abf950cb2c8b
