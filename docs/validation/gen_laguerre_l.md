# gen_laguerre_l

Function: gen_laguerre_l
Function: gen_laguerre_l_with_derivative
Function: gen_laguerre_l_all

```rust
pub fn gen_laguerre_l<T: Float>(n: usize, alpha: T, x: T) -> Result<T, Error>
pub fn gen_laguerre_l_with_derivative<T: Float>(n: usize, alpha: T, x: T) -> Result<(T, T), Error>
pub fn gen_laguerre_l_all<T: Float>(alpha: T, x: T, out: &mut [T]) -> Result<(), Error>
```

L_n^(alpha)(x), weight x^alpha exp(-x) on [0, inf), alpha > -1

These functions evaluate the generalized Laguerre L polynomials in DLMF normalization. The derivative form also returns the first derivative. The fill form writes consecutive degrees starting at zero into the supplied slice.

Method: (k + 1) p_{k+1} = (2k + 1 + alpha - x) p_k - (k + alpha) p_{k-1}

Input range and behavior: alpha finite and > -1 (else InvalidInput alpha); fixtures: alpha in {-0.5, 0.75, 3, 12.5}, x as laguerre_l; overflow for x < 0 or x > 4n + 2 alpha + 2

## Sources

- source: DLMF 18.9.1 and Table 18.9.1 (the three-term recurrence and its coefficients), https://dlmf.nist.gov/18.9; locator: eq. 18.9.1, Table 18.9.1; read 2026-11-29; read: direct
- source: DLMF Table 18.3.1 (weights, supports, parameter rules, normalizations), https://dlmf.nist.gov/18.3; locator: Table 18.3.1; read 2026-11-29; read: direct
- source: DLMF 18.9.23 (derivative formula, used by the oracle), https://dlmf.nist.gov/18.9; locator: eq. 18.9.23; read 2026-11-29; read: direct
- source: scipy.special.eval_genlaguerre (BSD-3-Clause), scipy 1.16.3; locator: route X values only; source not read; read: none

## Validation routes

- Route O: mpmath at 60 digits, eval.tsv and its _f32 twin; the bound of the fixture header (test: tests/laguerre.rs)
- Route X: scipy.special eval_genlaguerre (float64), the x_ref / w_ref columns; check as in the fixture header (test: tests/laguerre.rs)
- Route P: the properties of the helper in tests/common/ (parity, order, support, positive weights, moments, symmetric alpha = 0, the direct sum, as the helper doc says) (test: tests/laguerre.rs)

## Fixture rows

Counts select the spec fixture key `gen_laguerre_l` from the first column, including error rows. The same spec key is used for each function listed below.

Report values preserve the JSON field order and numeric spelling. Counts in the report describe the rows actually replayed, which can differ from these fixture counts.

Evaluation `max_o_err` uses units of `eps * mag`; `max_d_err` uses `eps * dmag`. The fixture tolerance includes the additional row factor `k`, so these numbers are not fractions of the complete tolerance.

| function | type | fixture file | fixture rows | report values |
| --- | --- | --- | --- | --- |
| gen_laguerre_l | f64 | eval.tsv | 584 | rows=576, error_rows=8, infinite_rows=0, max_o_err=3.580e0, max_d_err=0.000e0 |
| gen_laguerre_l | f32 | eval_f32.tsv | 580 | rows=572, error_rows=8, infinite_rows=8, max_o_err=2.878e0, max_d_err=0.000e0 |
| gen_laguerre_l_with_derivative | f64 | eval.tsv | 584 | rows=576, error_rows=8, infinite_rows=0, max_o_err=3.580e0, max_d_err=5.317e0 |
| gen_laguerre_l_with_derivative | f32 | eval_f32.tsv | 580 | rows=572, error_rows=8, infinite_rows=8, max_o_err=2.878e0, max_d_err=2.218e0 |
| gen_laguerre_l_all | f64 | eval.tsv | 584 | rows=576, error_rows=7, infinite_rows=0, max_o_err=3.580e0, max_d_err=0.000e0 |
| gen_laguerre_l_all | f32 | eval_f32.tsv | 580 | rows=572, error_rows=7, infinite_rows=8, max_o_err=2.878e0, max_d_err=0.000e0 |

## Limits

None stated in the spec.
