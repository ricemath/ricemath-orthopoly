# gegenbauer_c

Function: gegenbauer_c
Function: gegenbauer_c_with_derivative
Function: gegenbauer_c_all

```rust
pub fn gegenbauer_c<T: Float>(n: usize, lambda: T, x: T) -> Result<T, Error>
pub fn gegenbauer_c_with_derivative<T: Float>(n: usize, lambda: T, x: T) -> Result<(T, T), Error>
pub fn gegenbauer_c_all<T: Float>(lambda: T, x: T, out: &mut [T]) -> Result<(), Error>
```

C_n^(lambda)(x), weight (1 - x^2)^(lambda - 1/2) on [-1, 1], lambda > -1/2, lambda != 0

These functions evaluate the Gegenbauer C polynomials in DLMF normalization. The derivative form also returns the first derivative. The fill form writes consecutive degrees starting at zero into the supplied slice.

Method: (k + 1) p_{k+1} = 2 (k + lambda) x p_k - (k + 2 lambda - 1) p_{k-1}

Input range and behavior: lambda finite, > -1/2 and not 0 (else InvalidInput lambda); every finite x; fixtures: lambda in {-0.25, 0.5, 1, 2.75, 10}, n <= 100, x in [-3, 10]

## Sources

- source: DLMF 18.9.1 and Table 18.9.1 (the three-term recurrence and its coefficients), https://dlmf.nist.gov/18.9; locator: eq. 18.9.1, Table 18.9.1; read 2026-11-29; read: direct
- source: DLMF Table 18.3.1 (weights, supports, parameter rules, normalizations), https://dlmf.nist.gov/18.3; locator: Table 18.3.1; read 2026-11-29; read: direct
- source: DLMF 18.9.19 (derivative formula, used by the oracle), https://dlmf.nist.gov/18.9; locator: eq. 18.9.19; read 2026-11-29; read: direct
- source: scipy.special.eval_gegenbauer (BSD-3-Clause), scipy 1.16.3; locator: route X values only; source not read; read: none

## Validation routes

- Route O: mpmath at 60 digits, eval.tsv and its _f32 twin; the bound of the fixture header (test: tests/gegenbauer_jacobi.rs)
- Route X: scipy.special eval_gegenbauer (float64), the x_ref / w_ref columns; check as in the fixture header (test: tests/gegenbauer_jacobi.rs)
- Route P: the properties of the helper in tests/common/ (parity, order, support, positive weights, moments, symmetric alpha = 0, the direct sum, as the helper doc says) (test: tests/gegenbauer_jacobi.rs)

## Fixture rows

Counts select the spec fixture key `gegenbauer_c` from the first column, including error rows. The same spec key is used for each function listed below.

Report values preserve the JSON field order and numeric spelling. Counts in the report describe the rows actually replayed, which can differ from these fixture counts.

Evaluation `max_o_err` uses units of `eps * mag`; `max_d_err` uses `eps * dmag`. The fixture tolerance includes the additional row factor `k`, so these numbers are not fractions of the complete tolerance.

| function | type | fixture file | fixture rows | report values |
| --- | --- | --- | --- | --- |
| gegenbauer_c | f64 | eval.tsv | 1088 | rows=1080, error_rows=8, infinite_rows=0, max_o_err=1.505e0, max_d_err=0.000e0 |
| gegenbauer_c | f32 | eval_f32.tsv | 1087 | rows=1079, error_rows=8, infinite_rows=28, max_o_err=1.689e0, max_d_err=0.000e0 |
| gegenbauer_c_with_derivative | f64 | eval.tsv | 1088 | rows=1080, error_rows=8, infinite_rows=0, max_o_err=1.505e0, max_d_err=1.438e0 |
| gegenbauer_c_with_derivative | f32 | eval_f32.tsv | 1087 | rows=1079, error_rows=8, infinite_rows=28, max_o_err=1.689e0, max_d_err=9.970e-1 |
| gegenbauer_c_all | f64 | eval.tsv | 1088 | rows=1080, error_rows=7, infinite_rows=0, max_o_err=1.505e0, max_d_err=0.000e0 |
| gegenbauer_c_all | f32 | eval_f32.tsv | 1087 | rows=1079, error_rows=7, infinite_rows=28, max_o_err=1.689e0, max_d_err=0.000e0 |

## Limits

None stated in the spec.
