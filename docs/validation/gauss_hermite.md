# gauss_hermite

Function: gauss_hermite
Function: gauss_hermite_e

```rust
pub fn gauss_hermite<T: Float>(nodes: &mut [T], weights: &mut [T], work: &mut [T]) -> Result<(), Error>
pub fn gauss_hermite_e<T: Float>(nodes: &mut [T], weights: &mut [T], work: &mut [T]) -> Result<(), Error>
```

weights exp(-x^2) and exp(-x^2 / 2) on the real line

The nodes and weights approximate the integral against the stated DLMF weight. The weights include its total mass; they are not normalized to sum to one.

Method: start: crate::golub_welsch::gauss_from_recurrence with crate::recurrence::recurrence_table; then one or two Newton steps per node on the orthonormal polynomial (from the same coefficients) and weights w_i = 1 / sum_{k<n} q_k(x_i)^2 (Christoffel numbers, relative accuracy also for small weights)

Input range and behavior: 1 <= n <= MAX_ORDER; work.len() = n (else LengthMismatch work); fixtures n in {1..5, 8, 10, 16, 20, 32, 50}

## Sources

- source: DLMF 3.5(v) and 3.5(vi) (Gauss quadrature, monic recurrence, Jacobi matrix), https://dlmf.nist.gov/3.5; locator: eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29; read: direct
- source: DLMF 3.5.28 (Gauss-Hermite), https://dlmf.nist.gov/3.5; locator: eq. 3.5.28; read 2026-11-29; read: direct
- source: Golub, G. H. and Welsch, J. H. (1969), Calculation of Gauss quadrature rules, Math. Comp. 23; locator: missing; read: none
- source: scipy.special.roots_hermite and roots_hermitenorm (BSD-3-Clause), scipy 1.16.3; locator: route X values only; source not read; read: none

## Validation routes

- Route O: mpmath at 60 digits, gauss.tsv and its _f32 twin; the bound of the fixture header (test: tests/gauss_classical.rs)
- Route X: scipy.special roots_hermite, roots_hermitenorm (float64), the x_ref / w_ref columns; check as in the fixture header (test: tests/gauss_classical.rs)
- Route P: the properties of the helper in tests/common/ (parity, order, support, positive weights, moments, symmetric alpha = 0, the direct sum, as the helper doc says) (test: tests/gauss_classical.rs)

## Fixture rows

Counts select the spec fixture key `gauss_hermite` from the first column, including error rows. The same spec key is used for each function listed below.

Report values preserve the JSON field order and numeric spelling. Counts in the report describe the rows actually replayed, which can differ from these fixture counts.

Gauss `max_x_err` uses units of `eps * s`; `max_w_err` uses `eps * w`. The complete tolerances multiply these scales by `kx` and `kw`. The report also counts moment checks from `moments.tsv` and its `_f32` twin, tested within `t * eps`.

| function | type | fixture file | fixture rows | report values |
| --- | --- | --- | --- | --- |
| gauss_hermite | f64 | gauss.tsv | 151 | rules=11, nodes=151, moments=51, max_x_err=8.712e-1, max_w_err=7.128e1 |
| gauss_hermite | f32 | gauss_f32.tsv | 69 | rules=9, nodes=69, moments=41, max_x_err=5.112e-1, max_w_err=1.550e1 |
| gauss_hermite_e | f64 | gauss.tsv | 151 | rules=11, nodes=151, moments=51, max_x_err=8.231e-1, max_w_err=5.657e1 |
| gauss_hermite_e | f32 | gauss_f32.tsv | 69 | rules=9, nodes=69, moments=41, max_x_err=5.593e-1, max_w_err=3.258e1 |

## Limits

None stated in the spec.
