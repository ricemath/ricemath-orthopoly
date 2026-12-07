# gauss_lobatto

Function: gauss_lobatto_legendre
Function: gauss_radau_legendre

```rust
pub fn gauss_lobatto_legendre<T: Float>(nodes: &mut [T], weights: &mut [T]) -> Result<(), Error>
pub fn gauss_radau_legendre<T: Float>(nodes: &mut [T], weights: &mut [T]) -> Result<(), Error>
```

Lobatto (n >= 2): nodes -1, 1 and the n - 2 zeros of P'_{n-1}; w = 2 / (n (n - 1) P_{n-1}(x)^2), ends 2 / (n (n - 1)); exact to degree 2n - 3. Radau (n >= 1): node -1 and the n - 1 zeros of (P_{n-1} + P_n)/(1 + x); w_0 = 2 / n^2, w_i = (1 - x_i) / (n^2 P_{n-1}(x_i)^2); exact to degree 2n - 2

The nodes and weights approximate the integral against the stated DLMF weight. The weights include its total mass; they are not normalized to sum to one.

Method: Newton iteration on the polynomial named in the formula, with crate::legendre (seed); the inner nodes of Lobatto are the Gauss-Jacobi (1, 1) nodes and those of Radau the Gauss-Jacobi (0, 1) nodes (the oracle uses this)

Input range and behavior: Lobatto: 2 <= n (n = 1: InvalidInput nodes); Radau: 1 <= n; n <= MAX_ORDER; fixtures: n in {1..5, 8, 10, 16, 20, 32, 50}, and Lobatto also n = 7 as an explicit oracle row because a denser grid reaches it

## Sources

- source: DLMF 3.5(v) and 3.5(vi) (Gauss quadrature, monic recurrence, Jacobi matrix), https://dlmf.nist.gov/3.5; locator: eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29; read: direct
- source: No source text was read for the Lobatto and Radau formulas; the generator checks them by the closed-form moments; locator: missing; read: none
- source: numpy (BSD-3-Clause) 2.3.5; locator: not used; no route X values exist (scipy has no Lobatto or Radau routine); read: none

## Validation routes

- Route O: mpmath at 60 digits, gauss.tsv and its _f32 twin; the bound of the fixture header (test: tests/gauss_lobatto.rs)
- Route X: no scipy routine: route X is the second oracle formula of the generator (closed-form moments of moments.tsv / mpmath functions); the test checks the fixture bound (test: tests/gauss_lobatto.rs)
- Route P: the properties of the helper in tests/common/ (parity, order, support, positive weights, moments, symmetric alpha = 0, the direct sum, as the helper doc says) (test: tests/gauss_lobatto.rs)

## Fixture rows

Counts select the spec fixture key `gauss_lobatto_legendre` from the first column, including error rows. The same spec key is used for each function listed below.

Report values preserve the JSON field order and numeric spelling. Counts in the report describe the rows actually replayed, which can differ from these fixture counts.

Gauss `max_x_err` uses units of `eps * s`; `max_w_err` uses `eps * w`. The complete tolerances multiply these scales by `kx` and `kw`. The report also counts moment checks from `moments.tsv` and its `_f32` twin, tested within `t * eps`.

| function | type | fixture file | fixture rows | report values |
| --- | --- | --- | --- | --- |
| gauss_lobatto_legendre | f64 | gauss.tsv | 157 | rules=11, nodes=157, moments=51, max_x_err=5.000e-1, max_w_err=1.953e1 |
| gauss_lobatto_legendre | f32 | gauss_f32.tsv | 75 | rules=9, nodes=75, moments=41, max_x_err=3.758e-1, max_w_err=1.150e1 |
| gauss_radau_legendre | f64 | gauss.tsv | 157 | rules=11, nodes=151, moments=49, max_x_err=5.000e-1, max_w_err=9.831e3 |
| gauss_radau_legendre | f32 | gauss_f32.tsv | 75 | rules=9, nodes=69, moments=39, max_x_err=4.397e-1, max_w_err=8.830e2 |

## Limits

None stated in the spec.
