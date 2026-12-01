# lanczos

Function: lanczos

```rust
pub fn lanczos<T: Float>(nodes: &[T], weights: &[T], alpha: &mut [T], beta: &mut [T], work: &mut [T]) -> Result<(), Error>
```

the same coefficients, from the Jacobi matrix that has the nodes as eigenvalues and sqrt(w_i / beta_0) as first eigenvector components

The output describes the monic orthogonal polynomials of the input discrete measure. The coefficient beta at index zero is the sum of the input weights.

Method: add the nodes one by one to a symmetric tridiagonal matrix with plane (Givens) rotations (orthogonal similarity), the diagonal and the off-diagonal in work (length 2 N); stable where Stieltjes loses accuracy

Input range and behavior: as stieltjes

See [stieltjes](stieltjes.md) for the input and slice-length requirements shared by both discrete-measure routines.

## Sources

- source: Gragg, W. B. and Harrod, W. J. (1984), The numerically stable reconstruction of Jacobi matrices from spectral data, Numer. Math. 44; locator: missing; read: none
- source: Gautschi, W. (2004), Orthogonal Polynomials: Computation and Approximation, Oxford University Press (discrete Stieltjes procedure, Lanczos method); locator: missing; read: none
- source: DLMF 3.5(v) and 3.5(vi) (Gauss quadrature, monic recurrence, Jacobi matrix), https://dlmf.nist.gov/3.5; locator: eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29; read: direct

## Validation routes

- Route O: mpmath at 60 digits, discrete.tsv and its _f32 twin; the bound of the fixture header (test: tests/discrete.rs)
- Route X: no scipy routine: route X is the second oracle formula of the generator (closed-form moments of moments.tsv / mpmath functions); the test checks the fixture bound (test: tests/discrete.rs)
- Route P: the properties of the helper in tests/common/ (parity, order, support, positive weights, moments, symmetric alpha = 0, the direct sum, as the helper doc says) (test: tests/discrete.rs)

## Fixture rows

Counts select the spec fixture key `lanczos` from the first column, including error rows. The same spec key is used for each function listed below.

Report values preserve the JSON field order and numeric spelling. Counts in the report describe the rows actually replayed, which can differ from these fixture counts.

Here `max_o_err` is the largest error divided by the complete fixture bound, including the row tolerance factor.

| function | type | fixture file | fixture rows | report values |
| --- | --- | --- | --- | --- |
| lanczos | f64 | discrete.tsv | 1300 | rows=1300, max_o_err=8.287e-1 |
| lanczos | f32 | discrete_f32.tsv | 1300 | rows=1300, max_o_err=6.275e-1 |

## Limits

None stated in the spec.
