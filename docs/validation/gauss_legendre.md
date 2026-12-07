# gauss_legendre

Function: gauss_legendre

```rust
pub fn gauss_legendre<T: Float>(nodes: &mut [T], weights: &mut [T]) -> Result<(), Error>
```

n = nodes.len() points, nodes = the zeros of P_n in rising order, w_i = 2 / ((1 - x_i^2) P_n'(x_i)^2)

The nodes and weights approximate the integral against the stated DLMF weight. The weights include its total mass; they are not normalized to sum to one.

Method: Newton iteration on P_n (crate::legendre::legendre_p_with_derivative) from the start value cos(pi (i + 3/4) / (n + 1/2)) (or any other start that converges to the i-th zero); stop when the step is below a few eps; use the symmetry x_{n-1-i} = -x_i

Input range and behavior: 1 <= n <= MAX_ORDER; the fixtures hold n in {1, 2, 3, 4, 5, 6, 8, 10, 16, 20, 32, 50} (f32: n <= 20); n = 6 is an explicit oracle row because a denser grid reaches it

## Sources

- source: DLMF 3.5(v) and 3.5(vi) (Gauss quadrature, monic recurrence, Jacobi matrix), https://dlmf.nist.gov/3.5; locator: eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29; read: direct
- source: DLMF 3.5.21 (Gauss-Legendre), https://dlmf.nist.gov/3.5; locator: eq. 3.5.21; read 2026-11-29; read: direct
- source: scipy.special.roots_legendre (BSD-3-Clause), scipy 1.16.3; locator: route X values only; source not read; read: none

## Validation routes

- Route O: mpmath at 60 digits, gauss.tsv and its _f32 twin; the bound of the fixture header (test: tests/gauss_legendre_chebyshev.rs)
- Route X: scipy.special roots_legendre (float64), the x_ref / w_ref columns; check as in the fixture header (test: tests/gauss_legendre_chebyshev.rs)
- Route P: the properties of the helper in tests/common/ (parity, order, support, positive weights, moments, symmetric alpha = 0, the direct sum, as the helper doc says) (test: tests/gauss_legendre_chebyshev.rs)

## Fixture rows

Counts select the spec fixture key `gauss_legendre` from the first column, including error rows. The same spec key is used for each function listed below.

Report values preserve the JSON field order and numeric spelling. Counts in the report describe the rows actually replayed, which can differ from these fixture counts.

Gauss `max_x_err` uses units of `eps * s`; `max_w_err` uses `eps * w`. The complete tolerances multiply these scales by `kx` and `kw`. The report also counts moment checks from `moments.tsv` and its `_f32` twin, tested within `t * eps`.

| function | type | fixture file | fixture rows | report values |
| --- | --- | --- | --- | --- |
| gauss_legendre | f64 | gauss.tsv | 157 | rules=12, nodes=157, moments=56, max_x_err=5.362e-1, max_w_err=3.929e1 |
| gauss_legendre | f32 | gauss_f32.tsv | 75 | rules=10, nodes=75, moments=46, max_x_err=5.462e-1, max_w_err=3.415e1 |

## Limits

None stated in the spec.
