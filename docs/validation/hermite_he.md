# hermite_he

Function: hermite_he
Function: hermite_he_with_derivative
Function: hermite_he_all

```rust
pub fn hermite_he<T: Float>(n: usize, x: T) -> Result<T, Error>
pub fn hermite_he_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error>
pub fn hermite_he_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>
```

He_n(x), weight exp(-x^2 / 2) on the real line

These functions evaluate the Hermite He polynomials in DLMF normalization. The derivative form also returns the first derivative. The fill form writes consecutive degrees starting at zero into the supplied slice.

Method: p_{k+1} = x p_k - k p_{k-1}, p_0 = 1, p_1 = x (A_k = 1, B_k = 0, C_k = k)

Input range and behavior: every finite x; fixtures as for hermite_h; zeros inside |x| < sqrt(4n + 2)

## Sources

- source: DLMF 18.9.1 and Table 18.9.1 (the three-term recurrence and its coefficients), https://dlmf.nist.gov/18.9; locator: eq. 18.9.1, Table 18.9.1; read 2026-11-29; read: direct
- source: DLMF Table 18.3.1 (weights, supports, parameter rules, normalizations), https://dlmf.nist.gov/18.3; locator: Table 18.3.1; read 2026-11-29; read: direct
- source: DLMF 18.9.27 (derivative formula, used by the oracle), https://dlmf.nist.gov/18.9; locator: eq. 18.9.27; read 2026-11-29; read: direct
- source: scipy.special.eval_hermitenorm (BSD-3-Clause), scipy 1.16.3; locator: route X values only; source not read; read: none

## Validation routes

- Route O: mpmath at 60 digits, eval.tsv and its _f32 twin; the bound of the fixture header (test: tests/hermite.rs)
- Route X: scipy.special eval_hermitenorm (float64), the x_ref / w_ref columns; check as in the fixture header (test: tests/hermite.rs)
- Route P: the properties of the helper in tests/common/ (parity, order, support, positive weights, moments, symmetric alpha = 0, the direct sum, as the helper doc says) (test: tests/hermite.rs)

## Fixture rows

Counts select the spec fixture key `hermite_he` from the first column, including error rows. The same spec key is used for each function listed below.

Report values preserve the JSON field order and numeric spelling. Counts in the report describe the rows actually replayed, which can differ from these fixture counts.

Evaluation `max_o_err` uses units of `eps * mag`; `max_d_err` uses `eps * dmag`. The fixture tolerance includes the additional row factor `k`, so these numbers are not fractions of the complete tolerance.

| function | type | fixture file | fixture rows | report values |
| --- | --- | --- | --- | --- |
| hermite_he | f64 | eval.tsv | 114 | rows=110, error_rows=4, infinite_rows=2, max_o_err=2.023e-1, max_d_err=0.000e0 |
| hermite_he | f32 | eval_f32.tsv | 103 | rows=99, error_rows=4, infinite_rows=4, max_o_err=1.480e-1, max_d_err=0.000e0 |
| hermite_he_with_derivative | f64 | eval.tsv | 114 | rows=110, error_rows=4, infinite_rows=2, max_o_err=2.023e-1, max_d_err=2.835e-1 |
| hermite_he_with_derivative | f32 | eval_f32.tsv | 103 | rows=99, error_rows=4, infinite_rows=4, max_o_err=1.480e-1, max_d_err=6.974e-1 |
| hermite_he_all | f64 | eval.tsv | 114 | rows=110, error_rows=3, infinite_rows=2, max_o_err=2.023e-1, max_d_err=0.000e0 |
| hermite_he_all | f32 | eval_f32.tsv | 103 | rows=99, error_rows=3, infinite_rows=4, max_o_err=1.480e-1, max_d_err=0.000e0 |

## Limits

None stated in the spec.
