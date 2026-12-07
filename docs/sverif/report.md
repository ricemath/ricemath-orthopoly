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

The historical SKIPPED table above describes the original run. This follow-up closes
only the checks supported by the following tests in `tests/sverif.rs`:

- `fresh_gauss_orders_f64` and `fresh_gauss_orders_f32`: order 6 for Legendre,
  Chebyshev T/U, Hermite and Hermite-E, absent from both fixture order sets;
  generated route O nodes and relative weights checked at the generator's O7 bounds.
  The retained order 3 rows were removed because they duplicated fixture orders.
  Order 6 rows retain the existing generator output without changing a reference value.
- `skipped_gauss_f64` and `skipped_gauss_f32`: all eleven public rules and the
  general recurrence solver replay generated fixtures through the O/X/P helpers.
- `skipped_tables_f64` and `skipped_tables_f32`: recurrence scalar/table,
  both series, Stieltjes and Lanczos replay O/X/P in both precisions.
- `all_error_variants_payload_and_display`: reachable public calls produce all
  five core variants; exact payload, name (absent on NoConvergence), Display and
  core error source are checked in both precisions.
- `binding_replays_have_inventory_guards_and_named_gaps`: checks this audit
  against every declaration/status in the C header and the replay inventory guards.
  This is a source audit; runtime binding correctness comes from the existing gate.

### Binding evidence and limits

C: `capi/tests/replay.rs` checks 48 routines per precision against the direct Rust
core and rejects uncalled exports. WebAssembly: `wasm/tests/replay.mjs` compares
transcript statuses/bits and rejects any uncalled wrapper member. Python ctypes:
`python/tests/test_replay.py` checks every adapter in both types; the adapter set
in `python/tests/_transcript.py` includes all 48 numerical/family functions.
PyO3: `python/pyo3/tests/test_replay.py` uses the same adapter inventory and also
checks eval_batch and both series batch functions in both types.
MATLAB: `matlab/tests/test_replay.m` compares statuses/bits and checks generated
wrapper names, excluding max_order, status_name and version.
Perl: `perl/t/02-part2.t` and `perl/t/03-part3.t` partition all 90 numerical exports
and require two successful Rust transcript inputs per function.

Pure Go uses fixture routes O/X/P rather than a Rust bit transcript:
`go/eval_test.go`, `go/recurrence_test.go`, `go/rules_test.go`,
`go/gauss_classical_test.go`, `go/golub_welsch_test.go`, `go/discrete_test.go`,
`go/chebyshev_legendre_test.go` and `go/families_series_test.go` cover scalar,
derivative, fill, coefficient/table, series, quadrature and discrete routines.
Go cgo: `go/cgo/orthopolycgo_test.go` TestAgreement compares every fixture row
for its 17 functions in both precisions; other core functions are not exported there.

In the inventory below, R means a numerical/family routine is included by the
replay source described above (both precisions shown explicitly). N means that
binding does not export that core function. U means GAP: utility functions are
outside the numerical replay: version, max_order and status_name. Wrapper load,
error constructors/accessors and Go Family/Float constructors/methods are also
utility replay gaps. Their smoke/unit tests are separate evidence, not bit replay.
PyO3 eval_batch[_f32], chebyshev_series_batch[_f32] and
legendre_series_batch[_f32] are covered by test_transcript_batch; batch error
variants remain a replay gap.

