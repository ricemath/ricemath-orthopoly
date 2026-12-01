# stieltjes

Function: stieltjes

```rust
pub fn stieltjes<T: Float>(nodes: &[T], weights: &[T], alpha: &mut [T], beta: &mut [T], work: &mut [T]) -> Result<(), Error>
```

alpha_k = (x p_k, p_k) / (p_k, p_k), beta_k = (p_k, p_k) / (p_{k-1}, p_{k-1}), beta_0 = sum w_i, with (f, g) = sum_i w_i f(x_i) g(x_i) and the monic p_k of the recurrence

The output describes the monic orthogonal polynomials of the input discrete measure. The coefficient beta at index zero is the sum of the input weights.

Method: the two vectors of p_k values at the nodes are kept in work (length 2 N); scale them each step (orthonormal form) so that they do not overflow

Input range and behavior: N = nodes.len() = weights.len() >= 1 (EmptySlice nodes, LengthMismatch weights); m = alpha.len() = beta.len() <= N (LengthMismatch beta, alpha); work.len() = 2 N (LengthMismatch work); nodes finite (InvalidInput nodes); weights finite and > 0 (InvalidInput weights); fixtures: the Gauss rules of gauss.tsv with n <= 20, m = n

## Sources

- source: Gautschi, W. (2004), Orthogonal Polynomials: Computation and Approximation, Oxford University Press (discrete Stieltjes procedure, Lanczos method); locator: missing; read: none
- source: DLMF 3.5(v) and 3.5(vi) (Gauss quadrature, monic recurrence, Jacobi matrix), https://dlmf.nist.gov/3.5; locator: eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29; read: direct

## Validation routes

- Route O: mpmath at 60 digits, discrete.tsv and its _f32 twin; the bound of the fixture header (test: tests/discrete.rs)
- Route X: no scipy routine: route X is the second oracle formula of the generator (closed-form moments of moments.tsv / mpmath functions); the test checks the fixture bound (test: tests/discrete.rs)
- Route P: the properties of the helper in tests/common/ (parity, order, support, positive weights, moments, symmetric alpha = 0, the direct sum, as the helper doc says) (test: tests/discrete.rs)

## Fixture rows

Counts select the spec fixture key `stieltjes` from the first column, including error rows. The same spec key is used for each function listed below.

Report values preserve the JSON field order and numeric spelling. Counts in the report describe the rows actually replayed, which can differ from these fixture counts.

Here `max_o_err` is the largest error divided by the complete fixture bound, including the row tolerance factor.

| function | type | fixture file | fixture rows | report values |
| --- | --- | --- | --- | --- |
| stieltjes | f64 | discrete.tsv | 1300 | rows=1300, max_o_err=2.194e-1 |
| stieltjes | f32 | discrete_f32.tsv | 1300 | rows=1300, max_o_err=1.777e-1 |

## Limits

None stated in the spec.
