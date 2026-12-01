# gauss_jacobi

Function: gauss_jacobi

```rust
pub fn gauss_jacobi<T: Float>(alpha: T, beta: T, nodes: &mut [T], weights: &mut [T], work: &mut [T]) -> Result<(), Error>
```

weight (1 - x)^alpha (1 + x)^beta on [-1, 1]

The nodes and weights approximate the integral against the stated DLMF weight. The weights include its total mass; they are not normalized to sum to one.

Method: as gauss_hermite

Input range and behavior: alpha, beta finite and > -1 (InvalidInput alpha or beta); fixtures as jacobi_p

The method forms the monic recurrence, solves its symmetric Jacobi matrix, refines nodes with Newton steps, and obtains weights from the Christoffel sum. See [gauss_hermite](gauss_hermite.md).

## Sources

- source: DLMF 3.5(v) and 3.5(vi) (Gauss quadrature, monic recurrence, Jacobi matrix), https://dlmf.nist.gov/3.5; locator: eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29; read: direct
- source: DLMF 3.5.26 (Gauss-Jacobi), https://dlmf.nist.gov/3.5; locator: eq. 3.5.26; read 2026-11-29; read: direct
- source: Golub, G. H. and Welsch, J. H. (1969), Calculation of Gauss quadrature rules, Math. Comp. 23; locator: missing; read: none
- source: scipy.special.roots_jacobi (BSD-3-Clause), scipy 1.16.3; locator: route X values only; source not read; read: none

## Validation routes

- Route O: mpmath at 60 digits, gauss.tsv and its _f32 twin; the bound of the fixture header (test: tests/gauss_classical.rs)
- Route X: scipy.special roots_jacobi (float64), the x_ref / w_ref columns; check as in the fixture header (test: tests/gauss_classical.rs)
- Route P: the properties of the helper in tests/common/ (parity, order, support, positive weights, moments, symmetric alpha = 0, the direct sum, as the helper doc says) (test: tests/gauss_classical.rs)

## Fixture rows

Counts select the spec fixture key `gauss_jacobi` from the first column, including error rows. The same spec key is used for each function listed below.

Report values preserve the JSON field order and numeric spelling. Counts in the report describe the rows actually replayed, which can differ from these fixture counts.

Gauss `max_x_err` uses units of `eps * s`; `max_w_err` uses `eps * w`. The complete tolerances multiply these scales by `kx` and `kw`. The report also counts moment checks from `moments.tsv` and its `_f32` twin, tested within `t * eps`.

| function | type | fixture file | fixture rows | report values |
| --- | --- | --- | --- | --- |
| gauss_jacobi | f64 | gauss.tsv | 906 | rules=66, nodes=906, moments=306, max_x_err=6.455e-1, max_w_err=2.655e2 |
| gauss_jacobi | f32 | gauss_f32.tsv | 414 | rules=54, nodes=414, moments=246, max_x_err=4.881e-1, max_w_err=6.810e1 |

## Limits

None stated in the spec.
