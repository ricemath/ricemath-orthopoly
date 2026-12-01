# gauss_laguerre

Function: gauss_laguerre
Function: gauss_gen_laguerre

```rust
pub fn gauss_laguerre<T: Float>(nodes: &mut [T], weights: &mut [T], work: &mut [T]) -> Result<(), Error>
pub fn gauss_gen_laguerre<T: Float>(alpha: T, nodes: &mut [T], weights: &mut [T], work: &mut [T]) -> Result<(), Error>
```

weight x^alpha exp(-x) on [0, inf) (gauss_laguerre: alpha = 0)

The nodes and weights approximate the integral against the stated DLMF weight. The weights include its total mass; they are not normalized to sum to one.

Method: as gauss_hermite

Input range and behavior: alpha finite and > -1 (InvalidInput alpha); fixtures alpha in {-0.5, 0.75, 3, 12.5}

The method forms the monic recurrence, solves its symmetric Jacobi matrix, refines nodes with Newton steps, and obtains weights from the Christoffel sum. See [gauss_hermite](gauss_hermite.md).

## Sources

- source: DLMF 3.5(v) and 3.5(vi) (Gauss quadrature, monic recurrence, Jacobi matrix), https://dlmf.nist.gov/3.5; locator: eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29; read: direct
- source: DLMF 3.5.27 (Gauss-Laguerre), https://dlmf.nist.gov/3.5; locator: eq. 3.5.27; read 2026-11-29; read: direct
- source: Golub, G. H. and Welsch, J. H. (1969), Calculation of Gauss quadrature rules, Math. Comp. 23; locator: missing; read: none
- source: scipy.special.roots_laguerre and roots_genlaguerre (BSD-3-Clause), scipy 1.16.3; locator: route X values only; source not read; read: none

## Validation routes

- Route O: mpmath at 60 digits, gauss.tsv and its _f32 twin; the bound of the fixture header (test: tests/gauss_classical.rs)
- Route X: scipy.special roots_laguerre, roots_genlaguerre (float64), the x_ref / w_ref columns; check as in the fixture header (test: tests/gauss_classical.rs)
- Route P: the properties of the helper in tests/common/ (parity, order, support, positive weights, moments, symmetric alpha = 0, the direct sum, as the helper doc says) (test: tests/gauss_classical.rs)

## Fixture rows

Counts select the spec fixture key `gauss_laguerre` from the first column, including error rows. The same spec key is used for each function listed below.

Report values preserve the JSON field order and numeric spelling. Counts in the report describe the rows actually replayed, which can differ from these fixture counts.

Gauss `max_x_err` uses units of `eps * s`; `max_w_err` uses `eps * w`. The complete tolerances multiply these scales by `kx` and `kw`. The report also counts moment checks from `moments.tsv` and its `_f32` twin, tested within `t * eps`.

| function | type | fixture file | fixture rows | report values |
| --- | --- | --- | --- | --- |
| gauss_laguerre | f64 | gauss.tsv | 151 | rules=11, nodes=151, moments=51, max_x_err=6.189e-1, max_w_err=9.103e1 |
| gauss_laguerre | f32 | gauss_f32.tsv | 69 | rules=9, nodes=69, moments=41, max_x_err=4.283e-1, max_w_err=2.003e1 |
| gauss_gen_laguerre | f64 | gauss.tsv | 151 | rules=44, nodes=604, moments=204, max_x_err=7.532e-1, max_w_err=2.247e2 |
| gauss_gen_laguerre | f32 | gauss_f32.tsv | 69 | rules=36, nodes=276, moments=164, max_x_err=4.236e-1, max_w_err=4.037e1 |

## Limits

None stated in the spec.
