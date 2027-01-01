# SVERIF report: release 0.1 check against docs/sverif/dod.md

Recheck 1 base: 9bb6fb1a4962386365d982cc791664aee4afd471. Date 2026-12-06. Grade B.
Recheck 2 base: 5a4d3f27bcef3da3d2b29b01f0b7c583c4065203. Date 2026-12-08. Grade B. See "Recheck 2" at the end.

Current disposition: Recheck 4 (2027-01-01) at the end supersedes earlier findings and
grade lines. Earlier SKIPPED/no claims are historical unless repeated in this table.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | spec signatures compared with declarations; tests/sverif.rs fresh/fill, skipped_gauss_both_precisions and skipped_tables_both_precisions compile and pass in both types |
| D1.2 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.3 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.4 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.5 | yes | spec signatures compared with declarations; tests/sverif.rs fresh/fill, skipped_gauss_both_precisions and skipped_tables_both_precisions compile and pass in both types |
| D1.6 | yes | spec signatures compared with declarations; tests/sverif.rs fresh/fill, skipped_gauss_both_precisions and skipped_tables_both_precisions compile and pass in both types |
| D1.7 | yes | spec signatures compared with declarations; tests/sverif.rs fresh/fill, skipped_gauss_both_precisions and skipped_tables_both_precisions compile and pass in both types |
| D1.8 | yes | spec signatures compared with declarations; tests/sverif.rs fresh/fill, skipped_gauss_both_precisions and skipped_tables_both_precisions compile and pass in both types |
| D1.9 | yes | spec signatures compared with declarations; tests/sverif.rs fresh/fill, skipped_gauss_both_precisions and skipped_tables_both_precisions compile and pass in both types |
| D1.10 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.11 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.12 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.13 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.14 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.15 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.16 | yes | spec signatures compared with declarations; tests/sverif.rs fresh/fill, skipped_gauss_both_precisions and skipped_tables_both_precisions compile and pass in both types |
| D1.17 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.18 | yes | spec signatures compared with declarations; tests/sverif.rs fresh/fill, skipped_gauss_both_precisions and skipped_tables_both_precisions compile and pass in both types |
| D1.19 | yes | names re-exported in src/lib.rs; signature read in full from src/*.rs |
| D1.20 | yes | spec signatures compared with declarations; tests/sverif.rs fresh/fill, skipped_gauss_both_precisions and skipped_tables_both_precisions compile and pass in both types |
| D1.21 | yes | spec signatures compared with declarations; tests/sverif.rs fresh/fill, skipped_gauss_both_precisions and skipped_tables_both_precisions compile and pass in both types |
| D1.22 | yes | spec signatures compared with declarations; tests/sverif.rs fresh/fill, skipped_gauss_both_precisions and skipped_tables_both_precisions compile and pass in both types |
| D1.23 | yes | src/float.rs private::Sealed, complete Float declaration and f32/f64 implementations; float::tests passes in gate |
| D1.24 | yes | src/error.rs non_exhaustive enum and trait implementations; all_error_variants_payload_and_display passes in both types |
| D1.25 | yes | src/family.rs variants and check/support/is_symmetric; family::tests passes in gate |
| D1.26 | yes | src/error.rs MAX_ORDER = 1 << 20; root re-exports and VERSION; crate version test and module-qualified fixture tests pass |
| D1.27 | yes | grep of src/ for todo!/unimplemented!/panic! finds nothing; gate runs tools/check_specs.py |
| D1.28 | yes | R3-4 (2026-12-08): every selected public name of the pinned mpmath 1.3.0, SciPy 1.16.3 and NumPy 2.3.5 documentation maps to a PLAN row, a "Later, not in 0.1" exclusion or a named scope gap in "R3-4 upstream name map (D1.28)"; `fresh_points.py --audit --check` reproduces the table |
| D1.29 | yes | PLAN.md Later, not in 0.1 lists the exclusions; present later bindings are audited below rather than excluded |
| D1.30 | yes | Per-module table in "R2 source and documentation audit"; core_sources_allocate_nothing_and_confine_unsafe checks libm-only dependencies, publish=false, forbid(unsafe_code), no allocation token in src/ outside test modules and a SAFETY comment on every unsafe block of src/simd/; the gate builds default, no_std and SIMD modes |
| D2.1 | yes | fresh_points_f64/f32 now compare scalar, derivative and all nine fill terminal values with 54 independent route O rows at O6 bounds |
| D2.2 | yes | 54 retained route X rows replay in both types; repeated scipy 1.18.1 calls agree with 60-digit O within 2.04e-16 times magnitude |
| D2.3 | yes | fresh_recurrence_both_precisions: generated (family, parameter, k) rows absent from recurrence.tsv, k up to 4000, scalar and table forms meet 60-digit O9 in both types |
| D2.4 | yes | fresh_gauss_orders_both_precisions: generated n=6 Legendre and Chebyshev T/U absent from fixtures; all nodes and relative weights meet O7 in both types |
| D2.5 | yes | fresh_gauss_orders_both_precisions: generated n=6 Legendre and Chebyshev T/U absent from fixtures; all nodes and relative weights meet O7 in both types |
| D2.6 | yes | fresh_remaining_rules_both_precisions: generated Lobatto/Radau n=7 (orders absent from fixtures) meet O7 nodes and relative weights; endpoints exactly -1/1 |
| D2.7 | yes | fresh_jacobi_matrices_both_precisions: two generated positive-beta Jacobi matrices (n=5, 8) meet a 60-digit mpmath eigsy reference at the O7 form |
| D2.8 | yes | fresh_remaining_rules_both_precisions: fresh Hermite-E, Laguerre, generalized Laguerre, Gegenbauer (lambda -0.375, 2.625) and Jacobi rules meet O7 in both types |
| D2.9 | yes | fresh_series_both_precisions: generated coefficient vectors (N=3, 7, 12) at nine points meet O10 against 60-digit direct sums, Legendre and Chebyshev |
| D2.10 | yes | fresh_discrete_measures_both_precisions: three generated distinct positive measures; Stieltjes and Lanczos meet O11 against a 60-digit Stieltjes procedure |
| D2.11 | yes | "R3-3: line-by-line method audit": each core formula compared with spec/ and PLAN O1-O11 by source line; all match, no new finding |
| D3.1 | yes | tests/sverif.rs d3_1_float_positions_both_types: every family scalar/fill x position rejects NaN/+inf/-inf with exact InvalidInput payload and accepts +-0, +-subnormal, +-MAX, +-MIN_POSITIVE, EPSILON in f32/f64; parameter positions (alpha, beta, lambda) reject non-finite, parameters before x |
| D3.2 | yes | tests/sverif.rs d3_2_order_limits_all_families: nine families accept MAX_ORDER and reject MAX_ORDER+1 and usize::MAX with exact OrderTooLarge payload for n before NaN arguments; recurrence_coefficients k payload, both types |
| D3.3 | yes | tests/sverif.rs d3_3_output_slice_limits: every fill form gives EmptySlice and OrderTooLarge (out, MAX_ORDER+1) leaving output untouched; MAX_ORDER+1 slice accepted and last entry bit-equal to scalar value, both types |
| D3.4 | yes | tests/sverif.rs d3_4_parameter_thresholds: -1 and -1/2 thresholds plus next representable values above/below and -MAX across scalar, derivative, fill and Gauss entry points; signed-zero Jacobi parameters bit-equal, both types |
| D3.5 | yes | tests/sverif.rs d3_5_jacobi_singular_sums: alpha=beta=-1/2 values match the limiting Chebyshev formula for n<=4; k=0..2 coefficients finite on and next to the singular sum; k=0 limiting alpha_0 formula, both types |
| D3.6 | yes | tests/sverif.rs d3_6_to_8_signed_overflow: evaluation at +-MAX for n=3..5 in five families gives signed infinities by parity, both types; documented bounds not widened |
| D3.7 | yes | tests/sverif.rs d3_6_to_8_signed_overflow: type-specific (f32 and f64) signed overflow and parity of Hermite/Chebyshev/Legendre/Laguerre at +-MAX; exact Hermite-E n=1 value at MAX |
| D3.8 | yes | tests/sverif.rs d3_6_to_8_signed_overflow: Laguerre leading-term sign (-x)^n/n! at +-MAX and derivative non-NaN checks, both types |
| D3.9 | yes | skipped_gauss_both_precisions runs helper empty/n=1 Lobatto checks; Gauss replay and exact_small_rules_preserve_nodes_weights_and_zero_bits pass singleton/Radau endpoints |
| D3.10 | yes | tests/sverif.rs d3_10_11_solver_validation and d3_12_discrete_validation: exact EmptySlice/LengthMismatch expected/found payloads for every slice of gauss_from_recurrence, recurrence_table, stieltjes and lanczos, both types |
| D3.11 | yes | tests/sverif.rs d3_10_11_solver_validation: invalid alpha (NaN/+-inf) and beta (NaN/inf/0/-1/-inf) at first/middle/last position give exact payloads; alpha before beta; recurrence_table writes nothing on error, both types |
| D3.12 | yes | tests/sverif.rs d3_12_discrete_validation: invalid node/weight at every position for both methods give exact payloads; weights before nodes; Stieltjes exhausted support gives exact NoConvergence reason, both types |
| D3.13 | yes | tests/sverif.rs d3_13_series_validation: Chebyshev/Legendre series reject non-finite coefficients at first/middle/last position before x; exact cancellation to zero and exact n=2 values, both types |
| D3.14 | yes | tests/sverif.rs d3_14_multiple_fault_order plus fault blocks of d3_10_11, d3_12, d3_13: evaluation n, parameter, x order; fill slice before values; rule nodes, weights, work, then parameters; solver/discrete lengths before values, both types |
| D3.15 | yes | all_error_variants_payload_and_display triggers all five variants through public calls in f32/f64 and checks exact payload, Display and source |
| D4.1 | PASS | F1 closed by tests/sverif.rs d4_1_prefix_and_derivative_value_both_precisions: all nine families at fresh points, scalar, derivative-form value and every fill prefix agree in f64 and f32 |
| D4.2 | PASS | F1 closed by d4_2_reversed_derivative_parity_both_precisions: value and derivative parity for seven symmetric families, Jacobi with swapped parameters |
| D4.3 | PASS | F1 closed by d4_3_recurrence_and_shifted_parameter_identities_both_precisions: three-term recurrence and shifted-parameter derivative identity for all nine families at orders 0, 1, 2, 5, 9 |
| D4.4 | PASS | F1 closed by d4_4_d4_5_reductions_scaling_and_reflection_both_precisions: Jacobi to Legendre, Gegenbauer, Chebyshev; Laguerre; end-point normalization; value and derivative forms |
| D4.5 | PASS | F1 closed by the same test: Hermite scaling He(x) = 2^(-n/2) H(x/sqrt 2) with derivative scaling, and Jacobi reflection with derivative sign |
| D4.6 | yes | fresh_recurrence_both_precisions: beta positive for all fresh rows (including negative admissible lambda -0.375); alpha exactly zero for symmetric families and equal Jacobi parameters |
| D4.7 | yes | fresh_remaining_rules_both_precisions: fresh remaining rules have n rising nodes, positive weights and support inside the weight interval |
| D4.8 | yes | fresh_remaining_rules_both_precisions: fresh Lobatto, Hermite-E, Gegenbauer and equal-parameter Jacobi rules are mirror-symmetric within O7 bounds |
| D4.9 | yes | fresh_remaining_rules_both_precisions: the top promised degree and the degree below integrate to the 60-digit oracle moments for every fresh rule |
| D4.10 | yes | fresh_remaining_rules_both_precisions: normalized cumulative mass follows the oracle partial sums, stays in (0, 1] and ends at 1 |
| D4.11 | yes | fresh_discrete_measures_both_precisions: with n = m the solver reconstructs the full fresh measure (nodes and weights) from both methods |
| D4.12 | yes | fresh_discrete_measures_both_precisions: a permuted measure meets the same O11 reference; mass scaling by 4 and 3 scales beta_0 only |
| D4.13 | yes | fresh_series_both_precisions: one-hot vectors reproduce P_k/T_k, additivity holds, and negated coefficients cancel exactly |
| D5.1 | yes | capi, wasm, go, go/cgo, python, python/pyo3 are present on the base; C replay tests name every rm_orthopoly_* function of the header |
| D5.2 | yes | R2-4: `capi/tests/replay.rs` (every header export, both precisions), `capi/tests/header.rs`; utility shapes in `capi/tests/sverif_contracts.rs` utility_shapes_status_names_version_and_max_order |
| D5.3 | yes | R2-4: statuses 0/1/2/3/4/6/9, payload and text termination in `capi/tests/sverif_contracts.rs`; status 5 in `capi/tests/mutants_1_error_detail.rs`; 7/8 are unreachable fallbacks (see below) |
| D5.4 | yes | R2-4: pointer, zero-length, scalar storage and independent calls in `capi/tests/sverif_contracts.rs`; concurrent calls in `capi/tests/threads.rs` |
| D5.5 | yes | R2-4: `wasm/tests/replay.mjs`, `wasm/tests/check-types.mjs`, `wasm/tests/smoke.mjs` (utility result types and shapes, both precisions) |
| D5.6 | yes | R2-4: `wasm/tests/smoke.mjs`: load, version, maxOrder, statuses 1/2/3/4/5/9 with code, input/reason/value/limit where set, later call unaffected; 6-8 and UNKNOWN_ROUTINE=100 are fallbacks not reachable through the wrapper |
| D5.7 | yes | R2-4: Go fixture replays (listed below), `go/orthopoly_test.go` TestModule (Version), `go/contracts_test.go` (MaxOrder, both types) |
| D5.8 | yes | R2-4: `go/contracts_test.go` TestFamilyContracts and TestBindingErrorContracts (five error types, both types), `go/orthopoly_test.go` TestErrors (Error/Is) |
| D5.9 | yes | R2-4: `go/cgo/orthopolycgo_test.go` TestAgreement (17 functions, both precisions) |
| D5.10 | yes | R2-4: `go/cgo/orthopolycgo_test.go` TestErrors (status 1), TestBindingErrorContracts (2/3/4 equal to pure Go, 5, later call); the generic fallback for statuses 6-9 is not claimed reachable |
| D5.11 | yes | R2-4: `python/tests/test_replay.py`; utility shapes in `python/tests/test_contracts.py` test_utility_shapes |
| D5.12 | yes | R2-4: `python/tests/test_contracts.py` test_error_payloads (statuses 1/2/3/4/5/9, both precisions); LibraryNotFoundError in `python/tests/test_package.py` |
| D5.13 | yes | R2-4: `python/pyo3/tests/test_replay.py`; utility shapes in `python/pyo3/tests/test_contracts.py` test_pyo3_utility_shapes |
| D5.14 | yes | R2-4: `python/pyo3/tests/test_contracts.py` test_pyo3_error_payloads (statuses 1/2/3/4/5/9); BatchLengthError in `python/pyo3/tests/test_batch.py` and `python/pyo3/tests/test_replay.py` |
| D5.15 | yes | R2-4: `python/pyo3/tests/test_replay.py` test_batch_selectors_agree_with_scalars (0/1/3 lanes, int and Family selectors, scalar bit agreement, both precisions) and test_batch_selector_and_payload_errors (unknown/non-int selectors, counts, lane status payload, series BatchLengthError, coeffs dtype BufferError, out unchanged); batch_kernel selector values in `python/pyo3/tests/test_batch.py`; with test_transcript_batch and `python/pyo3/tests/test_batch.py` test_batch_errors/test_empty_batch_validation (dtype, stride, length, empty buffers) |
| D5.16 | yes | R2-4: replay matrix below: `capi/tests/replay.rs`, `wasm/tests/replay.mjs`, `python/tests/test_replay.py`, `python/pyo3/tests/test_replay.py`, `go/cgo/orthopolycgo_test.go`, `perl/t/02-part2.t`, `perl/t/03-part3.t`, `matlab/tests/test_replay.m` and the Go fixture tests; absent cgo groups are N |
| D6.1 | yes | R3-1: `public_item_docs_match_audit` in tests/sverif.rs; every fallible public function has an `# Errors` section, and `batch_kernel` has one that states it is infallible |
| D6.2 | SKIPPED | Recheck 4: F4 remains an open grade-B limit. All 29 citation labels are unread in this audit; no permitted source text exists in docs/sources/. The oracle and citation inventory checks pass but do not prove source reads. See the final findings and followups.md. |
| D6.3 | yes | R3-1: `public_item_docs_match_audit` in tests/sverif.rs; every public function names its f32 policy in its own doc |
| D6.4 | yes | R3-1: `public_item_docs_match_audit` in tests/sverif.rs; all 59 public core items have an example in their own doc, and the doctests run in the gate |
| D6.5 | yes | R3-2: table "R3-2: D6.5 edge comparison" below has one row per item; tests/sverif.rs `d6_5_bounded_rules_one_node_and_range_both_precisions`, `d6_5_f32_orders_through_20_and_one_node_solver_both_precisions` and `d6_5_overflow_and_one_point_edges_both_precisions` pass in f64 and f32 |
| D6.6 | yes | R3-5: `PLAN.md` "Scope of release 0.1" names capi/, wasm/, go/, python/, perl/, matlab/, excel/ and excel-xll/, and "Later, not in 0.1" names none of them; `README.md` names each; the D5 replay table has an Excel column; `tests/sverif.rs` binding_folders_are_named_in_plan_and_readme and binding_replays_have_inventory_guards_and_named_gaps |
| D7.1 | yes | Recheck 4: check_fixtures: 18 files match MANIFEST; generator/families route flow and headers inspected: 60-digit O, scipy X, no core call in oracle definitions |
| D7.2 | yes | R2-6 map in "D7.2-D7.4 route and bound audit": every public routine in f64 and f32 has fixture O and P assertions through tests/common; X (scipy) exists for the nine evaluators and nine Gauss rules; routes without scipy (Lobatto, Radau, recurrence, series, discrete, Golub-Welsch) name their independent alternative, not scipy |
| D7.3 | yes | R2-6: five tests in tests/sverif.rs shift oracle values to 1.5 times each declared bound (value, derivative scale, node, relative small weight, moment, alpha, beta, series) and observe rejection; 0.5 times is accepted; no tolerance changed |
| D7.4 | yes | R2-6: all 24 tests of tests/sverif.rs timed one by one (largest 25.40 s, new tests at most 2.77 s); zero ignored or skipped tests in tests/*.rs, so no ignore needs an open finding |
| D7.5 | yes | 54 retained inputs rechecked absent after f32/f64 rounding; 60-digit O values match recorded digits. Recheck dependencies differ from original pins; see oracle note |
| D7.6 | historical PASS; current gate pending | Earlier rechecks recorded GATE GREEN. Recheck 4 runs focused checks only under the session rule; the factory must run tools/gate.sh on the final head. No current full-gate pass is claimed. |

## Findings (recheck 1)

- F1 (grade B, still open): the executable checks added by the fix all pass. Closed portions are
  D1 signature/trait/error checks, D2.1-D2.10, D3.1-D3.15 (R2 core boundaries), D4.6-D4.13 and D7.1;
  evidence is in the table.
  Remaining SKIPPED statements each name their missing proof above. Passing fixture replays do not
  close requirements explicitly demanding fresh inputs, every argument position, or a complete audit.
  There is no ignored failing numerical test: this finding concerns missing verification, not a
  demonstrated numerical defect. Six follow-up blocks partition the remaining work in followups.md.
- No open C, D or F finding and no wrong computed value established in this recheck.
  Core, C and WASM crate grades remain B: core proof gaps and binding utility/error gaps prevent A.
  Present Go/Python/Perl/MATLAB surfaces retain the same B verification limitation.

## Recheck evidence

- `nice -n 10 cargo test --offline --locked -j 2 --test sverif`: original 12 passed, zero ignored,
  22.68 seconds. With all nine fresh fill forms added: 12 passed, zero ignored, 41.57 seconds while
  the gate ran concurrently; gate suites also pass in default (19.90 s), no_std (18.40 s) and SIMD
  (16.32 s) modes. `-- --ignored` runs zero tests. No test was disabled and no tolerance changed.
- `python3 -I -c "import mpmath"` fails with `ModuleNotFoundError`. The available isolated oracle environment imports
  mpmath 1.4.1, NumPy 2.5.5 and SciPy 1.18.1. Run the environment's Python with
  `-I tools/sverif/fresh_points.py --check` (read-only). Output: `check: 54 retained rows match oracle digits; no fixture collisions`. At 60 digits, `families.run` independently recomputes
  all 54 retained inputs: values/derivatives match all 17 recorded digits; magnitude columns match
  all six digits. The generator's fixture-key checks find no collision after either rounding.
  Repeated `scipy.special.eval_*` calls give a maximum discrepancy/magnitude of
  2.0354088784794536e-16. This is a newer-version recheck, not a claim to have rerun the pinned stack.
- Calling the fresh-point generator's `_rows` in memory selects different inputs with the installed
  versions. The retained generated TSV is unchanged; no reference was typed or replaced. Stored
  generator provenance remains mpmath 1.3.0 / SciPy 1.16.3. No upstream documentation or source was
  retrieved; inherited DLMF locators are via the seed specs, not newly read citations.
- Gate command: `TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" RUSTUP_TOOLCHAIN=1.100.1 nice -n 10 bash tools/gate.sh`.
  Installed 1.100.1 supplies the required targets; the default stable lacks aarch64. No toolchain,
  gate configuration, product source, spec, fixture or shared helper was changed.
- Gate result: exit 0; final line `GATE GREEN`. Default/no_std/SIMD and aarch64/QEMU pass;
  C/WASM/Go replay checks pass; ctypes reports 92 tests and PyO3 125 tests passed; Perl and
  MATLAB/Octave checks pass. No unavailable-tool/source gate stage was skipped. The added oracle
  checker also passes dedicated Ruff and positive/negative checks after the gate lint stage.

## Historical validation before recheck 1 (2026-12-06)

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

## F1 follow-up: executable checks and binding replay audit

`tests/sverif.rs` adds these checks in f64 and f32 (no ignored tests):

- `fresh_gauss_orders_both_precisions`: generator-produced order 6, absent from fixtures, for Legendre, Chebyshev T/U, Hermite/Hermite-E; route O nodes/weights meet O7.
- `skipped_gauss_both_precisions`: eleven rules and the recurrence solver, fixture O/X/P.
- `skipped_tables_both_precisions`: scalar/table recurrence, both series and both discrete methods, O/X/P.
- `all_error_variants_payload_and_display`: public failures check all five core variants, exact payload/name, Display and source in both precisions.
- `binding_replays_have_inventory_guards_and_named_gaps`: checks every C export and status against this audit and the existing replay inventory guards.

The statement table above is the current disposition; partial checks remain open. The table applies to both precisions, including each C `_f32` declaration. R = replay source covers the function; N = not exported.

The `*_ratio` and `*_i64` rows apply only when the plain C declaration exists.
U = not covered by the fixture replay. C number forms instead have example agreement
tests in `capi/tests/number_forms_generated.rs` and conversion error tests in
`capi/tests/number_forms.rs`. JavaScript number forms have example agreement and
conversion-error checks in `wasm/tests/number-forms.mjs`; they are outside fixture
replay (U). The other bindings defer these forms:
the forms of this language come with its own task.

C (`capi/tests/replay.rs`), WASM (`wasm/tests/replay.mjs`), ctypes (`python/tests/test_replay.py`), PyO3 (`python/pyo3/tests/test_replay.py`), Perl (`perl/t/02-part2.t`, `perl/t/03-part3.t`) and MATLAB (`matlab/tests/test_replay.m`) use Rust transcript/status or bit comparisons. Go fixture O/X/P: `go/eval_test.go`, `go/recurrence_test.go`, `go/rules_test.go`, `go/gauss_classical_test.go`, `go/golub_welsch_test.go`, `go/discrete_test.go`. Go cgo uses TestAgreement in `go/cgo/orthopolycgo_test.go` for its 17 exported numerical functions.

GAP: utility functions: they are outside numerical replay; contract tests prove them. In the three utility rows of the table, R means a contract or unit test covers the name. Proving files: C `capi/tests/sverif_contracts.rs`; WASM `wasm/tests/smoke.mjs`; Go `go/orthopoly_test.go`, `go/contracts_test.go`; ctypes `python/tests/test_contracts.py`; PyO3 `python/pyo3/tests/test_contracts.py`; Perl `perl/t/00-dist.t`; MATLAB `matlab/tests/test_errors.m`.

Excel columns: separate inventories for `excel/` (`excel/tests/replay.test.ts`) and `excel-xll/` (`excel-xll/tests/replay.c`, `excel-xll/tests/gap_replay.c`, `excel-xll/tests/gaps.h`). Both replay f64 only, so R does not cover the `_f32` declarations. N = that add-in does not export the function. The XLL harness checks family and version helpers against the C API and replays the associated Legendre and Zernike fixtures. Limits: the XLL replay runs only where the gate has the Windows cross compiler, target and wine; its recurrence functions take parameter-free families only.

| C declaration (also `_f32` where exported) | C | WASM | Go | Go cgo | ctypes | PyO3 | Perl | MATLAB | Excel Office.js | Excel XLL |
|---|---|---|---|---|---|---|---|---|---|---|
| `*_ratio`, `*_i64` | U | U | N | N | N | N | N | N | N | N |
| `rm_orthopoly_legendre_p`, `rm_orthopoly_legendre_p_with_derivative`, `rm_orthopoly_legendre_p_all`, `rm_orthopoly_chebyshev_t` | R | R | R | N | R | R | R | R | R | R |
| `rm_orthopoly_chebyshev_t_with_derivative`, `rm_orthopoly_chebyshev_t_all`, `rm_orthopoly_chebyshev_u`, `rm_orthopoly_chebyshev_u_with_derivative` | R | R | R | N | R | R | R | R | R | R |
| `rm_orthopoly_chebyshev_u_all`, `rm_orthopoly_hermite_h`, `rm_orthopoly_hermite_h_with_derivative`, `rm_orthopoly_hermite_h_all` | R | R | R | N | R | R | R | R | R | R |
| `rm_orthopoly_hermite_he`, `rm_orthopoly_hermite_he_with_derivative`, `rm_orthopoly_hermite_he_all`, `rm_orthopoly_laguerre_l` | R | R | R | N | R | R | R | R | R | R |
| `rm_orthopoly_laguerre_l_with_derivative`, `rm_orthopoly_laguerre_l_all`, `rm_orthopoly_gen_laguerre_l`, `rm_orthopoly_gen_laguerre_l_with_derivative` | R | R | R | N | R | R | R | R | R | R |
| `rm_orthopoly_gen_laguerre_l_all`, `rm_orthopoly_gegenbauer_c`, `rm_orthopoly_gegenbauer_c_with_derivative`, `rm_orthopoly_gegenbauer_c_all` | R | R | R | N | R | R | R | R | R | R |
| `rm_orthopoly_jacobi_p`, `rm_orthopoly_jacobi_p_with_derivative`, `rm_orthopoly_jacobi_p_all` | R | R | R | N | R | R | R | R | R | R |
| `rm_orthopoly_family_check`, `rm_orthopoly_family_is_symmetric` | R | R | R | N | R | R | N | R | R | R |
| `rm_orthopoly_family_support` | R | R | R | N | R | R | N | R | N | R |
| `rm_orthopoly_recurrence_coefficients` | R | R | R | N | R | R | R | R | R | R |
| `rm_orthopoly_recurrence_table`, `rm_orthopoly_chebyshev_series`, `rm_orthopoly_legendre_series`, `rm_orthopoly_gauss_legendre` | R | R | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_chebyshev_t`, `rm_orthopoly_gauss_chebyshev_u`, `rm_orthopoly_gauss_lobatto_legendre`, `rm_orthopoly_gauss_radau_legendre` | R | R | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_hermite`, `rm_orthopoly_gauss_hermite_e`, `rm_orthopoly_gauss_laguerre`, `rm_orthopoly_gauss_gen_laguerre` | R | R | R | R | R | R | R | R | R | R |
| `rm_orthopoly_gauss_gegenbauer`, `rm_orthopoly_gauss_jacobi`, `rm_orthopoly_gauss_from_recurrence`, `rm_orthopoly_stieltjes` | R | R | R | R | R | R | R | R | R | R |
| `rm_orthopoly_lanczos` | R | R | R | R | R | R | R | R | R | R |
| `rm_orthopoly_status_name` | R | N | N | N | N | N | N | R | N | N |
| `rm_orthopoly_version` | R | R | R | N | R | R | R | R | N | R |
| `rm_orthopoly_max_order` | R | R | R | N | R | R | N | R | N | R |
| `rm_orthopoly_complex_spherical_harmonic` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_real_spherical_harmonic` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_assoc_legendre_p` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_assoc_legendre_p_with_dtheta` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_assoc_legendre_p_all` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_assoc_legendre_p_orthonormal` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_assoc_legendre_p_orthonormal_all` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_assoc_legendre_p_schmidt` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_assoc_legendre_p_schmidt_all` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_zernike_radial` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_zernike_radial_with_derivative` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_zernike` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_zernike_with_gradient` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_zernike_wavefront` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_zernike_wavefront_with_gradient` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_zernike_fit` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_zernike_rms` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_zernike_rms_total` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_zernike_fit_work_len` | R | N | N | N | R | N | R | N | N | R |
| `rm_orthopoly_zernike_osa_to_nm` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_zernike_noll_to_nm` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_zernike_nm_to_osa` | R | N | N | N | R | N | R | N | R | R |
| `rm_orthopoly_zernike_nm_to_noll` | R | N | N | N | R | N | R | N | R | R |

Binding adapters compare numeric statuses, not exception names/Display. For every present binding the following dispositions apply; separate error unit tests do not establish replay coverage:

| Status | Replay coverage or named gap |
|---|---|
| `RM_ORTHOPOLY_OK` | Successful fixture calls in all present binding replays; C detail reset after a prior failure: `capi/tests/sverif_contracts.rs` independent_calls_refill_detail_and_null_detail_is_allowed. |
| `RM_ORTHOPOLY_INVALID_INPUT` | C `capi/tests/sverif_contracts.rs`; WASM `wasm/tests/smoke.mjs`; ctypes `python/tests/test_contracts.py`; PyO3 `python/pyo3/tests/test_contracts.py`; MATLAB `matlab/tests/test_errors.m`; Go `go/contracts_test.go`; cgo `go/cgo/orthopolycgo_test.go`; Perl replay `perl/t/02-part2.t`. |
| `RM_ORTHOPOLY_ORDER_TOO_LARGE` | C `capi/tests/sverif_contracts.rs`; WASM `wasm/tests/smoke.mjs`; ctypes `python/tests/test_contracts.py`; PyO3 `python/pyo3/tests/test_contracts.py`; MATLAB `matlab/tests/test_errors.m`; Go `go/contracts_test.go`; cgo `go/cgo/orthopolycgo_test.go`; Perl `perl/t/02-part2.t`, `perl/t/03-part3.t`. |
| `RM_ORTHOPOLY_LENGTH_MISMATCH` | C `capi/tests/sverif_contracts.rs`; WASM `wasm/tests/smoke.mjs`; ctypes `python/tests/test_contracts.py`; PyO3 `python/pyo3/tests/test_contracts.py`; MATLAB `matlab/tests/test_errors.m`; Go `go/contracts_test.go`; cgo `go/cgo/orthopolycgo_test.go`; Perl `perl/t/02-part2.t`. |
| `RM_ORTHOPOLY_EMPTY_SLICE` | C `capi/tests/sverif_contracts.rs`; WASM `wasm/tests/smoke.mjs`; ctypes `python/tests/test_contracts.py`; PyO3 `python/pyo3/tests/test_contracts.py`; MATLAB `matlab/tests/test_errors.m`; Go `go/contracts_test.go`; cgo `go/cgo/orthopolycgo_test.go`; Perl `perl/t/02-part2.t`. |
| `RM_ORTHOPOLY_NO_CONVERGENCE` | Publicly reachable (one-point Stieltjes; overflowing recurrence). C `capi/tests/mutants_1_error_detail.rs`; WASM `wasm/tests/smoke.mjs`; Go `go/contracts_test.go`; cgo `go/cgo/orthopolycgo_test.go`; ctypes `python/tests/test_contracts.py`; PyO3 `python/pyo3/tests/test_contracts.py`; Perl `perl/t/02-part2.t`; MATLAB `matlab/tests/test_errors.m`. |
| `RM_ORTHOPOLY_NULL_POINTER` | C only (pointer bindings): `capi/tests/sverif_contracts.rs` (scalar and array null, only status set). Other bindings pass no raw pointer: N. |
| `RM_ORTHOPOLY_PANIC` | Unreachable fallback: no public input induces a panic; mapping reviewed, not claimed reachable. |
| `RM_ORTHOPOLY_UNKNOWN_ERROR` | Unreachable fallback: every core error variant has its own code; mapping reviewed (C and PyO3 `_` arm), not claimed reachable. |
| `RM_ORTHOPOLY_UNKNOWN_FAMILY` | C `capi/tests/sverif_contracts.rs`; WASM `wasm/tests/smoke.mjs`; ctypes `python/tests/test_contracts.py`; PyO3 `python/pyo3/tests/test_contracts.py`; MATLAB `matlab/tests/test_errors.m`; Perl `perl/t/02-part2.t`. Go has no unknown-family error (N); cgo: R, `go/cgo/orthopolycgo_test.go`. |
Utility and error names outside replay are proved by the unit and contract tests above. Former retained GAPs, closed by R3-6: Perl `limit` is asserted in `perl/t/02-part2.t`; Go cgo status 9 is asserted in `go/cgo/orthopolycgo_test.go` (`TestUnknownFamilyStatus`); Go `Family.Check` returns nil for an out-of-range `FamilyKind`, recorded as a contract in `go/contracts_test.go` (`TestCheckOutOfRangeKind`); MATLAB single-precision payloads are asserted in `matlab/tests/test_errors.m`. No new finding. The MATLAB test was not run on this machine.

SVERIF: B 2026-12-06 9bb6fb1a4962386365d982cc791664aee4afd471

## R2 source and documentation audit (2026-12-06)

Sources read: the files of this repository only (src/, spec/, PLAN.md, PROVENANCE.md, AGENTS.md, README.md,
Cargo.toml). No upstream documentation, no upstream source and no citation source was read or retrieved.

### D1.28: upstream inventory limitation (F2)

Superseded on 2026-12-08 by "R3-4 upstream name map (D1.28)" at the end of this report.

PROVENANCE.md permits the documentation of mpmath 1.3.0, scipy 1.16.3 and numpy 2.3.5. None of it is in the
repository, and this offline run retrieved none, so no upstream public-name list exists to map. No upstream
name is listed here from memory. Close F2 by adding the pinned documentation (or a generated name list from
it) to the repository, then map each name to a PLAN row, a "Later, not in 0.1" exclusion or a scope gap.
The crate side of the map is the item table below: every public core name and its PLAN row. Scope gap:
`batch` (eval_batch, the two series batches, batch_kernel, BatchError, BATCH_CHUNK) has no PLAN row.

### D1.30 and D2.11: per-module evidence

Checked by `core_sources_allocate_nothing_and_confine_unsafe` in tests/sverif.rs: Cargo.toml
`[dependencies]` is `libm` only and `publish = false`; src/lib.rs has `forbid(unsafe_code)` without the
`simd` feature; no `Vec`, `Box`, `vec!`, `String`, `format!` or `alloc::` occurs in src/ outside `mod tests`;
`unsafe` occurs only in src/simd/, and each `unsafe {` block there has a `// SAFETY:` comment on the line
before it or a `# Safety` doc on its `unsafe fn`. Method column: from the module doc and the main loop.

| Module | Method read in source (PLAN point) | Alloc / unsafe | Existing Rust tests |
|---|---|---|---|
| recur (internal) | forward three-term recurrence and derivative, signed overflow (O5) | none / none | recur unit tests, tests/legendre.rs |
| legendre | recur with Legendre coefficients (O5) | none / none | tests/legendre.rs, tests/fixtures.rs |
| chebyshev | recur with T and U coefficients (O5) | none / none | tests/chebyshev.rs |
| hermite | recur, H and He (O5) | none / none | tests/hermite.rs |
| laguerre | recur, L and L^(alpha) (O5) | none / none | tests/laguerre.rs |
| gegenbauer, jacobi | recur with parameter checks (O4, O5) | none / none | tests/gegenbauer_jacobi.rs |
| recurrence | monic alpha_k, beta_k, beta_0 with ln_gamma (O9) | none / none | tests/recurrence.rs, tests/mutants_6_golub_welsch_recurrence.rs |
| gauss_legendre | Newton on P_n, cap 100 steps, weights from P_n' (O8) | none / none | tests/gauss_legendre_chebyshev.rs, tests/mutants_5_src_mod_gauss_legendre.rs |
| gauss_chebyshev | closed form (O8) | none / none | tests/gauss_legendre_chebyshev.rs |
| gauss_lobatto | Newton on the Lobatto/Radau polynomial (O8) | none / none | tests/gauss_lobatto.rs, tests/mutants_4_gauss_lobatto_src_mod.rs |
| golub_welsch | implicit QL on the Jacobi matrix, cap 30 n sweeps (O8) | none / none | tests/golub_welsch.rs, tests/mutants_golub_welsch.rs, tests/mutants_3_golub_welsch.rs |
| gauss_classical | QL start, two Newton steps, Christoffel weights (O8) | none / none | tests/gauss_classical.rs, tests/mutants_rules_and_recurrences.rs |
| series | Clenshaw, `b_k = c_k + 2 x b_{k+1} - b_{k+2}` and Table 18.9.1 form (O10) | none / none | tests/series.rs, tests/properties.rs |
| discrete | Stieltjes (orthonormal), Lanczos with reorthogonalization (O11) | none / none | tests/discrete.rs |
| batch | scalar kernels per lane; SIMD dispatch (no PLAN point) | none / SIMD only | tests/batch.rs, tests/batch_kernels.rs |
| float, error, family | libm-backed Float, Error, Family (O1, O3, O4) | none / none | unit tests, tests/edge_inputs.rs |

D2.11 stays SKIPPED: the method of each module agrees with its PLAN point and the tests above pass, but no
line-by-line comparison of each formula (initial and final recurrence steps, monic/orthonormal
conversions, each QL rotation) was written down.

### D6: public item table

E = own doc has `# Errors`; X = own doc has an example; F = own doc names f32. Checked against the source by
`public_item_docs_match_audit` in tests/sverif.rs. "-" in E means infallible or not a function.

| Module | Item | PLAN row | E | X | F |
|---|---|---|---|---|---|
| batch | `BATCH_CHUNK` | scope gap | - | y | n |
| batch | `BatchError` | scope gap | - | y | n |
| batch | `eval_batch` | scope gap | y | y | y |
| batch | `chebyshev_series_batch` | scope gap | y | y | y |
| batch | `legendre_series_batch` | scope gap | y | y | y |
| batch | `batch_kernel` | scope gap | y | y | y |
| chebyshev | `chebyshev_t` | seed | y | y | y |
| chebyshev | `chebyshev_t_with_derivative` | seed | y | y | y |
| chebyshev | `chebyshev_t_all` | seed | y | y | y |
| chebyshev | `chebyshev_u` | seed | y | y | y |
| chebyshev | `chebyshev_u_with_derivative` | seed | y | y | y |
| chebyshev | `chebyshev_u_all` | seed | y | y | y |
| discrete | `stieltjes` | DISCRETE-STIELTJES-AND-LANCZOS | y | y | y |
| discrete | `lanczos` | DISCRETE-STIELTJES-AND-LANCZOS | y | y | y |
| error | `MAX_ORDER` | seed | - | y | y |
| error | `Error` | seed | - | y | n |
| number | `ExactNumber` | ORTHOPOLY-NUMBER-TYPES | - | y | n |
| number | `Fraction` | ORTHOPOLY-NUMBER-TYPES | - | y | n |
| family | `Family` | seed | - | y | n |
| family | `check` | seed | y | y | y |
| family | `support` | seed | - | y | y |
| family | `is_symmetric` | seed | - | y | y |
| float | `Float` | seed | - | y | y |
| gauss_chebyshev | `gauss_chebyshev_t` | GAUSS-LEGENDRE-AND-GAUSS-CHEBYSHEV-RULES | y | y | y |
| gauss_chebyshev | `gauss_chebyshev_u` | GAUSS-LEGENDRE-AND-GAUSS-CHEBYSHEV-RULES | y | y | y |
| gauss_classical | `gauss_hermite` | GAUSS-HERMITE-LAGUERRE-GEGENBAUER-JACOBI-RULES | y | y | y |
| gauss_classical | `gauss_hermite_e` | GAUSS-HERMITE-LAGUERRE-GEGENBAUER-JACOBI-RULES | y | y | y |
| gauss_classical | `gauss_laguerre` | GAUSS-HERMITE-LAGUERRE-GEGENBAUER-JACOBI-RULES | y | y | y |
| gauss_classical | `gauss_gen_laguerre` | GAUSS-HERMITE-LAGUERRE-GEGENBAUER-JACOBI-RULES | y | y | y |
| gauss_classical | `gauss_gegenbauer` | GAUSS-HERMITE-LAGUERRE-GEGENBAUER-JACOBI-RULES | y | y | y |
| gauss_classical | `gauss_jacobi` | GAUSS-HERMITE-LAGUERRE-GEGENBAUER-JACOBI-RULES | y | y | y |
| gauss_legendre | `gauss_legendre` | GAUSS-LEGENDRE-AND-GAUSS-CHEBYSHEV-RULES | y | y | y |
| gauss_lobatto | `gauss_lobatto_legendre` | GAUSS-RADAU-AND-GAUSS-LOBATTO-LEGENDRE | y | y | y |
| gauss_lobatto | `gauss_radau_legendre` | GAUSS-RADAU-AND-GAUSS-LOBATTO-LEGENDRE | y | y | y |
| gegenbauer | `gegenbauer_c` | GEGENBAUER-AND-JACOBI-EVALUATION | y | y | y |
| gegenbauer | `gegenbauer_c_with_derivative` | GEGENBAUER-AND-JACOBI-EVALUATION | y | y | y |
| gegenbauer | `gegenbauer_c_all` | GEGENBAUER-AND-JACOBI-EVALUATION | y | y | y |
| golub_welsch | `gauss_from_recurrence` | GOLUB-WELSCH-IMPLICIT-QL-SOLVER | y | y | y |
| hermite | `hermite_h` | HERMITE-H-AND-HE-EVALUATION | y | y | y |
| hermite | `hermite_h_with_derivative` | HERMITE-H-AND-HE-EVALUATION | y | y | y |
| hermite | `hermite_h_all` | HERMITE-H-AND-HE-EVALUATION | y | y | y |
| hermite | `hermite_he` | HERMITE-H-AND-HE-EVALUATION | y | y | y |
| hermite | `hermite_he_with_derivative` | HERMITE-H-AND-HE-EVALUATION | y | y | y |
| hermite | `hermite_he_all` | HERMITE-H-AND-HE-EVALUATION | y | y | y |
| jacobi | `jacobi_p` | GEGENBAUER-AND-JACOBI-EVALUATION | y | y | y |
| jacobi | `jacobi_p_with_derivative` | GEGENBAUER-AND-JACOBI-EVALUATION | y | y | y |
| jacobi | `jacobi_p_all` | GEGENBAUER-AND-JACOBI-EVALUATION | y | y | y |
| laguerre | `laguerre_l` | LAGUERRE-AND-GENERALIZED-LAGUERRE-EVALUATION | y | y | y |
| laguerre | `laguerre_l_with_derivative` | LAGUERRE-AND-GENERALIZED-LAGUERRE-EVALUATION | y | y | y |
| laguerre | `laguerre_l_all` | LAGUERRE-AND-GENERALIZED-LAGUERRE-EVALUATION | y | y | y |
| laguerre | `gen_laguerre_l` | LAGUERRE-AND-GENERALIZED-LAGUERRE-EVALUATION | y | y | y |
| laguerre | `gen_laguerre_l_with_derivative` | LAGUERRE-AND-GENERALIZED-LAGUERRE-EVALUATION | y | y | y |
| laguerre | `gen_laguerre_l_all` | LAGUERRE-AND-GENERALIZED-LAGUERRE-EVALUATION | y | y | y |
| legendre | `legendre_p` | seed | y | y | y |
| legendre | `legendre_p_with_derivative` | seed | y | y | y |
| legendre | `legendre_p_all` | seed | y | y | y |
| lib | `VERSION` | ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | - | y | n |
| recurrence | `recurrence_coefficients` | MONIC-RECURRENCE-COEFFICIENTS | y | y | y |
| recurrence | `recurrence_table` | MONIC-RECURRENCE-COEFFICIENTS | y | y | y |
| series | `chebyshev_series` | CLENSHAW-CHEBYSHEV-AND-LEGENDRE-SERIES | y | y | y |
| series | `legendre_series` | CLENSHAW-CHEBYSHEV-AND-LEGENDRE-SERIES | y | y | y |

### Findings of R2 (documentation findings; no product doc was changed)

- F2 (D1.28): upstream inventory unavailable; see above.
- F3 (D6.1, D6.4): `batch_kernel` had no `# Errors` section; `BATCH_CHUNK`, `BatchError`,
  `MAX_ORDER`, `Error`, `Family`, `Float` and `VERSION` had no example in their own doc. Module or
  crate prose may cover them; this audit does not count inherited prose.
- F3 and F5 are closed by R3-1; the item table above shows the state after that row.
- F4 (D6.2): citations in item docs are inherited from the seed specs; no source was read by this audit.
- F5 (D6.3): 30 functions did not state their f32 policy in their own doc.
- F6 (D6.6): PLAN.md "Later, not in 0.1" still names other languages and its row table names only C and
  WebAssembly bindings, while go/, python/, perl/, matlab/, excel/ and excel-xll/ exist; README.md does
  not name excel/ or excel-xll/, and the D5 replay table has no Excel column.

## D7.2-D7.4 route and bound audit (R2-6, 2026-12-07)

### D7.2: routine, type and route map

Every row holds for f64 and f32: each named test runs both types (the per-module tests have an
`_f64`/`_f32` pair or replay both inside one test). O = mpmath oracle at 60 digits, X = scipy
reference, P = property route of `tests/common/`. Row counts are from the f64 fixture files.

| Public routine(s) | O | X | P | Test functions |
|---|---|---|---|---|
| `legendre_p`, `_with_derivative`, `_all` | eval.tsv, 220 rows | `x_ref`, 216 rows | parity, p_0' = 0 | `legendre.rs`: `legendre_p_replays_the_f64_fixtures`, `legendre_p_replays_the_f32_fixtures`, `legendre_p_with_derivative_replays_the_fixtures`, `legendre_p_all_replays_the_fixtures`; `sverif.rs`: `fresh_points_f64`, `fresh_points_f32` |
| `chebyshev_t`, `chebyshev_u` (and derivative and fill forms) | 220 rows each | 216 rows each | parity | `chebyshev.rs`: `chebyshev_t_replays_the_fixtures`, `chebyshev_u_replays_the_fixtures`; `sverif.rs`: `fresh_points_*` |
| `hermite_h`, `hermite_he` (all three forms) | 114 rows each | 108 rows each | parity | `hermite.rs`: `hermite_h_value_replays_f64_fixtures` to `hermite_he_all_replays_f32_fixtures` (12 tests); `sverif.rs`: `fresh_points_*` |
| `laguerre_l`, `gen_laguerre_l` (all three forms) | 148 and 584 rows | 144 and 576 rows | p_0' = 0 (no parity) | `laguerre.rs`: `laguerre_l_value_replays_f64` to `gen_laguerre_l_all_replays_f32` (12 tests); `sverif.rs`: `fresh_points_*` |
| `gegenbauer_c`, `jacobi_p` (all three forms) | 1088 and 1304 rows | 1080 and 1296 rows | parity (sym, swap) | `gegenbauer_jacobi.rs`: `gegenbauer_c_replays_f64` to `jacobi_p_all_replays_f32` (12 tests); `sverif.rs`: `fresh_points_*` |
| `gauss_legendre`, `gauss_chebyshev_t`, `gauss_chebyshev_u` | gauss.tsv, 151 nodes each | `x_ref`/`w_ref` on all nodes | w > 0, inside support, rising, symmetry, moments | `gauss_legendre_chebyshev.rs`: six `*_f64_replay`/`*_f32_replay`; `sverif.rs`: `skipped_gauss_both_precisions`, `fresh_gauss_orders_both_precisions` |
| `gauss_hermite`, `gauss_hermite_e`, `gauss_laguerre`, `gauss_gen_laguerre`, `gauss_gegenbauer`, `gauss_jacobi` | 151 to 906 nodes | all nodes | as above | `gauss_classical.rs`; `sverif.rs`: `skipped_gauss_both_precisions`, `fresh_gauss_orders_both_precisions` (Hermite forms), `fresh_remaining_rules_both_precisions` |
| `gauss_lobatto_legendre`, `gauss_radau_legendre` | 150 and 151 nodes | none (scipy has no such rule) | alternative: end nodes in support, moments, symmetry | `gauss_lobatto.rs`: `replay`; `sverif.rs`: `skipped_gauss_both_precisions`, `fresh_remaining_rules_both_precisions` |
| `gauss_from_recurrence` | oracle rules of gauss.tsv | none | alternative: the Gauss P checks on the rules of the oracle recurrence | `golub_welsch.rs`: `replay`; `sverif.rs`: `skipped_gauss_both_precisions`, `fresh_jacobi_matrices_both_precisions` |
| `recurrence_coefficients`, `recurrence_table` | recurrence.tsv, 1533 rows | none | alternative: beta > 0, alpha = 0 for symmetric families | `recurrence.rs`: `coefficients_replay_f64`, `coefficients_replay_f32`, `table_replays_f64`, `table_replays_f32`; `sverif.rs`: `skipped_tables_both_precisions`, `fresh_recurrence_both_precisions` |
| `chebyshev_series`, `legendre_series` | series.tsv, 140 rows each | none | alternative: direct sum of crate polynomials within twice the bound | `series.rs`: `chebyshev_series_replays_the_fixtures`, `legendre_series_replays_the_fixtures`; `sverif.rs`: `skipped_tables_both_precisions`, `fresh_series_both_precisions` |
| `stieltjes`, `lanczos` | discrete.tsv, 1300 rows each | none | alternative: beta > 0 on measures from oracle Gauss rules | `discrete.rs`: `stieltjes_replays_the_fixtures`, `lanczos_replays_the_fixtures`; `sverif.rs`: `skipped_tables_both_precisions`, `fresh_discrete_measures_both_precisions` |
| `Family::check`, `support`, `is_symmetric` | not numerical | not applicable | behaviour: errors and symmetry flag | `edge_inputs.rs` (`Family::check` no-panic sweep); `tables.rs` helper uses `is_symmetric` in every recurrence row; `sverif.rs`: `all_error_variants_payload_and_display` |

Rows with "none" in column X are not scipy validation. Their independent check is the named
alternative plus route O. This is a recorded limitation, not a gap in a scipy route.

### D7.3: just-outside-bound rejection

The new tests change oracle values, not the crate output, so each bound is used exactly as
declared. Each value is shifted by 1.5 times the bound (rejection required) and by 0.5 times
(acceptance required), for f64 and f32:

| Bound | Formula (unchanged) | Test function in tests/sverif.rs |
|---|---|---|
| Value | `k * eps * mag` | `eval_value_bound_rejects_just_outside_both_precisions` (all nine functions, every finite row) |
| Derivative scale | `k * eps * dmag` | `eval_derivative_scale_bound_rejects_just_outside_both_precisions` (no value failure is allowed) |
| Node | `kx * eps * s` | `gauss_node_weight_moment_bounds_reject_just_outside_both_precisions` |
| Small weight (relative) | `kw * eps * w_i` on the smallest weight; an absolute change of one eps is rejected too | same test, five rules |
| Moment | `tol * eps` | same test |
| Alpha, beta | `k_tol * eps * scale`, `k_tol * eps * beta` (relative) | `recurrence_alpha_beta_bounds_reject_just_outside_both_precisions` (discrete uses the same `check_ab`) |
| Series | `k * eps * mag` | `series_bound_rejects_just_outside_both_precisions` |

### D7.4: durations, skips and failures

Command: `RUSTUP_TOOLCHAIN=1.100.1 cargo test --offline --locked -j 2 --test sverif`, then each
test run alone with `--exact --test-threads=1` (debug build, wall seconds). All 24 pass.

| Test | s | Test | s |
|---|---|---|---|
| `skipped_tables_both_precisions` | 25.40 | `skipped_gauss_both_precisions` | 12.50 |
| `eval_derivative_scale_bound_rejects_just_outside_both_precisions` (new) | 2.77 | `eval_value_bound_rejects_just_outside_both_precisions` (new) | 2.59 |
| `fresh_points_f32` | 2.56 | `fresh_points_f64` | 2.51 |
| `fresh_gauss_orders_both_precisions` | 2.04 | `fresh_remaining_rules_both_precisions` | 0.83 |
| `gauss_node_weight_moment_bounds_reject_just_outside_both_precisions` (new) | 0.46 | `recurrence_alpha_beta_bounds_reject_just_outside_both_precisions` (new) | 0.39 |
| `order_too_large_names_n` | 0.14 | `fresh_recurrence_both_precisions` | 0.09 |
| `public_item_docs_match_audit` | 0.09 | `series_bound_rejects_just_outside_both_precisions` (new) | 0.08 |
| `binding_replays_have_inventory_guards_and_named_gaps` | 0.06 | `core_sources_allocate_nothing_and_confine_unsafe` | 0.03 |
| `fresh_series_both_precisions` | 0.03 | `non_finite_and_domain_errors` | 0.03 |
| `parity_symmetry` | 0.03 | `special_values` | 0.03 |
| `all_error_variants_payload_and_display` | 0.02 | `fresh_discrete_measures_both_precisions` | 0.02 |
| `fill_forms_reject_empty_slice_and_match_values` | 0.01 | `fresh_jacobi_matrices_both_precisions` | 0.01 |

Skips: `--ignored --list` gives 0 tests, and no file in `tests/` has `#[ignore]`. No test is
ignored, so no ignore must be tied to an open finding. Observable failures: each helper panics with
`failed rows` and lists each row (proven by the D7.3 tests and `tests/replay_guard.rs`). Each new
test takes less than 5 s, and each test takes less than one minute.

## Recheck 2 (2026-12-08)

Base 5a4d3f27bcef3da3d2b29b01f0b7c583c4065203, after the six SVERIF-FIX-R2 rows. This row changed
no line of src/, the bindings, spec/, fixtures, shared helpers, PLAN.md, README.md or Cargo.toml.

### Evidence

- Ignored tests: tests/sverif.rs has no `#[ignore]`, so no test had to be turned on. Every open
  finding is a missing proof or missing documentation, not a failing numerical test.
- `cargo test --offline --test sverif` (run by the gate, default and second build mode):
  `test result: ok. 40 passed; 0 failed; 0 ignored`, 1.63 s and 1.66 s. The 40 tests include the
  R2 additions (`d3_*`, `d4_*`, `binding_contract_matrix_names_existing_tests`,
  `fresh_guard_accepts_overlapping_fixture_orders`) and `public_item_docs_match_audit`, which
  confirms that the item table of D6 still matches the source docs.
- `git diff 9bb6fb1a..5a4d3f27 -- src` adds two unit tests in `mod tests` of src/golub_welsch.rs and
  src/recur.rs and no doc line, so F3, F5 and the doc side of F1 (D6.5) are unchanged.
- Oracle retry: `python3 -I -c 'import mpmath'` now succeeds. `python3 -I
  tools/sverif/fresh_points.py --check` prints `check: 54 retained rows match oracle digits; no
  fixture collisions`, `precision: 60; mpmath 1.3.0; numpy 2.3.5; scipy 1.16.3` and
  `max scipy discrepancy / magnitude: 2.0354088784794536e-16`. This is the pinned stack, so the
  recheck 1 version note is resolved for D2.2 and D7.5.
- SKIPPED retries: D1.28 and D6.2 need the pinned upstream documentation and the citation sources,
  not the oracle modules; none was read in this row. D2.11 and D6.5 need a written audit that no
  fix row supplied. D6.1, D6.3, D6.4 and D6.6 need product document changes outside this row.

### Findings (recheck 2)

- F1 (grade B, still open for D2.11 only; R3-2 closed D6.5 after this recheck): D1, D2.1-D2.10, D3.1-D3.15, D4.1-D4.13,
  D5.1-D5.16 and D7.1-D7.6 are closed (yes or PASS, evidence in the statement table). Follow-ups
  R3-2 (D6.5) and R3-3 (D2.11).
- F2 (grade B, closed by R3-4): D1.28, see "R3-4 upstream name map (D1.28)".
- F3 (grade B, closed by R3-1 after this recheck): D6.1, D6.4, own `# Errors` and examples were missing.
- F4 (grade B, still open after R3-4): D6.2, citation sources could not be read; see "R3-4 citation reads (D6.2)".
- F5 (grade B, closed by R3-1 after this recheck): D6.3, f32 policy was missing in 30 own docs.
- F6 (grade B, still open): D6.6, PLAN.md and README.md binding scope. Follow-up R3-5. Closed later by R3-5 (see the D6.6 row).
- Binding GAPs (Perl `limit`, Go cgo status 9, Go `Family.Check` range, MATLAB single payloads): closed by R3-6, see the note after the utility-names paragraph.
- No C, D or F finding and no wrong computed value. Core, C, WASM and the other binding grades
  stay B: all executable checks pass; the remaining gaps are documentation and audit gaps.

## R3-2: D6.5 edge comparison (rule, solver, discrete and series docs)

Edge list used: empty input, one-point input, overflow, and the limits (accepted range against the
fixture range, type-specific precision). dod.md holds no separate matrix, so these four columns
come from D6.5 and the F1 text. "documented" means the doc already had the text; "added" means this
row added a doc line (doc comments only; no code change). Tests are in tests/sverif.rs:
`d6_5_bounded_rules_one_node_and_range_both_precisions` (B), `d6_5_f32_orders_through_20_and_one_node_solver_both_precisions` (O),
`d6_5_overflow_and_one_point_edges_both_precisions` (V); each runs f64 and f32.

| Item | Empty | One point | Overflow | Limits (range, precision) | Test |
|---|---|---|---|---|---|
| `gauss_legendre` | documented | added (node 0, weight 2) | added (bounded outputs) | documented | B |
| `gauss_chebyshev_t` | documented | documented | added (bounded outputs) | documented | B |
| `gauss_chebyshev_u` | documented | documented | added (bounded outputs) | documented | B |
| `gauss_lobatto_legendre` | documented | documented (n = 1 invalid) | added (bounded outputs) | added (f32 through order 20) | B, O |
| `gauss_radau_legendre` | documented | added (node -1, weight 2) | added (bounded outputs) | added (f32 through order 20) | B, O |
| `gauss_hermite`, `gauss_hermite_e`, `gauss_laguerre` | documented | documented (examples) | documented (module and error text) plus added (error, not `Ok`) | added (f32 through order 20) | O, V |
| `gauss_gen_laguerre`, `gauss_jacobi` | documented | documented | documented plus added (error, not `Ok`) | added (f32 through order 20) | O, V |
| `gauss_gegenbauer` | documented | documented | documented plus added (error, not `Ok`) | added (f32 through order 20; very large `lambda` can give `Ok` with wrong weights) | O, V |
| `gauss_from_recurrence` | documented | added (`alpha[0]`, `beta[0]`) | added (`NoConvergence`, no infinite output) | added (f32 through order 20) | O, V |
| `stieltjes` | documented | added (and example) | documented (`NoConvergence` on a bad norm) | added (fixtures N <= 20) | V |
| `lanczos` | documented | added (and example) | added (no output check; `beta` can be infinite with `Ok`) | added (fixtures N <= 20) | V |
| `chebyshev_series` | documented | added (returns `coeffs[0]`) | added (infinite `Ok` outside `[-1, 1]`) | documented | V |
| `legendre_series` | documented | added (returns `coeffs[0]`) | added (infinite `Ok` outside `[-1, 1]`) | documented | V |

Status: the three `d6_5_*` tests pass (`cargo test --test sverif`, 43 passed), so D6.5 is yes.

Observed while writing test V, not fixed here (this row changes no code): `gauss_gegenbauer` with two
nodes and `lambda` = 1e200 (f64) or 1e30 (f32) returns `Ok` with weights `[0.5, 0.5]`. The total mass of
the weight function tends to zero like `sqrt(pi / lambda)`, so these weights are wrong. The doc comment
now states the limit. A code fix needs its own row.

## R3-3: line-by-line method audit (D2.11, 2026-12-08)

Each formula in the core source was compared by reading with its `spec/` formula (or summary) and PLAN
point. "match" means the code is the same expression or an algebraic rearrangement of it. Line ranges
are of the tree at 995b3d2f. No source file, spec file or PLAN.md was changed. No formula is wrong, so
there is no new finding and no new ignored test. The audit is a reading, not an executable proof; the
named tests of the per-module table are the executable side.

### Recurrence engine and evaluation families (PLAN O5)

| Source lines | Formula in the source | Spec formula / PLAN point | Result |
|---|---|---|---|
| src/recur.rs:29-30 | first step: p_{-1} = 0, p_0 = 1, k from 0 (C_0 multiplies 0) | p_0 = 1; O5 | match |
| src/recur.rs:30-39 | p_{k+1} = (A_k x + B_k) p_k - C_k p_{k-1}; last step k = n-1, result p_n | DLMF 18.9.1 form; O5 | match |
| src/recur.rs:48-54, 78-83 | p'_0 = 0; p'_{k+1} = A_k p_k + (A_k x + B_k) p'_k - C_k p'_{k-1} | O5 "and its derivative" | match |
| src/recur.rs:16-25, 33-35, 55-76 | overflow: sign of last finite term times signs of A_j x + B_j for the steps left | O5 | match; the derivative uses the same rule from p'_k, or p_k when p'_k = 0 |
| src/recur.rs:87-108 | fill: out[0] = 1, out[k+1] = p_{k+1}, same step; per-order overflow sign | O2, O5 | match |
| src/legendre.rs:11-18 | A = (2k+1)/(k+1), B = 0, C = k/(k+1) | legendre_p: (k+1) p_{k+1} = (2k+1) x p_k - k p_{k-1} | match |
| src/chebyshev.rs:13-15 | A_0 = 1, A_k = 2, B = 0, C = 1 | chebyshev_t: p_1 = x, p_{k+1} = 2x p_k - p_{k-1} | match |
| src/chebyshev.rs:17-19 | A = 2, B = 0, C = 1 | chebyshev_u: p_1 = 2x, same step | match |
| src/hermite.rs:10-12 | A = 2, B = 0, C = 2k | hermite_h | match |
| src/hermite.rs:14-16 | A = 1, B = 0, C = k | hermite_he | match |
| src/laguerre.rs:12-19 | A = -1/(k+1), B = (2k+1+alpha)/(k+1), C = (k+alpha)/(k+1); alpha = 0 for L | gen_laguerre_l, laguerre_l | match |
| src/gegenbauer.rs:8-17 | A = 2(k+lambda)/(k+1), B = 0, C = (k+2 lambda-1)/(k+1) | gegenbauer_c | match |
| src/jacobi.rs:11-13 | A_0 = (alpha+beta+2)/2, B_0 = (alpha-beta)/2 | jacobi_p: first step p_1 | match |
| src/jacobi.rs:14-21 | s = 2k+alpha+beta, d = 2(k+1)(k+alpha+beta+1); A = (s+1)(s+2)/d, B = (s+1)(alpha^2-beta^2)/(d s), C = 2(k+alpha)(k+beta)(s+2)/(d s) | jacobi_p: DLMF 18.9.2 for k >= 1 | match |

### Monic recurrence coefficients (PLAN O9)

| Source lines | Formula in the source | Spec formula (recurrence_coefficients) / PLAN point | Result |
|---|---|---|---|
| src/recurrence.rs:125-132 | Legendre alpha = 0, beta_0 = 2, beta_k = k^2/(4k^2-1) | same; h_0 | match |
| src/recurrence.rs:133-140 | T: beta_0 = pi, beta_1 = 1/2, beta_k = 1/4 | same; h_0 | match |
| src/recurrence.rs:141 | U: beta_0 = pi/2, beta_k = 1/4 | same; h_0 | match |
| src/recurrence.rs:142 | H: beta_0 = sqrt(pi), beta_k = k/2 | same; h_0 | match |
| src/recurrence.rs:143 | He: beta_0 = sqrt(2 pi), beta_k = k | same; h_0 | match |
| src/recurrence.rs:144-151 | Laguerre alpha_k = 2k+alpha+1, beta_0 = Gamma(alpha+1), beta_k = k(k+alpha) | same; h_0 | match |
| src/recurrence.rs:153-156 | Gegenbauer beta_0 = sqrt(pi) Gamma(lambda+1/2)/Gamma(lambda+1) | h_0 | match |
| src/recurrence.rs:157-161 | beta_1 = 1/(2(lambda+1)); beta_k = k(k+2 lambda-1)/(4(k+lambda)(k+lambda-1)) | same (beta_1 is the reduced form, no 0/0) | match |
| src/recurrence.rs:167-173 | Jacobi alpha_0 = (b-a)/(a+b+2); alpha_k = (b-a)(a+b)/(t(t+2)), t = 2k+a+b; 0 when a = b | (b^2-a^2)/((2k+a+b)(2k+a+b+2)); O9 exact zero | match |
| src/recurrence.rs:174-183 | beta_0 = 2^(a+b+1) Gamma(a+1) Gamma(b+1)/Gamma(a+b+2); beta_1 and beta_k as the spec | h_0; spec beta_1, beta_k | match |

### Gauss rules (PLAN O8)

| Source lines | Formula in the source | Spec formula / PLAN point | Result |
|---|---|---|---|
| src/gauss_legendre.rs:56-62 | start cos(pi(i+3/4)/(n+1/2)); middle node 0 | gauss_legendre | match |
| src/gauss_legendre.rs:65-73 | Newton x -= P_n/P_n'; stop at abs(step) <= 2 eps abs(x); cap 100 | Newton on P_n, "few eps" | match |
| src/gauss_legendre.rs:80-85 | w = 2/((1-x^2) P_n'^2); nodes -x, x | summary weight and symmetry | match |
| src/gauss_chebyshev.rs:53-63 | T: x = cos(pi(i+1/2)/n), w = pi/n, mirrored | gauss_chebyshev closed form | match |
| src/gauss_chebyshev.rs:112-124 | U: theta = pi(i+1)/(n+1), x = cos theta, w = pi/(n+1) sin^2 theta, mirrored | gauss_chebyshev closed form | match |
| src/gauss_lobatto.rs:23-36 | guarded Newton: iterate stays in (-1, 1); stop 4 eps; cap 64 | Newton iteration; O8 | match |
| src/gauss_lobatto.rs:87-92 | ends -1, 1 with w = 2/(n(n-1)) | gauss_lobatto summary | match |
| src/gauss_lobatto.rs:99-103 | step P'/P'' with P'' = (2x P' - n(n-1) P)/(1-x^2), P = P_{n-1} (Legendre differential equation) | zeros of P'_{n-1} | match |
| src/gauss_lobatto.rs:104-105 | w = 2/(n(n-1) P_{n-1}^2) | summary | match |
| src/gauss_lobatto.rs:158-159 | Radau node -1, w_0 = 2/n^2 | summary | match |
| src/gauss_lobatto.rs:162-167 | f = (P_{n-1}+P_n)/(1+x), step f/f' = S/(S' - S/(1+x)), S = P_{n-1}+P_n | Newton on the named polynomial | match |
| src/gauss_lobatto.rs:168-170 | w = (1-x)/(n^2 P_{n-1}^2) | summary | match |
| src/gauss_classical.rs:285-300 | monic table, off-diagonal sqrt(beta_{k+1}), mass beta_0, then the shared QL and refinement | gauss_hermite (also Laguerre, Gegenbauer, Jacobi) | match |

### Golub-Welsch: monic to orthonormal, implicit QL, refinement (PLAN O8)

| Source lines | Formula in the source | Spec formula (gauss_from_recurrence, gauss_hermite) | Result |
|---|---|---|---|
| src/golub_welsch.rs:95-98 | diagonal alpha_k, off-diagonal sqrt(beta_{k+1}) | summary J_n | match |
| src/golub_welsch.rs:158-160 | first eigenvector row starts as e_0; last off-diagonal 0 | carry first components | match |
| src/golub_welsch.rs:164-174 | deflate when abs(e_m) <= eps max(abs(d_m), abs(d_{m+1})) | implicit QL | match |
| src/golub_welsch.rs:175-180 | cap 30 n sweeps in total | convergence cap (item doc; dod D2.11) | match |
| src/golub_welsch.rs:182-185 | delta = (d_{l+1}-d_l)/2; mu = d_l - e_l^2/(delta + sign(delta) hypot(delta, e_l)); g = d_m - mu | Wilkinson shift | match |
| src/golub_welsch.rs:186-199 | each rotation: f = s e_i, b = c e_i, r = hypot(f, g), e_{i+1} = r, s = f/r, c = g/r; identity when r = 0 | implicit QL rotation | match |
| src/golub_welsch.rs:200-204 | g = d_{i+1}-p; t = (d_i-g)s + 2cb; p = st; d_{i+1} = g+p; g = ct-b (expanded for one rotation, this is G A G^T with rows (c,-s), (s,c)) | orthogonal similarity | match |
| src/golub_welsch.rs:205-207 | z_{i+1} = s z_i + c z_{i+1}; z_i = c z_i - s z_{i+1} (the same G) | first components | match |
| src/golub_welsch.rs:209-211 | last step of a sweep: d_l -= p, e_l = g, e_m = 0 | implicit QL | match |
| src/golub_welsch.rs:115-117 | w = beta_0 z^2 | summary w_i = beta_0 v_{i,0}^2 | match |
| src/golub_welsch.rs:229-248 | orthonormal: q_0 = 1, q_{k+1} = ((x-alpha_k) q_k - sqrt(beta_k) q_{k-1})/sqrt(beta_{k+1}), derivative alike, sum q_k^2 over k < n | gauss_hermite: q_k from the same coefficients | match |
| src/golub_welsch.rs:239-242 | last step keeps sqrt(beta_n) q_n and its derivative without the division | Newton quotient unchanged | match |
| src/golub_welsch.rs:123-132 | two Newton steps x -= q_n/q_n' | O8 "one or two" | match |
| src/golub_welsch.rs:133-134 | w = beta_0 / sum q_k^2 (q_0 = 1, mass normalized out) | w = 1/sum q_k^2 with q_0 = 1/sqrt(beta_0) | match |
| src/golub_welsch.rs:141-151 | insertion sort of (node, weight) pairs, rising | sort at the end | match |

The public `gauss_from_recurrence` also applies the Newton and Christoffel refinement, which
spec/gauss_from_recurrence.yaml `formula` does not name (its item doc does). It computes the same
quantity, so it is recorded here and is not a wrong formula.

### Series (PLAN O10) and discrete measures (PLAN O11)

| Source lines | Formula in the source | Spec formula / PLAN point | Result |
|---|---|---|---|
| src/series.rs:58-67 | b_N = b_{N+1} = 0; b_k = c_k + 2x b_{k+1} - b_{k+2}, k = N-1..1 | chebyshev_series Clenshaw | match |
| src/series.rs:68 | last step c_0 + x b_1 - b_2 (A_0 = 1) | sum = b_0 | match |
| src/series.rs:113-123 | b_k = c_k + (2k+1)/(k+1) x b_{k+1} - (k+1)/(k+2) b_{k+2}, down to b_0 | legendre_series | match |
| src/discrete.rs:102-107 | beta_0 = sum w; q_{-1} = 0, q_0 = 1/sqrt(beta_0) | stieltjes: orthonormal form | match |
| src/discrete.rs:109-117 | alpha_k = sum w x q_k^2; stop after the last alpha | alpha_k = (x p_k, p_k)/(p_k, p_k) | match |
| src/discrete.rs:119-136 | r = (x-alpha_k) q_k - sqrt(beta_k) q_{k-1}; beta_{k+1} = sum w r^2; q_{k+1} = r/sqrt(beta_{k+1}) | beta_k ratio of monic norms | match |
| src/discrete.rs:187-199 | insert node m: shift J down, c = sqrt(w_m)/h, s = sqrt(mass)/h, h = hypot of both; mass += w_m | lanczos: add the nodes one by one | match |
| src/discrete.rs:200-209 | rotation: d_j = c^2 a + 2cs t + s^2 b; d_{j+1} = s^2 a - 2cs t + c^2 b; e_j = cs(b-a) + (c^2-s^2) t | Givens similarity | match |
| src/discrete.rs:210-222 | bulge = s e_{j+1}; e_{j+1} *= c; next c, s zero the bulge; e_j = hypot | Givens rotations | match |
| src/discrete.rs:225-229 | alpha = diagonal, beta_0 = mass, beta_k = e_{k-1}^2 | summary monic coefficients | match |

Correction to the R2 per-module table: `lanczos` does no reorthogonalization. It is the plane-rotation
method of spec/lanczos.yaml. The words "Lanczos with full reorthogonalization" in PLAN O11 name the
reference implementation that sets the tolerance, not the crate method.

### batch, float, error, family (PLAN O1, O3, O4)

| Source lines | Formula in the source | Spec formula / PLAN point | Result |
|---|---|---|---|
| src/batch.rs:55-66 | coefficients taken from the scalar family functions | the family specs | match |
| src/batch.rs:107-123 | p_0 = 1, k = 0..n-1; a lane that overflows is redone by recur::value | O5 (no PLAN point for batch) | match |
| src/batch/kernel.rs:12-24 | (a x + b) p_k - c p_{k-1} per lane | O5 | match |
| src/batch/kernel.rs:26-39 | Chebyshev and Legendre Clenshaw steps | chebyshev_series, legendre_series | match |
| src/batch.rs:204-224 | step order, a_k, c_{k+1} and last step c_0 + x b_1 - b_2 as src/series.rs | O10 | match |
| src/simd/x86_64.rs:23, 53, 76 | the same three steps, separate multiply and add | the scalar kernels | match |
| src/simd/aarch64.rs:35-38, 96-101, 134-140 | the same three steps | the scalar kernels | match |
| src/family.rs:82-109 | alpha > -1, beta > -1, lambda > -1/2 and lambda != 0 | O4 | match |
| src/family.rs:131-137, 161-167 | supports; symmetric except Laguerre and Jacobi with a != b | O4 | match |
| src/float.rs:255-282 | sqrt, hypot, ln, exp, powf, sin, cos, ln_gamma map to libm (the ln_gamma arguments above are all positive) | O1 | match |
| src/error.rs | input checks only, no numerical formula | O3 | not applicable |

D2.11 is yes. F1 stays open for D6.5 only. The grade line of recheck 2 is not changed by this row.

SVERIF: B 2026-12-08 5a4d3f27bcef3da3d2b29b01f0b7c583c4065203

## R3-4 upstream name map (D1.28)

Command: `python3 -I tools/sverif/fresh_points.py --audit` prints both tables of the R3-4 sections;
`--audit --check` fails if this report differs. It needs the pinned versions and is not a gate step.
Read: names and docstrings of the installed packages (their documentation), no source.

Which names are listed:

- scipy.special: the "Orthogonal polynomials" index of the module documentation, the `*_roots` aliases
  and `gammaln`. PROVENANCE.md limits SciPy to `scipy.special`, so no `scipy.integrate` name was read
  or mapped.
- NumPy: all of `__all__` of `numpy.polynomial` and of its six basis modules.
- mpmath: top-level names whose name, or the first 300 characters of whose docstring, matches the
  polynomial and quadrature words in `_upstream_names`.

"row X" is the row of PLAN.md "Rows". A row mapping means the same mathematical quantity is in scope; it
does not claim equal signatures, non-integer degrees or complex arguments (the last are excluded by
PLAN.md "Later, not in 0.1"). A "gap" is a name that no PLAN row and no exclusion covers. A gap is a
record for the owner, not a request to add it. The `batch` scope gap of the R2 audit is unchanged.

306 names, read 2026-12-08.

| Module | Maps to | Names |
|---|---|---|
| scipy.special | row LAGUERRE-AND-GENERALIZED-LAGUERRE-EVALUATION | `assoc_laguerre`, `eval_genlaguerre`, `eval_laguerre` |
| scipy.special | gap G-CHEBYSHEV-CS (Chebyshev C and S on [-2, 2]) | `c_roots`, `chebyc`, `chebys`, `eval_chebyc`, `eval_chebys`, `roots_chebyc`, `roots_chebys`, `s_roots` |
| scipy.special | row GAUSS-HERMITE-LAGUERRE-GEGENBAUER-JACOBI-RULES | `cg_roots`, `h_roots`, `he_roots`, `j_roots`, `l_roots`, `la_roots`, `roots_gegenbauer`, `roots_genlaguerre`, `roots_hermite`, `roots_hermitenorm`, `roots_jacobi`, `roots_laguerre` |
| scipy.special | gap G-COEFFICIENT-OBJECTS (power-basis coefficient or series objects) | `chebyt`, `chebyu`, `gegenbauer`, `genlaguerre`, `hermite`, `hermitenorm`, `jacobi`, `laguerre`, `legendre` |
| scipy.special | row seed | `eval_chebyt`, `eval_chebyu`, `eval_legendre` |
| scipy.special | row GEGENBAUER-AND-JACOBI-EVALUATION | `eval_gegenbauer`, `eval_jacobi` |
| scipy.special | row HERMITE-H-AND-HE-EVALUATION | `eval_hermite`, `eval_hermitenorm` |
| scipy.special | gap G-SHIFTED (shifted polynomials and rules on [0, 1]) | `eval_sh_chebyt`, `eval_sh_chebyu`, `eval_sh_jacobi`, `eval_sh_legendre`, `js_roots`, `ps_roots`, `roots_sh_chebyt`, `roots_sh_chebyu`, `roots_sh_jacobi`, `roots_sh_legendre`, `sh_chebyt`, `sh_chebyu`, `sh_jacobi`, `sh_legendre`, `ts_roots`, `us_roots` |
| scipy.special | row seed (Float ln_gamma, O1) | `gammaln` |
| scipy.special | row GAUSS-LEGENDRE-AND-GAUSS-CHEBYSHEV-RULES | `p_roots`, `roots_chebyt`, `roots_chebyu`, `roots_legendre`, `t_roots`, `u_roots` |
| numpy.polynomial | gap G-NUMPY-NAMESPACE (submodule, class or print setting) | `Chebyshev`, `Hermite`, `HermiteE`, `Laguerre`, `Legendre`, `Polynomial`, `chebyshev`, `hermite`, `hermite_e`, `laguerre`, `legendre`, `polynomial`, `set_default_printstyle` |
| numpy.polynomial.polynomial | gap G-COEFFICIENT-OBJECTS (power-basis coefficient or series objects) | `Polynomial` |
| numpy.polynomial.polynomial | gap G-SERIES-ALGEBRA (series constants, arithmetic and trimming) | `polyadd`, `polydiv`, `polydomain`, `polyline`, `polymul`, `polymulx`, `polyone`, `polypow`, `polysub`, `polytrim`, `polyx`, `polyzero` |
| numpy.polynomial.polynomial | gap G-SERIES-ROOTS (companion matrix and roots of a polynomial or series) | `polycompanion`, `polyroots` |
| numpy.polynomial.polynomial | gap G-SERIES-CALCULUS (derivative and integral of a series) | `polyder`, `polyint` |
| numpy.polynomial.polynomial | gap G-FIT-INTERPOLATION (fitting, interpolation, extrema points) | `polyfit` |
| numpy.polynomial.polynomial | gap G-BASIS-CONVERSION (basis conversion and construction from roots) | `polyfromroots` |
| numpy.polynomial.polynomial | gap G-MULTIDIMENSIONAL (2-D and 3-D forms) | `polygrid2d`, `polygrid3d`, `polyval2d`, `polyval3d`, `polyvander2d`, `polyvander3d` |
| numpy.polynomial.polynomial | gap G-POWER-BASIS (monomial-basis polynomials) | `polyval`, `polyvalfromroots`, `polyvander` |
| numpy.polynomial.chebyshev | gap G-COEFFICIENT-OBJECTS (power-basis coefficient or series objects) | `Chebyshev` |
| numpy.polynomial.chebyshev | gap G-BASIS-CONVERSION (basis conversion and construction from roots) | `cheb2poly`, `chebfromroots`, `poly2cheb` |
| numpy.polynomial.chebyshev | gap G-SERIES-ALGEBRA (series constants, arithmetic and trimming) | `chebadd`, `chebdiv`, `chebdomain`, `chebline`, `chebmul`, `chebmulx`, `chebone`, `chebpow`, `chebsub`, `chebtrim`, `chebx`, `chebzero` |
| numpy.polynomial.chebyshev | gap G-SERIES-ROOTS (companion matrix and roots of a polynomial or series) | `chebcompanion`, `chebroots` |
| numpy.polynomial.chebyshev | gap G-SERIES-CALCULUS (derivative and integral of a series) | `chebder`, `chebint` |
| numpy.polynomial.chebyshev | gap G-FIT-INTERPOLATION (fitting, interpolation, extrema points) | `chebfit`, `chebinterpolate`, `chebpts2` |
| numpy.polynomial.chebyshev | row GAUSS-LEGENDRE-AND-GAUSS-CHEBYSHEV-RULES | `chebgauss`, `chebpts1` |
| numpy.polynomial.chebyshev | gap G-MULTIDIMENSIONAL (2-D and 3-D forms) | `chebgrid2d`, `chebgrid3d`, `chebval2d`, `chebval3d`, `chebvander2d`, `chebvander3d` |
| numpy.polynomial.chebyshev | row CLENSHAW-CHEBYSHEV-AND-LEGENDRE-SERIES | `chebval` |
| numpy.polynomial.chebyshev | row seed (all-orders fill form) | `chebvander` |
| numpy.polynomial.chebyshev | gap G-WEIGHT-FUNCTION (pointwise weight function) | `chebweight` |
| numpy.polynomial.legendre | gap G-COEFFICIENT-OBJECTS (power-basis coefficient or series objects) | `Legendre` |
| numpy.polynomial.legendre | gap G-BASIS-CONVERSION (basis conversion and construction from roots) | `leg2poly`, `legfromroots`, `poly2leg` |
| numpy.polynomial.legendre | gap G-SERIES-ALGEBRA (series constants, arithmetic and trimming) | `legadd`, `legdiv`, `legdomain`, `legline`, `legmul`, `legmulx`, `legone`, `legpow`, `legsub`, `legtrim`, `legx`, `legzero` |
| numpy.polynomial.legendre | gap G-SERIES-ROOTS (companion matrix and roots of a polynomial or series) | `legcompanion`, `legroots` |
| numpy.polynomial.legendre | gap G-SERIES-CALCULUS (derivative and integral of a series) | `legder`, `legint` |
| numpy.polynomial.legendre | gap G-FIT-INTERPOLATION (fitting, interpolation, extrema points) | `legfit` |
| numpy.polynomial.legendre | row GAUSS-LEGENDRE-AND-GAUSS-CHEBYSHEV-RULES | `leggauss` |
| numpy.polynomial.legendre | gap G-MULTIDIMENSIONAL (2-D and 3-D forms) | `leggrid2d`, `leggrid3d`, `legval2d`, `legval3d`, `legvander2d`, `legvander3d` |
| numpy.polynomial.legendre | row CLENSHAW-CHEBYSHEV-AND-LEGENDRE-SERIES | `legval` |
| numpy.polynomial.legendre | row seed (all-orders fill form) | `legvander` |
| numpy.polynomial.legendre | gap G-WEIGHT-FUNCTION (pointwise weight function) | `legweight` |
| numpy.polynomial.hermite | gap G-COEFFICIENT-OBJECTS (power-basis coefficient or series objects) | `Hermite` |
| numpy.polynomial.hermite | gap G-BASIS-CONVERSION (basis conversion and construction from roots) | `herm2poly`, `hermfromroots`, `poly2herm` |
| numpy.polynomial.hermite | gap G-SERIES-ALGEBRA (series constants, arithmetic and trimming) | `hermadd`, `hermdiv`, `hermdomain`, `hermline`, `hermmul`, `hermmulx`, `hermone`, `hermpow`, `hermsub`, `hermtrim`, `hermx`, `hermzero` |
| numpy.polynomial.hermite | gap G-SERIES-ROOTS (companion matrix and roots of a polynomial or series) | `hermcompanion`, `hermroots` |
| numpy.polynomial.hermite | gap G-SERIES-CALCULUS (derivative and integral of a series) | `hermder`, `hermint` |
| numpy.polynomial.hermite | gap G-FIT-INTERPOLATION (fitting, interpolation, extrema points) | `hermfit` |
| numpy.polynomial.hermite | row GAUSS-HERMITE-LAGUERRE-GEGENBAUER-JACOBI-RULES | `hermgauss` |
| numpy.polynomial.hermite | gap G-MULTIDIMENSIONAL (2-D and 3-D forms) | `hermgrid2d`, `hermgrid3d`, `hermval2d`, `hermval3d`, `hermvander2d`, `hermvander3d` |
| numpy.polynomial.hermite | gap G-OTHER-SERIES (Hermite and Laguerre series summation) | `hermval` |
| numpy.polynomial.hermite | row HERMITE-H-AND-HE-EVALUATION (all-orders fill form) | `hermvander` |
| numpy.polynomial.hermite | gap G-WEIGHT-FUNCTION (pointwise weight function) | `hermweight` |
| numpy.polynomial.hermite_e | gap G-COEFFICIENT-OBJECTS (power-basis coefficient or series objects) | `HermiteE` |
| numpy.polynomial.hermite_e | gap G-BASIS-CONVERSION (basis conversion and construction from roots) | `herme2poly`, `hermefromroots`, `poly2herme` |
| numpy.polynomial.hermite_e | gap G-SERIES-ALGEBRA (series constants, arithmetic and trimming) | `hermeadd`, `hermediv`, `hermedomain`, `hermeline`, `hermemul`, `hermemulx`, `hermeone`, `hermepow`, `hermesub`, `hermetrim`, `hermex`, `hermezero` |
| numpy.polynomial.hermite_e | gap G-SERIES-ROOTS (companion matrix and roots of a polynomial or series) | `hermecompanion`, `hermeroots` |
| numpy.polynomial.hermite_e | gap G-SERIES-CALCULUS (derivative and integral of a series) | `hermeder`, `hermeint` |
| numpy.polynomial.hermite_e | gap G-FIT-INTERPOLATION (fitting, interpolation, extrema points) | `hermefit` |
| numpy.polynomial.hermite_e | row GAUSS-HERMITE-LAGUERRE-GEGENBAUER-JACOBI-RULES | `hermegauss` |
| numpy.polynomial.hermite_e | gap G-MULTIDIMENSIONAL (2-D and 3-D forms) | `hermegrid2d`, `hermegrid3d`, `hermeval2d`, `hermeval3d`, `hermevander2d`, `hermevander3d` |
| numpy.polynomial.hermite_e | gap G-OTHER-SERIES (Hermite and Laguerre series summation) | `hermeval` |
| numpy.polynomial.hermite_e | row HERMITE-H-AND-HE-EVALUATION (all-orders fill form) | `hermevander` |
| numpy.polynomial.hermite_e | gap G-WEIGHT-FUNCTION (pointwise weight function) | `hermeweight` |
| numpy.polynomial.laguerre | gap G-COEFFICIENT-OBJECTS (power-basis coefficient or series objects) | `Laguerre` |
| numpy.polynomial.laguerre | gap G-BASIS-CONVERSION (basis conversion and construction from roots) | `lag2poly`, `lagfromroots`, `poly2lag` |
| numpy.polynomial.laguerre | gap G-SERIES-ALGEBRA (series constants, arithmetic and trimming) | `lagadd`, `lagdiv`, `lagdomain`, `lagline`, `lagmul`, `lagmulx`, `lagone`, `lagpow`, `lagsub`, `lagtrim`, `lagx`, `lagzero` |
| numpy.polynomial.laguerre | gap G-SERIES-ROOTS (companion matrix and roots of a polynomial or series) | `lagcompanion`, `lagroots` |
| numpy.polynomial.laguerre | gap G-SERIES-CALCULUS (derivative and integral of a series) | `lagder`, `lagint` |
| numpy.polynomial.laguerre | gap G-FIT-INTERPOLATION (fitting, interpolation, extrema points) | `lagfit` |
| numpy.polynomial.laguerre | row GAUSS-HERMITE-LAGUERRE-GEGENBAUER-JACOBI-RULES | `laggauss` |
| numpy.polynomial.laguerre | gap G-MULTIDIMENSIONAL (2-D and 3-D forms) | `laggrid2d`, `laggrid3d`, `lagval2d`, `lagval3d`, `lagvander2d`, `lagvander3d` |
| numpy.polynomial.laguerre | gap G-OTHER-SERIES (Hermite and Laguerre series summation) | `lagval` |
| numpy.polynomial.laguerre | row LAGUERRE-AND-GENERALIZED-LAGUERRE-EVALUATION (all-orders fill form) | `lagvander` |
| numpy.polynomial.laguerre | gap G-WEIGHT-FUNCTION (pointwise weight function) | `lagweight` |
| mpmath | gap G-OTHER-FUNCTIONS (not a classical orthogonal polynomial or Gauss rule) | `bell`, `bernpoly`, `cyclotomic`, `eigh`, `eigsy`, `ellipe`, `ellipf`, `ellipfun`, `ellippi`, `eulerpoly`, `ff`, `findpoly`, `jacobian`, `jtheta`, `pade`, `pcfd`, `pcfu`, `pcfv`, `pcfw`, `polyexp`, `polygamma`, `polylog`, `rf`, `svd`, `svd_r`, `taylor` |
| mpmath | gap G-FIT-INTERPOLATION (fitting, interpolation, extrema points) | `chebyfit` |
| mpmath | row seed | `chebyt`, `chebyu`, `legendre` |
| mpmath | row GAUSS-HERMITE-LAGUERRE-GEGENBAUER-JACOBI-RULES; row GAUSS-LEGENDRE-AND-GAUSS-CHEBYSHEV-RULES (its legendre01 type: G-SHIFTED) | `gauss_quadrature` |
| mpmath | row GEGENBAUER-AND-JACOBI-EVALUATION | `gegenbauer`, `jacobi` |
| mpmath | row HERMITE-H-AND-HE-EVALUATION | `hermite` |
| mpmath | row LAGUERRE-AND-GENERALIZED-LAGUERRE-EVALUATION | `laguerre` |
| mpmath | excluded: Later, not in 0.1 (associated Legendre functions and spherical harmonics) | `legenp`, `legenq`, `spherharm` |
| mpmath | gap G-SERIES-ROOTS (companion matrix and roots of a polynomial or series) | `polyroots` |
| mpmath | gap G-POWER-BASIS (monomial-basis polynomials) | `polyval` |
| mpmath | gap G-INTEGRATORS (integration of a caller function) | `quad`, `quadgl`, `quadosc`, `quadsubdiv`, `quadts` |

## R3-4 citation reads (D6.2)

Date 2026-12-08. No citation source was read: this run has no network access, and the repository holds
no copy of the DLMF, the papers or the books. The date 2026-11-29 is the read date that the docs
inherit from the specs; it is not a read by this audit. No locator is added. D6.2 stays SKIPPED.
To close it, a run that can open the DLMF sections must read each locator below. The papers and
books need a copy from the owner.

| Citation in item docs | Files under src/ | Read in this audit |
|---|---|---|
| 18.9.1 | batch.rs, chebyshev.rs, gegenbauer.rs, hermite.rs, jacobi.rs, laguerre.rs, legendre.rs, recur.rs, series.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| 18.9.15 | jacobi.rs, legendre.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| 18.9.19 | chebyshev.rs, gegenbauer.rs, legendre.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| 18.9.2 | jacobi.rs, recurrence.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| 18.9.21 | chebyshev.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| 18.9.23 | laguerre.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| 18.9.25 | hermite.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| 18.9.27 | hermite.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| 3.5.18 | discrete.rs, gauss_classical.rs, golub_welsch.rs, recurrence.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| 3.5.20 | discrete.rs, gauss_classical.rs, golub_welsch.rs, recurrence.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| 3.5.21 | gauss_legendre.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| 3.5.22 | gauss_chebyshev.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| 3.5.23 | gauss_chebyshev.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| 3.5.23–3.5.24 | gauss_chebyshev.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| 3.5.24 | gauss_chebyshev.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| 3.5.26 | gauss_classical.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| 3.5.26–3.5.28 | gauss_classical.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| 3.5.27 | gauss_classical.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| 3.5.28 | gauss_classical.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| 3.5.30 | discrete.rs, gauss_classical.rs, golub_welsch.rs, recurrence.rs, uncertain.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| 3.5.31 | discrete.rs, gauss_classical.rs, golub_welsch.rs, recurrence.rs, uncertain.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| Clenshaw (1955) | series.rs | unread (text not available); locator missing |
| Gautschi (2004) | discrete.rs | unread (text not available); locator missing |
| Golub and Welsch (1969) | gauss_classical.rs | unread (text not available); locator missing |
| Golub–Welsch | gauss_classical.rs, golub_welsch.rs | unread (text not available); locator missing |
| Gragg and Harrod (1984) | discrete.rs | unread (text not available); locator missing |
| Table 18.3.1 | chebyshev.rs, family.rs, gegenbauer.rs, hermite.rs, jacobi.rs, laguerre.rs, legendre.rs, recurrence.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| Table 18.9.1 | batch.rs, chebyshev.rs, gegenbauer.rs, hermite.rs, jacobi.rs, laguerre.rs, legendre.rs, series.rs | unread (no network in this run); spec author's read date 2026-11-29 only |
| no source text was read | gauss_lobatto.rs | unread: the docs name no source, locator missing |

## Recheck 3 (2026-12-09)

Base 02806108. This row changed no line of src/, the bindings, spec/, fixtures, shared helpers, PLAN.md,
README.md or Cargo.toml.

### Evidence

- Ignored tests: tests/sverif.rs has no `#[ignore]`, so no test had to be turned on. `cargo test --offline
  --test sverif` prints `test result: ok. 44 passed; 0 failed; 0 ignored` (2.20 s).
- Oracle retry: `python3 -I -c 'import mpmath'` succeeds. `python3 -I tools/sverif/fresh_points.py --check`
  prints `check: 54 retained rows match oracle digits; no fixture collisions` and `precision: 60; mpmath
  1.3.0; numpy 2.3.5; scipy 1.16.3`. No statement is SKIPPED for a missing oracle tool.
- Statement table: every statement is yes or PASS except D6.2 (SKIPPED). The R3 fix rows closed D1.28,
  D2.11, D6.1, D6.3, D6.4, D6.5 and D6.6; their rows above carry the evidence.
- D6.2 retry: no DLMF page, paper or book is available in this run (no network, no copy in the
  repository), so no locator can be recorded as read. Still SKIPPED with this reason.

### Findings (recheck 3)

- F1, F2, F3, F5, F6 and the binding GAPs: closed (evidence in the statement table and the R3 sections).
- F4 (grade B, still open): D6.2, the citations of the item docs have no recorded read locator. The code
  is not shown wrong; no test fails.
- No C, D or F finding and no wrong computed value. The grade is the grade of the one open finding.

SVERIF: B 2026-12-09 f52111e8


## Open-findings repair attempt (2026-12-31)

Recheck 3 leaves only F4/D6.2 open. `docs/sverif/followups.md` now records each
finding's disposition and every unread citation's reason. No citation read status,
locator, formula, tolerance or computed result was changed. No source text was
available to read in this offline checkout. This task forbids page fetches. The
follow-up table lists the permitted DLMF section addresses and the comparisons
needed for each inherited citation label. Papers and books remain unread with
missing locators and source-specific reasons. No fetch is pending. F4/D6.2 remains
unresolved pending source reads; independent numerical checks cannot replace them.

The citation table above was refreshed through `citations_table()` in
`tools/sverif/fresh_points.py`, including current derivative and recurrence
citations. Its 29 labels are all covered by the follow-up table. No added label
is marked independently read.

Focused validation in this attempt:

- `nice -n 10 cargo test --offline --locked -j 2 --test sverif`: 45 passed,
  0 failed, 0 ignored.
- The added `open_findings_have_actionable_offline_dispositions` test failed
  before repair with `18.9.1: missing DLMF page address`, then passed. Refreshing
  the citation inventory exposed `18.9.15: missing citation blocker`; adding
  the corresponding follow-ups made it pass again. The test runs in under 0.01 s.
- `python3 -I tools/sverif/fresh_points.py --audit --check`: report holds the
  current D1.28 name map and D6.2 citation table.
- `nice -n 10 cargo clippy --offline --locked -j 2 --test sverif -- -D warnings`:
  passed. `rustfmt --check --edition 2024 tests/sverif.rs`,
  `python3 -I tools/check_pages.py`, `python3 -I tools/lint/check_lints.py`
  and `git diff --check` passed.
- `python3 -I tools/sverif/fresh_points.py --check`: 54 retained rows match
  oracle digits; no fixture collisions; precision 60, mpmath 1.3.0, NumPy 2.3.5,
  SciPy 1.16.3. Maximum SciPy discrepancy divided by magnitude:
  2.0354088784794536e-16.
- `mw-test tests/sverif.rs` could not run the tests: its collection stage passed
  `--collect-only` to Cargo, which rejects that argument. The direct Cargo command
  above supplies the focused Rust result.
- No ignored test needed enabling. The full gate is deferred to the factory under
  this session's explicit instruction; no new full-gate result is claimed.


## Recheck 4 (2027-01-01)

Packet base: 63a0a132086facbbc50ad4717c48190d8fa4eb60. The inspected checkout
also contains the launcher-merged open-findings repair. This recheck changes only
verification tests, this report, follow-ups, the change-log part and worker notes.
It changes no numerical code, source citation, fixture, tolerance or task plan.

### Findings and grade

| Finding | Status | Grade | Recheck evidence |
|---|---|---|---|
| F1 | closed | - | `cargo test --offline --locked -j 2 --test sverif`: fresh numerical, boundary, property and all three `d6_5_` checks pass. D2.11's written formula comparison remains in “R3-3: line-by-line method audit”; the independent `fresh_points.py --check` recomputation passes. |
| F2 | closed | - | `python3 -I tools/sverif/fresh_points.py --audit --check` verifies the D1.28 upstream name map against the installed pinned documentation inventory. Scope gaps remain explicitly named rather than claimed as implemented. |
| F3 | closed | - | `public_item_docs_match_audit` passes in `tests/sverif.rs`, checking own Errors sections and examples against the item audit. |
| F4 | open limit | B | D6.2 remains unread: the 29-label generated citation table and `open_findings_have_actionable_offline_dispositions` agree with the source-specific blockers in followups.md. No permitted DLMF, paper or book text is present under docs/sources/; no source was fetched or independently read. |
| F5 | closed | - | `public_item_docs_match_audit` passes, including the f32 policy in each audited function's own documentation. |
| F6 | closed | - | `binding_folders_are_named_in_plan_and_readme` passes against the present PLAN.md and README.md, including both Excel surfaces. |
| Binding GAPs | closed | - | `binding_contract_matrix_names_existing_tests` and `binding_replays_have_inventory_guards_and_named_gaps` pass. The focused binding commands below recheck the executable contracts rather than accepting the repair label. |

The only open finding is F4, grade B, so the overall grade remains B. It is a
verification limit, not a demonstrated numerical defect. DLMF is permitted by
PROVENANCE.md but unavailable offline. Papers/books require a permitted copy;
the denylisted implementations and paid standards cannot substitute for them.
This task records the limit as instructed and does not invent locators or claim
that numerical agreement establishes source provenance.

### Retries of SKIPPED and no statements

The statement table has one current SKIPPED statement, D6.2. Its 29 generated
citation labels still say unread; `--audit --check` confirms that none was lost
from the report. The only files under docs/sources/ are CI template material,
which supplies none of the required mathematical source texts.
Historical SKIPPED claims for D1.28, D2.11, D6.1, D6.3-D6.6 and missing oracle
modules are superseded by the evidence in this recheck. The R2 “no” item-doc
cells are checked against current item docs by `public_item_docs_match_audit`;
they are not outstanding failures. Both Python imports and the oracle retry
run with the default isolated interpreter, so no fallback interpreter is needed.

### Focused execution evidence

The baseline SVERIF suite passes: 45 passed, 0 failed, 0 ignored (12.04 s).
The new `final_recheck_grade_matches_open_findings` first failed with
`missing final recheck` before these report edits. It checks that every finding
is listed, closures name executable evidence, and the last grade line is the
lowest open grade with the packet base and date.

- `python3 -I -c 'import mpmath'`: exit 0.
- `python3 -I tools/sverif/fresh_points.py --check`: 54 retained rows match oracle
  digits; no fixture collisions; precision 60, mpmath 1.3.0, NumPy 2.3.5,
  SciPy 1.16.3. Maximum SciPy discrepancy/magnitude: 2.0354088784794536e-16.
- `python3 -I tools/sverif/fresh_points.py --audit --check`: report holds the
  current D1.28 name map and D6.2 citation table.
- `python3 -I tools/check_fixtures.py`: 18 files match tests/fixtures/MANIFEST.
- `python3 -I tools/check_pages.py`: check_pages: ok.

The final default SVERIF run passes 46 tests, 0 failed, 0 ignored (10.42 s).
The no-default-features run also passes 46 tests (10.71 s), and the SIMD run
passes 46 tests (11.49 s). The new grade test
runs in under 0.01 s. Focused validation additionally records:

| Command (repository root unless noted) | Observed result |
|---|---|
| `nice -n 10 cargo test --offline --locked -j 2 -p ricemath-orthopoly-capi --test sverif_contracts --test mutants_1_error_detail` | 5 contract tests and 2 overflow-detail tests pass, both precisions. |
| `nice -n 10 cargo test --offline --locked -j 2 --doc` | 126 passed, 0 failed, 0 ignored. |
| `node wasm/tests/smoke.mjs target/wasm32-unknown-unknown/release/ricemath_orthopoly_wasm.wasm` | wasm smoke: 40695 checks passed; module built from this checkout. |
| From `go/`: selected Go contracts (command below) | Pass, 0.004 s; includes out-of-range Family.Check. |
| `PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ORTHOPOLY_LIB="$PWD/target/release/libricemath_orthopoly_capi.so" python3 -m pytest -q -p no:cacheprovider python/tests/test_contracts.py` | 2 passed, 0.05 s. |
| `RICEMATH_ORTHOPOLY_LIB="$PWD/target/release/libricemath_orthopoly_capi.so" RICEMATH_ORTHOPOLY_RESULTS="$PWD/target/sverif-fixture-results.tsv" prove -I perl/lib perl/t/02-part2.t` | 231 tests pass; includes Perl limit payload. |
| `octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); assert(test('matlab/tests/test_errors.m', 'quiet'));"` | Exit 0, including single-precision payloads; Octave prints its shutdown execution_exception diagnostic after success. |
| `nice -n 10 cargo clippy --offline --locked -j 2 --test sverif -- -D warnings` | Exit 0. |
| `rustfmt --check --edition 2024 tests/sverif.rs` | Exit 0. |
| `python3 -I tools/lint/check_lints.py` | lint standard v1: ok, 5 baseline exceptions; no exception added. |
| `git diff --check` | Exit 0. |

The targeted cgo run passes (0.007 s), including unknown-family status 9:

```sh
# From go/, with CGO_ENABLED=1 and the local/cache environment described below:
go test -p 2 -tags ricemath_capi -count=1 -run 'Test(BindingErrorContracts|Errors|UnknownFamilyStatus)$' ./cgo
```

Go contract selection (from `go/`):

```sh
go test -p 2 -count=1 -run 'Test(BindingErrorContracts|FamilyContracts|CheckOutOfRangeKind)$' .
```

Native bindings use the C release library built from this checkout. The replay
transcript is generated by `cargo run --offline --locked -j 2 --quiet --release
-p ricemath-orthopoly-wasm --example fixture_results`, not a hand-entered fixture.
Go runs use local toolchains, disabled module downloads, two workers and a
writable target cache. Perl uses the installed dependency environment.
`mw-test tests/sverif.rs` fails collection because the wrapper passes
`--collect-only` to Cargo; the direct Cargo runs above are the Rust proof.

D7.6 is explicitly pending for the final head. The session prohibits a whole-gate
run because it exceeds the available validation budget. The factory must run
`tools/gate.sh` and observe exit 0 and final line `GATE GREEN`; prior gate results
are historical evidence only. No gate step or check has been weakened.

SVERIF: B 2027-01-01 63a0a132086facbbc50ad4717c48190d8fa4eb60
