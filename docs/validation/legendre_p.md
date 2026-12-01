# legendre_p

Function: legendre_p
Function: legendre_p_with_derivative
Function: legendre_p_all

```rust
pub fn legendre_p<T: Float>(n: usize, x: T) -> Result<T, Error>
pub fn legendre_p_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error>
pub fn legendre_p_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>
```

legendre: value, derivative, fill form

These functions evaluate the Legendre P polynomials in DLMF normalization. The derivative form also returns the first derivative. The fill form writes consecutive degrees starting at zero into the supplied slice.

Method: (k + 1) p_{k+1} = (2k + 1) x p_k - k p_{k-1}, p_0 = 1

Input range and behavior: every finite x; fixtures: n in {0..5, 8, 13, 20, 33, 50, 100}, x in [-3, 10] (14 points in [-1, 1]); for |x| > 1 the value overflows to an infinity of the right sign

## Sources

- source: DLMF 18.9.1 and Table 18.9.1 (the three-term recurrence and its coefficients), https://dlmf.nist.gov/18.9; locator: eq. 18.9.1, Table 18.9.1; read 2026-11-29; read: direct
- source: DLMF Table 18.3.1 (weights, supports, parameter rules, normalizations), https://dlmf.nist.gov/18.3; locator: Table 18.3.1; read 2026-11-29; read: direct
- source: DLMF 18.9.15 (derivative formula, used by the oracle), https://dlmf.nist.gov/18.9; locator: eq. 18.9.15 with alpha = beta = 0 via C^(3/2)_{n-1} (18.9.19); read 2026-11-29; read: direct
- source: scipy.special.eval_legendre (BSD-3-Clause), scipy 1.16.3; locator: route X values only; source not read; read: none

## Validation routes

- Route O: mpmath at 60 digits, eval.tsv and its _f32 twin; the bound of the fixture header (test: tests/legendre.rs)
- Route X: scipy.special eval_legendre (float64), the x_ref / w_ref columns; check as in the fixture header (test: tests/legendre.rs)
- Route P: the properties of the helper in tests/common/ (parity, order, support, positive weights, moments, symmetric alpha = 0, the direct sum, as the helper doc says) (test: tests/legendre.rs)

## Fixture rows

Counts select the spec fixture key `legendre_p` from the first column, including error rows. The same spec key is used for each function listed below.

Report values preserve the JSON field order and numeric spelling. Counts in the report describe the rows actually replayed, which can differ from these fixture counts.

Evaluation `max_o_err` uses units of `eps * mag`; `max_d_err` uses `eps * dmag`. The fixture tolerance includes the additional row factor `k`, so these numbers are not fractions of the complete tolerance.

| function | type | fixture file | fixture rows | report values |
| --- | --- | --- | --- | --- |
| legendre_p | f64 | eval.tsv | 220 | rows=216, error_rows=4, infinite_rows=0, max_o_err=6.634e-1, max_d_err=0.000e0 |
| legendre_p | f32 | eval_f32.tsv | 220 | rows=216, error_rows=4, infinite_rows=5, max_o_err=1.689e0, max_d_err=0.000e0 |
| legendre_p_with_derivative | f64 | eval.tsv | 220 | rows=216, error_rows=4, infinite_rows=0, max_o_err=6.634e-1, max_d_err=8.512e-1 |
| legendre_p_with_derivative | f32 | eval_f32.tsv | 220 | rows=216, error_rows=4, infinite_rows=5, max_o_err=1.689e0, max_d_err=9.970e-1 |
| legendre_p_all | f64 | eval.tsv | 220 | rows=216, error_rows=3, infinite_rows=0, max_o_err=6.634e-1, max_d_err=0.000e0 |
| legendre_p_all | f32 | eval_f32.tsv | 220 | rows=216, error_rows=3, infinite_rows=5, max_o_err=1.689e0, max_d_err=0.000e0 |

## Limits

None stated in the spec.
