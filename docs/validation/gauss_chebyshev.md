# gauss_chebyshev

Function: gauss_chebyshev_t
Function: gauss_chebyshev_u

```rust
pub fn gauss_chebyshev_t<T: Float>(nodes: &mut [T], weights: &mut [T]) -> Result<(), Error>
pub fn gauss_chebyshev_u<T: Float>(nodes: &mut [T], weights: &mut [T]) -> Result<(), Error>
```

first kind: x_i = cos((2i - 1) pi / (2n)), w_i = pi / n; second kind: x_i = cos(i pi / (n + 1)), w_i = pi / (n + 1) sin^2(i pi / (n + 1)); i = 1..n, written in rising order

The nodes and weights approximate the integral against the stated DLMF weight. The weights include its total mass; they are not normalized to sum to one.

Method: closed form (crate::Float::cos and sin, libm); make each node from the half angle nearest to pi/2 symmetric so that the parity check holds

Input range and behavior: 1 <= n <= MAX_ORDER; fixtures as gauss_legendre

## Sources

- source: DLMF 3.5.22 to 3.5.24 (Gauss-Chebyshev nodes and weights in closed form), https://dlmf.nist.gov/3.5; locator: eqs. 3.5.22, 3.5.23, 3.5.24; read 2026-11-29; read: direct
- source: scipy.special.roots_chebyt and roots_chebyu (BSD-3-Clause), scipy 1.16.3; locator: route X values only; source not read; read: none

## Validation routes

- Route O: mpmath at 60 digits, gauss.tsv and its _f32 twin; the bound of the fixture header (test: tests/gauss_legendre_chebyshev.rs)
- Route X: scipy.special roots_chebyt, roots_chebyu (float64), the x_ref / w_ref columns; check as in the fixture header (test: tests/gauss_legendre_chebyshev.rs)
- Route P: the properties of the helper in tests/common/ (parity, order, support, positive weights, moments, symmetric alpha = 0, the direct sum, as the helper doc says) (test: tests/gauss_legendre_chebyshev.rs)

## Fixture rows

Counts select the spec fixture key `gauss_chebyshev_t` from the first column, including error rows. The same spec key is used for each function listed below.

Report values preserve the JSON field order and numeric spelling. Counts in the report describe the rows actually replayed, which can differ from these fixture counts.

Gauss `max_x_err` uses units of `eps * s`; `max_w_err` uses `eps * w`. The complete tolerances multiply these scales by `kx` and `kw`. The report also counts moment checks from `moments.tsv` and its `_f32` twin, tested within `t * eps`.

| function | type | fixture file | fixture rows | report values |
| --- | --- | --- | --- | --- |
| gauss_chebyshev_t | f64 | gauss.tsv | 151 | rules=11, nodes=151, moments=51, max_x_err=1.000e0, max_w_err=9.549e-1 |
| gauss_chebyshev_t | f32 | gauss_f32.tsv | 69 | rules=9, nodes=69, moments=41, max_x_err=7.504e-1, max_w_err=2.334e-1 |
| gauss_chebyshev_u | f64 | gauss.tsv | 151 | rules=11, nodes=151, moments=51, max_x_err=1.000e0, max_w_err=2.865e0 |
| gauss_chebyshev_u | f32 | gauss_f32.tsv | 69 | rules=9, nodes=69, moments=41, max_x_err=1.066e0, max_w_err=2.182e0 |

## Limits

None stated in the spec.
