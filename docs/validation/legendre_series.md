# legendre_series

Function: legendre_series

```rust
pub fn legendre_series<T: Float>(coeffs: &[T], x: T) -> Result<T, Error>
```

sum_{k < N} c_k P_k(x)

The polynomial values use the DLMF normalization, rather than monic or unit-norm scaling.

Method: Clenshaw as chebyshev_series with the Legendre coefficients

Input range and behavior: as chebyshev_series

Clenshaw summation evaluates a weighted sum of Legendre polynomials by a backward recurrence. The coefficient slice must be nonempty and finite, and x must be finite; see [chebyshev_series](chebyshev_series.md).

## Sources

- source: Clenshaw, C. W. (1955), A note on the summation of Chebyshev series, Math. Tables Aids Comput. 9; locator: missing; read: none
- source: DLMF 18.9.1 and Table 18.9.1 (the three-term recurrence and its coefficients), https://dlmf.nist.gov/18.9; locator: eq. 18.9.1, Table 18.9.1; read 2026-11-29; read: direct

## Validation routes

- Route O: mpmath at 60 digits, series.tsv and its _f32 twin; the bound of the fixture header (test: tests/series.rs)
- Route X: no scipy routine: route X is the second oracle formula of the generator (closed-form moments of moments.tsv / mpmath functions); the test checks the fixture bound (test: tests/series.rs)
- Route P: the properties of the helper in tests/common/ (parity, order, support, positive weights, moments, symmetric alpha = 0, the direct sum, as the helper doc says) (test: tests/series.rs)

## Fixture rows

Counts select the spec fixture key `legendre_series` from the first column, including error rows. The same spec key is used for each function listed below.

Report values preserve the JSON field order and numeric spelling. Counts in the report describe the rows actually replayed, which can differ from these fixture counts.

Here `max_o_err` is the largest error divided by the complete fixture bound, including the row tolerance factor.

| function | type | fixture file | fixture rows | report values |
| --- | --- | --- | --- | --- |
| legendre_series | f64 | series.tsv | 140 | rows=140, max_o_err=1.882e-1 |
| legendre_series | f32 | series_f32.tsv | 140 | rows=140, max_o_err=1.333e-1 |

## Limits

None stated in the spec.