| C declaration (wrapper spelling follows its language) | C | WASM | Go | Go cgo | ctypes | PyO3 | Perl | MATLAB |
|---|---|---|---|---|---|---|---|---|
| `rm_orthopoly_legendre_p` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_legendre_p_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_legendre_p_with_derivative` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_legendre_p_with_derivative_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_legendre_p_all` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_legendre_p_all_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_chebyshev_t` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_chebyshev_t_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_chebyshev_t_with_derivative` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_chebyshev_t_with_derivative_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_chebyshev_t_all` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_chebyshev_t_all_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_chebyshev_u` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_chebyshev_u_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_chebyshev_u_with_derivative` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_chebyshev_u_with_derivative_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_chebyshev_u_all` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_chebyshev_u_all_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_hermite_h` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_hermite_h_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_hermite_h_with_derivative` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_hermite_h_with_derivative_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_hermite_h_all` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_hermite_h_all_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_hermite_he` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_hermite_he_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_hermite_he_with_derivative` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_hermite_he_with_derivative_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_hermite_he_all` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_hermite_he_all_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_laguerre_l` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_laguerre_l_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_laguerre_l_with_derivative` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_laguerre_l_with_derivative_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_laguerre_l_all` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_laguerre_l_all_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_gen_laguerre_l` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_gen_laguerre_l_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_gen_laguerre_l_with_derivative` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_gen_laguerre_l_with_derivative_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_gen_laguerre_l_all` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_gen_laguerre_l_all_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_gegenbauer_c` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_gegenbauer_c_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_gegenbauer_c_with_derivative` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_gegenbauer_c_with_derivative_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_gegenbauer_c_all` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_gegenbauer_c_all_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_jacobi_p` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_jacobi_p_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_jacobi_p_with_derivative` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_jacobi_p_with_derivative_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_jacobi_p_all` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_jacobi_p_all_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_family_check` | R | R | R | N | R | R | N | R |
| `rm_orthopoly_family_check_f32` | R | R | R | N | R | R | N | R |
| `rm_orthopoly_family_support` | R | R | R | N | R | R | N | R |
| `rm_orthopoly_family_support_f32` | R | R | R | N | R | R | N | R |
| `rm_orthopoly_family_is_symmetric` | R | R | R | N | R | R | N | R |
| `rm_orthopoly_family_is_symmetric_f32` | R | R | R | N | R | R | N | R |
| `rm_orthopoly_recurrence_coefficients` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_recurrence_coefficients_f32` | R | R | R | N | R | R | R | R |
| `rm_orthopoly_recurrence_table` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_recurrence_table_f32` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_chebyshev_series` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_chebyshev_series_f32` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_legendre_series` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_legendre_series_f32` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_legendre` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_legendre_f32` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_chebyshev_t` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_chebyshev_t_f32` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_chebyshev_u` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_chebyshev_u_f32` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_lobatto_legendre` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_lobatto_legendre_f32` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_radau_legendre` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_radau_legendre_f32` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_hermite` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_hermite_f32` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_hermite_e` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_hermite_e_f32` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_laguerre` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_laguerre_f32` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_gen_laguerre` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_gen_laguerre_f32` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_gegenbauer` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_gegenbauer_f32` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_jacobi` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_jacobi_f32` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_from_recurrence` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_from_recurrence_f32` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_stieltjes` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_stieltjes_f32` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_lanczos` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_lanczos_f32` | R | R | R | R | R | R | R | R |
| `rm_orthopoly_status_name` | U | U | U | U | U | U | U | U |
| `rm_orthopoly_version` | U | U | U | U | U | U | U | U |
| `rm_orthopoly_max_order` | U | U | U | U | U | U | U | U |

### Error replay audit

All core variants have direct runtime coverage in all_error_variants_payload_and_display.
Binding replay adapters compare numeric statuses, not exception names or Display text.
GAP: NoConvergence is mapped by the transcript adapters but successful fixture
rows do not establish a deterministic public failure in each binding replay.
The same conservative gap is recorded below for every status not established
by the replay source audit; separate smoke/error tests do not close a replay gap.

| Status | Replay coverage or named gap |
|---|---|
| `RM_ORTHOPOLY_OK` | Successful fixture calls in all present binding replays. |
| `RM_ORTHOPOLY_INVALID_INPUT` | GAP: INVALID_INPUT per-binding replay occurrence/payload not exhaustively established; no claim of coverage. |
| `RM_ORTHOPOLY_ORDER_TOO_LARGE` | GAP: ORDER_TOO_LARGE per-binding replay occurrence/payload not exhaustively established; no claim of coverage. |
| `RM_ORTHOPOLY_LENGTH_MISMATCH` | GAP: LENGTH_MISMATCH per-binding replay occurrence/payload not exhaustively established; no claim of coverage. |
| `RM_ORTHOPOLY_EMPTY_SLICE` | GAP: EMPTY_SLICE per-binding replay occurrence/payload not exhaustively established; no claim of coverage. |
| `RM_ORTHOPOLY_NO_CONVERGENCE` | GAP: NO_CONVERGENCE per-binding replay occurrence/payload not exhaustively established; no claim of coverage. |
| `RM_ORTHOPOLY_NULL_POINTER` | GAP: NULL_POINTER per-binding replay occurrence/payload not exhaustively established; no claim of coverage. |
| `RM_ORTHOPOLY_PANIC` | GAP: PANIC per-binding replay occurrence/payload not exhaustively established; no claim of coverage. |
| `RM_ORTHOPOLY_UNKNOWN_ERROR` | GAP: UNKNOWN_ERROR per-binding replay occurrence/payload not exhaustively established; no claim of coverage. |
| `RM_ORTHOPOLY_UNKNOWN_FAMILY` | GAP: UNKNOWN_FAMILY per-binding replay occurrence/payload not exhaustively established; no claim of coverage. |

### Tests-only retained finding

`git diff --name-only 2b3b3f5a4c7599ebebea6522dbcbb0f578f5b238
b5f832117c67a555f3a4b2ce2b21c31cd17c7dae` names only `tests/sverif.rs`.
The launcher then merged the independent Perl task; its product changes are
preserved. This follow-up changes verification tests and this report only,
plus the required worker notes. It adds no product implementation or gate bypass.

Additional named utility replay gaps: WebAssembly `load` and `OrthopolyError`
constructor; PyO3 `batch_kernel`; Go `Legendre`, `ChebyshevFirst`,
`ChebyshevSecond`, `HermitePhysicists`, `HermiteProbabilists`, `Laguerre`,
`Gegenbauer`, `Jacobi`, and the `Error`/`Is` methods of each error type.
Go Family `Check`, `Support` and `IsSymmetric` have unit coverage in
`go/families_series_test.go`, but no cross-binding bit replay.
Perl error `throw`, stringification, `status`, `kind`, `kind_name`, `field`,
`reason`, `position`, `value`, `limit`, `max`, `found`, `expected` and `message`
are not exhaustively checked by its successful-input replay. Perl
`LibraryNotFound` is an additional named error replay gap.
Python ctypes/PyO3 `OrthopolyError`, `InvalidInputError`, `OrderTooLargeError`,
`LengthMismatchError`, `EmptySliceError`, `NoConvergenceError` and
`UnknownFamilyError` exception identity/detail coverage is a replay gap even
where a numeric status is compared. PyO3 `BatchLengthError`, lane-bearing
input errors and `PyBufferError` are additional named batch replay gaps.

### Follow-up validation result

The full configured gate exited 0 with final line `GATE GREEN` using:
`TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" RUSTUP_TOOLCHAIN=1.100.1 nice -n 10 bash tools/gate.sh`.
All 15 SVERIF tests pass in the default, host no_std and SIMD runs. The focused
numerical suite ran in about 19 seconds; the source audit takes under 0.1 seconds.
Clippy with warnings as errors and rustfmt pass. WebAssembly matched 14,724 f64
and 14,532 f32 transcript calls; MATLAB/Octave replay matched all 29,256 lines
with zero differences. C, Go/cgo, ctypes, PyO3 and Perl gate stages also passed.
No ignored test was enabled. No fixtures, generator, product implementation or
gate configuration were changed by this follow-up.
