# PLAN: ricemath-orthopoly

Status 2026-11-30: all rows of release 0.1 are done. Version 0.1.0 is ready for the owner to publish;
nothing is published and `publish = false` remains set. The release checklist is in
`docs/release-checklist-0.1.md`. Plan source: the owner's `ricemathplan` directory
(domains/num-numerics-core.md row NUM-7, which feeds NUM-2 `ricemath-quad`; 08-owner-decisions.md;
14-citations-and-validation.md).

## Scope of release 0.1

Classical orthogonal polynomials and their Gauss rules, for `f32` and `f64`:

- Values by the three-term recurrence, each with a form that also gives the first derivative and a form
  that fills a slice with `p_0..p_n`: Legendre `P_n`, Chebyshev `T_n` and `U_n` (seed), Hermite `H_n` and
  `He_n`, Laguerre `L_n` and generalized Laguerre `L_n^(alpha)`, Gegenbauer `C_n^(lambda)`, Jacobi
  `P_n^(alpha, beta)`.
- The monic recurrence coefficients `alpha_k`, `beta_k` of each family (`beta_0` = the integral of the
  weight), one at a time or as a table.
- Gauss rules written into caller slices: Gauss-Legendre (Newton on `P_n`), Gauss-Chebyshev of the first
  and second kind (closed form), Gauss-Radau and Gauss-Lobatto for the Legendre weight, the general
  Golub-Welsch routine (implicit QL on the Jacobi matrix, no allocation), and Gauss-Hermite, Gauss-Hermite-E,
  Gauss-Laguerre, generalized Gauss-Laguerre, Gauss-Gegenbauer and Gauss-Jacobi built on it.
- Clenshaw summation of a Chebyshev series and of a Legendre series.
- Recurrence coefficients of a discrete measure: the discrete Stieltjes procedure and the Lanczos method.

Bindings in this repository, in scope (the rows table below does not list each of them):

- `capi/`: the C library.
- `wasm/`: the WebAssembly module and its JavaScript wrapper.
- `go/`: the Go port, with the cgo agreement package `go/cgo/`.
- `python/`: the Python package (ctypes), with the pyo3 module in `python/pyo3/`.
- `perl/`: the Perl module.
- `matlab/`: the MATLAB and Octave functions.
- `excel/`: the Office.js Excel add-in.
- `excel-xll/`: the XLL add-in for Excel for Windows.
- `r/`: the R package. It calls the C library through `.Call`.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; no dependency on another ricemath crate (a private git dependency cannot be fetched by the
offline gate); dependency `libm` only, no dev-dependency.

Adjustment to the recommended scope (2026-11-29): Gauss-Radau and Gauss-Lobatto are in 0.1 (one row; the
oracle needs only the Legendre functions). The Golub-Welsch routine is a public routine of its own
(`gauss_from_recurrence`), so the rules of the non-Legendre families are thin wrappers; its row and the
discrete-measure row read their input coefficients from the fixtures, so they need no other row. Route X of
Gauss-Lobatto and Gauss-Radau has no scipy routine: the closed-form moments are the second route.

Later, not in 0.1: fast O(n) Gauss rules for large orders (Hale-Townsend, Glaser-Liu-Rokhlin), Kronrod
extensions (they are in `ricemath-quad`), the modified Chebyshev algorithm, associated Legendre functions and
spherical harmonics, the Chebyshev polynomials of the third and fourth kind, orthonormal scaled forms for
very high order, complex arguments, the platform matrix of the owner decision of 2026-11-28 (a row of its own after 0.1).

## Design points

