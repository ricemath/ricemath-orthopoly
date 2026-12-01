# jacobi_p

Function: jacobi_p
Function: jacobi_p_with_derivative
Function: jacobi_p_all

```rust
pub fn jacobi_p<T: Float>(n: usize, alpha: T, beta: T, x: T) -> Result<T, Error>
pub fn jacobi_p_with_derivative<T: Float>(n: usize, alpha: T, beta: T, x: T) -> Result<(T, T), Error>
pub fn jacobi_p_all<T: Float>(alpha: T, beta: T, x: T, out: &mut [T]) -> Result<(), Error>
```

P_n^(alpha,beta)(x), weight (1 - x)^alpha (1 + x)^beta on [-1, 1], alpha, beta > -1

These functions evaluate the Jacobi P polynomials in DLMF normalization. The derivative form also returns the first derivative. The fill form writes consecutive degrees starting at zero into the supplied slice.

Method: DLMF 18.9.2 for k >= 1; p_1 = (alpha + 1) + (alpha + beta + 2)(x - 1)/2 (A_0 = (alpha + beta + 2)/2, B_0 = (alpha - beta)/2; this avoids the 0/0 of 18.9.2 at k = 0 when alpha + beta = 0 or -1)

Input range and behavior: alpha and beta finite and > -1 (else InvalidInput alpha or beta); every finite x; fixtures: (alpha, beta) in {(0,0), (-0.5,-0.5), (0.5,-0.5), (2,3), (-0.75,1.25), (10,0.5)}, n <= 100

## Sources

- source: DLMF 18.9.1 and Table 18.9.1 (the three-term recurrence and its coefficients), https://dlmf.nist.gov/18.9; locator: eq. 18.9.1, Table 18.9.1; read 2026-11-29; read: direct
- source: DLMF 18.9.2 (the Jacobi recurrence coefficients), https://dlmf.nist.gov/18.9; locator: eq. 18.9.2; read 2026-11-29; read: direct
- source: DLMF Table 18.3.1 (weights, supports, parameter rules, normalizations), https://dlmf.nist.gov/18.3; locator: Table 18.3.1; read 2026-11-29; read: direct
- source: DLMF 18.9.15 (derivative formula, used by the oracle), https://dlmf.nist.gov/18.9; locator: eq. 18.9.15; read 2026-11-29; read: direct
- source: scipy.special.eval_jacobi (BSD-3-Clause), scipy 1.16.3; locator: route X values only; source not read; read: none

## Validation routes

- Route O: mpmath at 60 digits, eval.tsv and its _f32 twin; the bound of the fixture header (test: tests/gegenbauer_jacobi.rs)
- Route X: scipy.special eval_jacobi (float64), the x_ref / w_ref columns; check as in the fixture header (test: tests/gegenbauer_jacobi.rs)
- Route P: the properties of the helper in tests/common/ (parity, order, support, positive weights, moments, symmetric alpha = 0, the direct sum, as the helper doc says) (test: tests/gegenbauer_jacobi.rs)

## Fixture rows

Counts select the spec fixture key `jacobi_p` from the first column, including error rows. The same spec key is used for each function listed below.

Report values preserve the JSON field order and numeric spelling. Counts in the report describe the rows actually replayed, which can differ from these fixture counts.

Evaluation `max_o_err` uses units of `eps * mag`; `max_d_err` uses `eps * dmag`. The fixture tolerance includes the additional row factor `k`, so these numbers are not fractions of the complete tolerance.

| function | type | fixture file | fixture rows | report values |
| --- | --- | --- | --- | --- |
| jacobi_p | f64 | eval.tsv | 1304 | rows=1296, error_rows=8, infinite_rows=0, max_o_err=3.322e0, max_d_err=0.000e0 |
| jacobi_p | f32 | eval_f32.tsv | 1303 | rows=1295, error_rows=8, infinite_rows=32, max_o_err=1.689e0, max_d_err=0.000e0 |
| jacobi_p_with_derivative | f64 | eval.tsv | 1304 | rows=1296, error_rows=8, infinite_rows=0, max_o_err=3.322e0, max_d_err=2.063e0 |
| jacobi_p_with_derivative | f32 | eval_f32.tsv | 1303 | rows=1295, error_rows=8, infinite_rows=32, max_o_err=1.689e0, max_d_err=2.171e0 |
| jacobi_p_all | f64 | eval.tsv | 1304 | rows=1296, error_rows=7, infinite_rows=0, max_o_err=3.322e0, max_d_err=0.000e0 |
| jacobi_p_all | f32 | eval_f32.tsv | 1303 | rows=1295, error_rows=7, infinite_rows=32, max_o_err=1.689e0, max_d_err=0.000e0 |

## Limits

None stated in the spec.
