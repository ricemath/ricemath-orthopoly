# gauss_from_recurrence

Function: gauss_from_recurrence

```rust
pub fn gauss_from_recurrence<T: Float>(alpha: &[T], beta: &[T], nodes: &mut [T], weights: &mut [T], work: &mut [T]) -> Result<(), Error>
```

nodes = the eigenvalues of the symmetric tridiagonal Jacobi matrix J_n (diagonal alpha_0..alpha_{n-1}, off-diagonal sqrt(beta_1)..sqrt(beta_{n-1})), rising order; w_i = beta_0 v_{i,0}^2 (v_i the unit eigenvector)

The nodes and weights approximate the integral against the stated DLMF weight. The weights include its total mass; they are not normalized to sum to one.

Method: implicit QL iteration with Wilkinson shift on the diagonal (nodes) and the off-diagonal (work), carrying only the first component of each eigenvector (weights); sort at the end. All lengths are n = nodes.len(); beta[0] > 0 is the integral of the weight

Input range and behavior: n = nodes.len() = weights.len() = work.len() = alpha.len() = beta.len() (else LengthMismatch with the name of the slice); 1 <= n <= MAX_ORDER; beta[k] finite and > 0, alpha[k] finite (else InvalidInput beta or alpha); NoConvergence after 30 n iterations; fixtures: every rule of gauss.tsv except Lobatto and Radau, from the coefficients of recurrence.tsv

## Sources

- source: DLMF 3.5(v) and 3.5(vi) (Gauss quadrature, monic recurrence, Jacobi matrix), https://dlmf.nist.gov/3.5; locator: eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29; read: direct
- source: Golub, G. H. and Welsch, J. H. (1969), Calculation of Gauss quadrature rules, Math. Comp. 23; locator: missing; read: none
- source: Golub, G. H. and Van Loan, C. F., Matrix Computations (the implicit symmetric QL/QR iteration with Wilkinson shift); locator: missing; read: none

## Validation routes

- Route O: mpmath at 60 digits, gauss.tsv and its _f32 twin; the bound of the fixture header (test: tests/golub_welsch.rs)
- Route X: scipy.special the scipy roots_* values of gauss.tsv (float64), the x_ref / w_ref columns; check as in the fixture header (test: tests/golub_welsch.rs)
- Route P: the properties of the helper in tests/common/ (parity, order, support, positive weights, moments, symmetric alpha = 0, the direct sum, as the helper doc says) (test: tests/golub_welsch.rs)

## Fixture rows

Counts select the spec fixture key `gauss_jacobi` from the first column, including error rows. The same spec key is used for each function listed below.

Report values preserve the JSON field order and numeric spelling. Counts in the report describe the rows actually replayed, which can differ from these fixture counts.

Gauss `max_x_err` uses units of `eps * s`; `max_w_err` uses `eps * w`. The complete tolerances multiply these scales by `kx` and `kw`. The report also counts moment checks from `moments.tsv` and its `_f32` twin, tested within `t * eps`.

| function | type | fixture file | fixture rows | report values |
| --- | --- | --- | --- | --- |
| gauss_from_recurrence | f64 | gauss.tsv | 906 | rules=221, nodes=3026, moments=1025, max_x_err=8.712e-1, max_w_err=2.666e2 |
| gauss_from_recurrence | f32 | gauss_f32.tsv | 414 | rules=181, nodes=1386, moments=825, max_x_err=5.593e-1, max_w_err=7.783e1 |

## Limits

None stated in the spec.
