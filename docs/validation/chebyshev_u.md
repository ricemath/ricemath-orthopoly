# chebyshev_u

Function: chebyshev_u
Function: chebyshev_u_with_derivative
Function: chebyshev_u_all

```rust
pub fn chebyshev_u<T: Float>(n: usize, x: T) -> Result<T, Error>
pub fn chebyshev_u_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error>
pub fn chebyshev_u_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>
```

chebyshev_u: value, derivative, fill form

These functions evaluate the Chebyshev U (second kind) polynomials in DLMF normalization. The derivative form also returns the first derivative. The fill form writes consecutive degrees starting at zero into the supplied slice.

Method: p_{k+1} = 2 x p_k - p_{k-1}, p_0 = 1, p_1 = 2x

Input range and behavior: every finite x; fixtures: n in {0..5, 8, 13, 20, 33, 50, 100}, x in [-3, 10] (14 points in [-1, 1]); for |x| > 1 the value overflows to an infinity of the right sign

## Sources

- source: DLMF 18.9.1 and Table 18.9.1 (the three-term recurrence and its coefficients), https://dlmf.nist.gov/18.9; locator: eq. 18.9.1, Table 18.9.1; read 2026-11-29; read: direct
- source: DLMF Table 18.3.1 (weights, supports, parameter rules, normalizations), https://dlmf.nist.gov/18.3; locator: Table 18.3.1; read 2026-11-29; read: direct
- source: DLMF 18.9.19 (derivative formula, used by the oracle), https://dlmf.nist.gov/18.9; locator: eq. 18.9.19 with lambda = 1; read 2026-11-29; read: direct
- source: scipy.special.eval_chebyu (BSD-3-Clause), scipy 1.16.3; locator: route X values only; source not read; read: none

## Validation routes

- Route O: mpmath at 60 digits, eval.tsv and its _f32 twin; the bound of the fixture header (test: tests/chebyshev.rs)
- Route X: scipy.special eval_chebyu (float64), the x_ref / w_ref columns; check as in the fixture header (test: tests/chebyshev.rs)
- Route P: the properties of the helper in tests/common/ (parity, order, support, positive weights, moments, symmetric alpha = 0, the direct sum, as the helper doc says) (test: tests/chebyshev.rs)

## Fixture rows

Counts select the spec fixture key `chebyshev_u` from the first column, including error rows. The same spec key is used for each function listed below.

Report values preserve the JSON field order and numeric spelling. Counts in the report describe the rows actually replayed, which can differ from these fixture counts.

Evaluation `max_o_err` uses units of `eps * mag`; `max_d_err` uses `eps * dmag`. The fixture tolerance includes the additional row factor `k`, so these numbers are not fractions of the complete tolerance.

| function | type | fixture file | fixture rows | report values |
| --- | --- | --- | --- | --- |
| chebyshev_u | f64 | eval.tsv | 220 | rows=216, error_rows=4, infinite_rows=0, max_o_err=4.909e-1, max_d_err=0.000e0 |
| chebyshev_u | f32 | eval_f32.tsv | 219 | rows=215, error_rows=4, infinite_rows=5, max_o_err=1.345e0, max_d_err=0.000e0 |
| chebyshev_u_with_derivative | f64 | eval.tsv | 220 | rows=216, error_rows=4, infinite_rows=0, max_o_err=4.909e-1, max_d_err=1.250e0 |
| chebyshev_u_with_derivative | f32 | eval_f32.tsv | 219 | rows=215, error_rows=4, infinite_rows=5, max_o_err=1.345e0, max_d_err=8.996e-1 |
| chebyshev_u_all | f64 | eval.tsv | 220 | rows=216, error_rows=3, infinite_rows=0, max_o_err=4.909e-1, max_d_err=0.000e0 |
| chebyshev_u_all | f32 | eval_f32.tsv | 219 | rows=215, error_rows=3, infinite_rows=5, max_o_err=1.345e0, max_d_err=0.000e0 |

## Limits

None stated in the spec.
