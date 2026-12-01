# gauss_gegenbauer

Function: gauss_gegenbauer

```rust
pub fn gauss_gegenbauer<T: Float>(lambda: T, nodes: &mut [T], weights: &mut [T], work: &mut [T]) -> Result<(), Error>
```

weight (1 - x^2)^(lambda - 1/2) on [-1, 1]

The nodes and weights approximate the integral against the stated DLMF weight. The weights include its total mass; they are not normalized to sum to one.

Method: as gauss_hermite

Input range and behavior: lambda finite, > -1/2, not 0 (InvalidInput lambda); fixtures lambda in {-0.25, 0.5, 2.75, 10}

The method forms the monic recurrence, solves its symmetric Jacobi matrix, refines nodes with Newton steps, and obtains weights from the Christoffel sum. See [gauss_hermite](gauss_hermite.md).

## Sources

- source: DLMF 3.5(v) and 3.5(vi) (Gauss quadrature, monic recurrence, Jacobi matrix), https://dlmf.nist.gov/3.5; locator: eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29; read: direct
- source: Golub, G. H. and Welsch, J. H. (1969), Calculation of Gauss quadrature rules, Math. Comp. 23; locator: missing; read: none
- source: scipy.special.roots_gegenbauer (BSD-3-Clause), scipy 1.16.3; locator: route X values only; source not read; read: none

## Validation routes

- Route O: mpmath at 60 digits, gauss.tsv and its _f32 twin; the bound of the fixture header (test: tests/gauss_classical.rs)
- Route X: scipy.special roots_gegenbauer (float64), the x_ref / w_ref columns; check as in the fixture header (test: tests/gauss_classical.rs)
- Route P: the properties of the helper in tests/common/ (parity, order, support, positive weights, moments, symmetric alpha = 0, the direct sum, as the helper doc says) (test: tests/gauss_classical.rs)

## Fixture rows

Counts select the spec fixture key `gauss_gegenbauer` from the first column, including error rows. The same spec key is used for each function listed below.

Report values preserve the JSON field order and numeric spelling. Counts in the report describe the rows actually replayed, which can differ from these fixture counts.

Gauss `max_x_err` uses units of `eps * s`; `max_w_err` uses `eps * w`. The complete tolerances multiply these scales by `kx` and `kw`. The report also counts moment checks from `moments.tsv` and its `_f32` twin, tested within `t * eps`.

| function | type | fixture file | fixture rows | report values |
| --- | --- | --- | --- | --- |
| gauss_gegenbauer | f64 | gauss.tsv | 604 | rules=44, nodes=604, moments=204, max_x_err=7.353e-1, max_w_err=1.976e2 |
| gauss_gegenbauer | f32 | gauss_f32.tsv | 276 | rules=36, nodes=276, moments=164, max_x_err=5.588e-1, max_w_err=2.937e1 |

## Limits

None stated in the spec.