| # | Point |
|---|---|
| O1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants and operations the routines need (`abs`, `copysign`, `min`, `max`, `sqrt`, `hypot`, `ln`, `exp`, `powf`, `sin`, `cos`, `ln_gamma`, conversions `from_f64`, `from_usize`, `to_f64`). All of them except `abs`, `copysign`, `min`, `max` go through `libm`. |
| O2 | No allocation. A routine that makes an array writes it into a slice of the caller, and the length of the slice is the order: `legendre_p_all(x, out)` fills `P_0..P_{len-1}`; `gauss_legendre(nodes, weights)` makes the rule of `nodes.len()` points. A routine that needs scratch space takes `work: &mut [T]` with a stated length (`n` for the Golub-Welsch based rules, `2 N` for Stieltjes and Lanczos). |
| O3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `OrderTooLarge { name, value, max }`, `LengthMismatch { name, expected, found }`, `EmptySlice { name }`, `NoConvergence { reason }`. Input rules, checked first, in argument order, before any work: an order `n`, an index `k` or a slice length above `MAX_ORDER = 2^20` is `OrderTooLarge` (a negative order cannot exist: the type is `usize`); `x` NaN or infinite is `InvalidInput "x"`; a family parameter outside its rule is `InvalidInput` with its name (`"alpha"`, `"beta"`, `"lambda"`); an empty slice is `EmptySlice`; slices whose lengths do not agree are `LengthMismatch` with the name of the second slice; a NaN node or coefficient, or a weight that is not finite and greater than 0, is `InvalidInput "nodes"`, `"coeffs"` or `"weights"`; Gauss-Lobatto with one node is `InvalidInput "nodes"`. `MAX_ORDER = 2^20` keeps every integer coefficient of the recurrences exact in `f32`. Helpers: `crate::error::{check_order, check_finite, check_above, check_slice, check_len}`. |
| O4 | `Family<T>` (`#[non_exhaustive]`): `Legendre`, `ChebyshevT`, `ChebyshevU`, `HermiteH`, `HermiteHe`, `Laguerre { alpha }`, `Gegenbauer { lambda }`, `Jacobi { alpha, beta }`, with `check()` (parameter rules of DLMF Table 18.3.1: `alpha > -1`, `beta > -1`, `lambda > -1/2` and `lambda != 0`), `support()` and `is_symmetric()`. The crate refuses parameters outside the orthogonality rules, also where the polynomial itself exists. |
| O5 | Evaluation: the forward recurrence of DLMF 18.9.1, `p_{k+1} = (A_k x + B_k) p_k - C_k p_{k-1}`, and its derivative, in the crate-internal `src/recur.rs` (seed). Every finite `x` is accepted. Overflow: when a term is no longer finite, the routine returns an infinity whose sign is the sign of the last finite term times the signs of `A_j x + B_j` for the steps left; that is the true sign when `x` is outside the zeros (for example Hermite of high order at large `|x|`). This is a documented result, not an error. Inside the zeros, a value above the type maximum has no accuracy promise. |
| O6 | Accuracy of evaluation (fixtures `eval.tsv`, `eval_f32.tsv`): `|y - o| <= k eps mag`, `mag = (n + 1) max_{j<=n} |p_j(x)|` (and the same for the derivative with `p_j'`). `k` per function and file is the smallest power of two at least 4 times the largest error of a straight float recurrence (numpy, same type), at least 32; today `k = 32` for every function and type. Measured in the seed: `legendre_p` 0.66 (f64) and 1.69 (f32), `chebyshev_t` 0.98 (f32), `chebyshev_u` 1.35 (f32) in units of `eps mag`. The fixtures hold `n` in {0..5, 8, 13, 20, 33, 50, 100} and `x` in [-3, 10] (Hermite to 20, and `n = 300` at `x = +-40`; Laguerre in [-6, 300]). |
| O7 | Gauss rules (fixtures `gauss.tsv`, `moments.tsv`): nodes in rising order, `|y_x - x| <= kx eps s` with `s` the largest `|x|` of the rule, weights `|y_w - w| <= kw eps w` (relative, also for the small weights). `kx`, `kw` per node: at least 32, at least `8 (n + c)` with `c` the condition of the node (`mag_n / (|p_n'| s)`) or of the weight (`s |d ln lambda / dx|`, `lambda` the Christoffel function), and at least 4 times the largest error of a straight float implementation (Golub-Welsch eigenvalues in the type, two Newton steps, Christoffel weights). The largest values at `n = 50`: `kx` 512 (Gegenbauer 4096), `kw` 2048 (Hermite) to 65536 (Laguerre, Radau). Route P: rising order, nodes inside the support, positive weights, symmetry for an even weight, and the moments `j` in {0, 1, 2, 2n-2, 2n-1} (Lobatto `2n-3`, Radau `2n-2`) within `t eps`, `t` the first-order propagation of the node and weight bounds. Orders: {1..5, 8, 10, 16, 20, 32, 50} (f32 to 20). |
| O8 | Method per family. Legendre: Newton on `P_n` with the seed evaluation (start values from the cosine form), weights from `P_n'`. Chebyshev: closed form (DLMF 3.5.22 to 3.5.24). Lobatto and Radau: Newton on the polynomial of the formula (the inner nodes are the Gauss-Jacobi (1, 1) and (0, 1) nodes). Hermite, Laguerre, Gegenbauer, Jacobi: Golub-Welsch (`gauss_from_recurrence`, implicit QL with the first eigenvector components) for the start, then one or two Newton steps on the orthonormal polynomial and Christoffel weights `1 / sum q_k^2` (plain Golub-Welsch weights lose relative accuracy for the small weights and do not meet `kw`). |
| O9 | Recurrence coefficients (fixture `recurrence.tsv`): `|y_alpha - alpha| <= k eps (|alpha| + sqrt(beta))`, `|y_beta - beta| <= k eps beta`, `k` at least 16 (up to 64 for Gegenbauer and Jacobi, from `beta_0` with `ln_gamma`); `alpha_k = 0` exactly for a symmetric family. `k` in 0..64 and {100, 1000, 100000, 2^20}. |
| O10 | Series (fixture `series.tsv`): Clenshaw with the coefficients of DLMF Table 18.9.1; `|y - o| <= k eps sum |c_k|`, `k = 16`; `x` in [-1, 1], `N` in {1, 2, 5, 16, 50}. Route P: the direct sum with the seed evaluation. |
| O11 | Discrete measures (fixture `discrete.tsv`): the input is the oracle Gauss rule of `n` points (rounded to the type), the output the first `n` coefficients of the family. `k` per method, rule and `n`: at least 64 and 4 times the error of a straight float implementation (Stieltjes in orthonormal form; Lanczos with full reorthogonalization); `n <= 20`. Every rule met this rule with `k = 64` in both types. |
| O12 | One public module per routine group (`hermite`, `laguerre`, `gegenbauer`, `jacobi`, `recurrence`, `gauss_legendre`, `gauss_chebyshev`, `gauss_lobatto`, `golub_welsch`, `gauss_classical`, `series`, `discrete`), declared in the seed. A stub holds only its doc (row, signatures, spec names, method). Only `legendre` and `chebyshev` are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. No dev-dependency; `tests/common/mod.rs` switches off `dead_code` for itself only. |

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
routines are set from the condition of the problem and from a straight float implementation in the generator,
not from the code of the row. If a row cannot meet a tolerance with a correct method, the author stops, does
not change the fixture, and writes in the commit message: the routine, the fixture rows (rule, parameters,
`n`, index), the largest measured error in units of the fixture bound, and the method used. The owner then
decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `legendre`, `chebyshev`, recurrence engine, oracle, fixtures, stubs, specs, gate | - |
| HERMITE-H-AND-HE-EVALUATION | `hermite`: 6 routines | - |
| LAGUERRE-AND-GENERALIZED-LAGUERRE-EVALUATION | `laguerre`: 6 routines | - |
| GEGENBAUER-AND-JACOBI-EVALUATION | `gegenbauer`, `jacobi`: 6 routines | - |
| MONIC-RECURRENCE-COEFFICIENTS | `recurrence`: `recurrence_coefficients`, `recurrence_table` | - |
| GAUSS-LEGENDRE-AND-GAUSS-CHEBYSHEV-RULES | `gauss_legendre`, `gauss_chebyshev`: 3 routines | - |
| GAUSS-RADAU-AND-GAUSS-LOBATTO-LEGENDRE | `gauss_lobatto`: 2 routines | - |
| CLENSHAW-CHEBYSHEV-AND-LEGENDRE-SERIES | `series`: 2 routines | - |
| GOLUB-WELSCH-IMPLICIT-QL-SOLVER | `golub_welsch`: `gauss_from_recurrence` | - |
| DISCRETE-STIELTJES-AND-LANCZOS | `discrete`: `stieltjes`, `lanczos` | - |
| GAUSS-HERMITE-LAGUERRE-GEGENBAUER-JACOBI-RULES | `gauss_classical`: 6 routines | recurrence row, Golub-Welsch row |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for every routine, error detail struct, header, C smoke test, thread test, fixture replay through C with equal bits, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -5 | WebAssembly module `wasm/`, JavaScript wrapper `wasm/js/` with `.d.ts`, smoke test and types check, fixture replay under Node with equal bits, docs/wasm.md | C-LIBRARY-1 to -7 |

Each function row edits only its own module file(s) and spec files and creates its own test file, so the nine
rows without a dependency run in parallel without conflicts.

## Not measured or not done in the seed

- The no_std build for `thumbv7em-none-eabihf` is a SKIPPED line in the gate when the target is not
  installed. `cargo test --no-default-features` runs the no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- The Gauss, recurrence, series and discrete tolerances are not yet met by crate code (no code exists);
  the seed tests prove that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`).
- scipy (route X) agrees with route O within 1e-9 at every fixture row (no row lost its `x_ref`).
