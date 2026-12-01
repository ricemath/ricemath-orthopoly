# chebyshev_series

Function: chebyshev_series

```rust
pub fn chebyshev_series<T: Float>(coeffs: &[T], x: T) -> Result<T, Error>
```

sum_{k < N} c_k T_k(x), N = coeffs.len()

The polynomial values use the DLMF normalization, rather than monic or unit-norm scaling.

Method: Clenshaw: b_N = b_{N+1} = 0, b_k = c_k + A_k x b_{k+1} - C_{k+1} b_{k+2} (coefficients of DLMF Table 18.9.1), sum = b_0

Input range and behavior: coeffs not empty (EmptySlice coeffs), every coefficient finite (InvalidInput coeffs), x finite (InvalidInput x); fixtures: N in {1, 2, 5, 16, 50}, x in [-1, 1]

## Sources

- source: Clenshaw, C. W. (1955), A note on the summation of Chebyshev series, Math. Tables Aids Comput. 9; locator: missing; read: none
- source: DLMF 18.9.1 and Table 18.9.1 (the three-term recurrence and its coefficients), https://dlmf.nist.gov/18.9; locator: eq. 18.9.1, Table 18.9.1; read 2026-11-29; read: direct

## Validation routes

- Route O: mpmath at 60 digits, series.tsv and its _f32 twin; the bound of the fixture header (test: tests/series.rs)
- Route X: no scipy routine: route X is the second oracle formula of the generator (closed-form moments of moments.tsv / mpmath functions); the test checks the fixture bound (test: tests/series.rs)
- Route P: the properties of the helper in tests/common/ (parity, order, support, positive weights, moments, symmetric alpha = 0, the direct sum, as the helper doc says) (test: tests/series.rs)

## Fixture rows

Counts select the spec fixture key `chebyshev_series` from the first column, including error rows. The same spec key is used for each function listed below.

Report values preserve the JSON field order and numeric spelling. Counts in the report describe the rows actually replayed, which can differ from these fixture counts.

Here `max_o_err` is the largest error divided by the complete fixture bound, including the row tolerance factor.

| function | type | fixture file | fixture rows | report values |
| --- | --- | --- | --- | --- |
| chebyshev_series | f64 | series.tsv | 140 | rows=140, max_o_err=7.857e-2 |
| chebyshev_series | f32 | series_f32.tsv | 140 | rows=140, max_o_err=4.373e-2 |

## Limits

None stated in the spec.
