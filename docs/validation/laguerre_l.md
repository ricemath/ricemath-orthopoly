# laguerre_l

Function: laguerre_l
Function: laguerre_l_with_derivative
Function: laguerre_l_all

```rust
pub fn laguerre_l<T: Float>(n: usize, x: T) -> Result<T, Error>
pub fn laguerre_l_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error>
pub fn laguerre_l_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>
```

L_n(x) = L_n^(0)(x), weight exp(-x) on [0, inf)

These functions evaluate the Laguerre L polynomials in DLMF normalization. The derivative form also returns the first derivative. The fill form writes consecutive degrees starting at zero into the supplied slice.

Method: (k + 1) p_{k+1} = (2k + 1 - x) p_k - k p_{k-1} (A_k = -1/(k+1), B_k = (2k+1)/(k+1), C_k = k/(k+1))

Input range and behavior: every finite x (also x < 0); fixtures: n <= 100, -6 <= x <= 300; overflow to an infinity of the right sign for x < 0 or x > 4n + 2

## Sources

- source: DLMF 18.9.1 and Table 18.9.1 (the three-term recurrence and its coefficients), https://dlmf.nist.gov/18.9; locator: eq. 18.9.1, Table 18.9.1; read 2026-11-29; read: direct
- source: DLMF Table 18.3.1 (weights, supports, parameter rules, normalizations), https://dlmf.nist.gov/18.3; locator: Table 18.3.1; read 2026-11-29; read: direct
- source: DLMF 18.9.23 (derivative formula, used by the oracle), https://dlmf.nist.gov/18.9; locator: eq. 18.9.23; read 2026-11-29; read: direct
- source: scipy.special.eval_laguerre (BSD-3-Clause), scipy 1.16.3; locator: route X values only; source not read; read: none

## Validation routes

- Route O: mpmath at 60 digits, eval.tsv and its _f32 twin; the bound of the fixture header (test: tests/laguerre.rs)
- Route X: scipy.special eval_laguerre (float64), the x_ref / w_ref columns; check as in the fixture header (test: tests/laguerre.rs)
- Route P: the properties of the helper in tests/common/ (parity, order, support, positive weights, moments, symmetric alpha = 0, the direct sum, as the helper doc says) (test: tests/laguerre.rs)

## Fixture rows

Counts select the spec fixture key `laguerre_l` from the first column, including error rows. The same spec key is used for each function listed below.

Report values preserve the JSON field order and numeric spelling. Counts in the report describe the rows actually replayed, which can differ from these fixture counts.

Evaluation `max_o_err` uses units of `eps * mag`; `max_d_err` uses `eps * dmag`. The fixture tolerance includes the additional row factor `k`, so these numbers are not fractions of the complete tolerance.

| function | type | fixture file | fixture rows | report values |
| --- | --- | --- | --- | --- |
| laguerre_l | f64 | eval.tsv | 148 | rows=144, error_rows=4, infinite_rows=0, max_o_err=6.634e-1, max_d_err=0.000e0 |
| laguerre_l | f32 | eval_f32.tsv | 147 | rows=143, error_rows=4, infinite_rows=2, max_o_err=1.667e0, max_d_err=0.000e0 |
| laguerre_l_with_derivative | f64 | eval.tsv | 148 | rows=144, error_rows=4, infinite_rows=0, max_o_err=6.634e-1, max_d_err=1.093e0 |
| laguerre_l_with_derivative | f32 | eval_f32.tsv | 147 | rows=143, error_rows=4, infinite_rows=2, max_o_err=1.667e0, max_d_err=7.238e-1 |
| laguerre_l_all | f64 | eval.tsv | 148 | rows=144, error_rows=3, infinite_rows=0, max_o_err=6.634e-1, max_d_err=0.000e0 |
| laguerre_l_all | f32 | eval_f32.tsv | 147 | rows=143, error_rows=3, infinite_rows=2, max_o_err=1.667e0, max_d_err=0.000e0 |

## Limits

None stated in the spec.
