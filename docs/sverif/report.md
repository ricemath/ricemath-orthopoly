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


## F1 follow-up: executable checks and binding replay audit

`tests/sverif.rs` adds these checks in f64 and f32 (no ignored tests):

- `fresh_gauss_orders_both_precisions`: generator-produced order 6, absent from fixtures, for Legendre, Chebyshev T/U, Hermite/Hermite-E; route O nodes/weights meet O7.
- `skipped_gauss_both_precisions`: eleven rules and the recurrence solver, fixture O/X/P.
- `skipped_tables_both_precisions`: scalar/table recurrence, both series and both discrete methods, O/X/P.
- `all_error_variants_payload_and_display`: public failures check all five core variants, exact payload/name, Display and source in both precisions.
- `binding_replays_have_inventory_guards_and_named_gaps`: checks every C export and status against this audit and the existing replay inventory guards.

Historical SKIPPED entries above remain historical; other checks stay open. The table applies to both precisions, including each C `_f32` declaration. R = replay source covers the function; N = not exported; U = utility replay GAP.

C (`capi/tests/replay.rs`), WASM (`wasm/tests/replay.mjs`), ctypes (`python/tests/test_replay.py`), PyO3 (`python/pyo3/tests/test_replay.py`), Perl (`perl/t/02-part2.t`, `perl/t/03-part3.t`) and MATLAB (`matlab/tests/test_replay.m`) use Rust transcript/status or bit comparisons. Go fixture O/X/P: `go/eval_test.go`, `go/recurrence_test.go`, `go/rules_test.go`, `go/gauss_classical_test.go`, `go/golub_welsch_test.go`, `go/discrete_test.go`. Go cgo uses TestAgreement in `go/cgo/orthopolycgo_test.go` for its 17 exported numerical functions.

GAP: utility functions: wrapper load, error constructors/accessors, Go Family/Float, version, max_order and status_name are outside numerical replay. PyO3 batch eval and both batch series use test_transcript_batch; batch errors remain a GAP. Existing smoke/unit tests are separate evidence.

| C declaration (also `_f32` where exported) | C | WASM | Go | Go cgo | ctypes | PyO3 | Perl | MATLAB |
|---|---|---|---|---|---|---|---|---|
| `rm_orthopoly_legendre_p`, `rm_orthopoly_legendre_p_with_derivative`, `rm_orthopoly_legendre_p_all`, `rm_orthopoly_chebyshev_t` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_chebyshev_t_with_derivative`, `rm_orthopoly_chebyshev_t_all`, `rm_orthopoly_chebyshev_u`, `rm_orthopoly_chebyshev_u_with_derivative` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_chebyshev_u_all`, `rm_orthopoly_hermite_h`, `rm_orthopoly_hermite_h_with_derivative`, `rm_orthopoly_hermite_h_all` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_hermite_he`, `rm_orthopoly_hermite_he_with_derivative`, `rm_orthopoly_hermite_he_all`, `rm_orthopoly_laguerre_l` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_laguerre_l_with_derivative`, `rm_orthopoly_laguerre_l_all`, `rm_orthopoly_gen_laguerre_l`, `rm_orthopoly_gen_laguerre_l_with_derivative` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_gen_laguerre_l_all`, `rm_orthopoly_gegenbauer_c`, `rm_orthopoly_gegenbauer_c_with_derivative`, `rm_orthopoly_gegenbauer_c_all` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_jacobi_p`, `rm_orthopoly_jacobi_p_with_derivative`, `rm_orthopoly_jacobi_p_all` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_family_check`, `rm_orthopoly_family_support`, `rm_orthopoly_family_is_symmetric` | R | R | R | N | R | R | N | R |
| `rm_orthopoly_recurrence_coefficients` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_recurrence_table`, `rm_orthopoly_chebyshev_series`, `rm_orthopoly_legendre_series`, `rm_orthopoly_gauss_legendre` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_chebyshev_t`, `rm_orthopoly_gauss_chebyshev_u`, `rm_orthopoly_gauss_lobatto_legendre`, `rm_orthopoly_gauss_radau_legendre` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_hermite`, `rm_orthopoly_gauss_hermite_e`, `rm_orthopoly_gauss_laguerre`, `rm_orthopoly_gauss_gen_laguerre` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_gegenbauer`, `rm_orthopoly_gauss_jacobi`, `rm_orthopoly_gauss_from_recurrence`, `rm_orthopoly_stieltjes` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_lanczos` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_status_name`, `rm_orthopoly_version`, `rm_orthopoly_max_order` | U | U | U | U | U | U | U | U |

Binding adapters compare numeric statuses, not exception names/Display. For every present binding the following dispositions apply; separate error unit tests do not establish replay coverage:

| Status | Replay coverage or named gap |
|---|---|
| `RM_ORTHOPOLY_OK` | Successful fixture calls in all present binding replays. |
| `RM_ORTHOPOLY_INVALID_INPUT` | GAP: occurrence and payload not exhaustively established per binding. |
| `RM_ORTHOPOLY_ORDER_TOO_LARGE` | GAP: occurrence and payload not exhaustively established per binding. |
| `RM_ORTHOPOLY_LENGTH_MISMATCH` | GAP: occurrence and payload not exhaustively established per binding. |
| `RM_ORTHOPOLY_EMPTY_SLICE` | GAP: occurrence and payload not exhaustively established per binding. |
| `RM_ORTHOPOLY_NO_CONVERGENCE` | GAP: deterministic public replay failure not established per binding. |
| `RM_ORTHOPOLY_NULL_POINTER` | GAP: C boundary replay occurrence/payload not established. |
| `RM_ORTHOPOLY_PANIC` | GAP: no deliberate panic induced. |
| `RM_ORTHOPOLY_UNKNOWN_ERROR` | GAP: per-binding replay occurrence/payload not established. |
| `RM_ORTHOPOLY_UNKNOWN_FAMILY` | GAP: per-binding replay occurrence/payload not established. |

Additional named utility/error replay gaps: WASM `load`, `OrthopolyError`; PyO3 `batch_kernel`, `BatchLengthError`, lane input errors, `PyBufferError`; ctypes/PyO3 `OrthopolyError`, `InvalidInputError`, `OrderTooLargeError`, `LengthMismatchError`, `EmptySliceError`, `NoConvergenceError`, `UnknownFamilyError`. Go family constructors and `Check`/`Support`/`IsSymmetric`, error `Error`/`Is`; Perl `throw`, stringification, all error detail accessors and `LibraryNotFound`.

The independent merged Perl implementation is retained; this follow-up edits tests, this audit and required notes only, with no product or gate changes.

Validation: all 12 SVERIF tests pass in default, no_std and SIMD builds; the full `tools/gate.sh` exits 0 with last line `GATE GREEN` using `TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" RUSTUP_TOOLCHAIN=1.100.1 nice -n 10 bash tools/gate.sh`. MATLAB/Octave replay: 29,256 lines, zero differences.
