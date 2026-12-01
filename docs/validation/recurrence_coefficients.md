# recurrence_coefficients

Function: recurrence_coefficients
Function: recurrence_table

```rust
pub fn recurrence_coefficients<T: Float>(family: Family<T>, k: usize) -> Result<(T, T), Error>
pub fn recurrence_table<T: Float>(family: Family<T>, alpha: &mut [T], beta: &mut [T]) -> Result<(), Error>
```

alpha_k, beta_k of x p_k = p_{k+1} + alpha_k p_k + beta_k p_{k-1} (monic p_k)

These coefficients use monic polynomials, whose leading coefficient is one. The coefficient beta at index zero records the integral of the DLMF weight.

Method: Legendre beta_k = k^2/(4k^2 - 1); Chebyshev T beta_1 = 1/2, beta_k = 1/4; U beta_k = 1/4; Hermite H beta_k = k/2; He beta_k = k; Laguerre alpha_k = 2k + alpha + 1, beta_k = k (k + alpha); Gegenbauer beta_k = k (k + 2 lambda - 1) / (4 (k + lambda)(k + lambda - 1)); Jacobi alpha_k = (b^2 - a^2)/((2k+a+b)(2k+a+b+2)), beta_k = 4k(k+a)(k+b)(k+a+b)/((2k+a+b)^2 (2k+a+b+1)(2k+a+b-1)), beta_1 = 4(1+a)(1+b)/((2+a+b)^2 (3+a+b)); beta_0 = h_0 of DLMF Table 18.3.1 (Gamma functions through Float::ln_gamma and exp)

Input range and behavior: k <= MAX_ORDER (else OrderTooLarge k); parameters as Family::check; the fixtures hold k <= 64 and k in {100, 1000, 100000, 2^20}

## Sources

- source: DLMF 3.5(v) and 3.5(vi) (Gauss quadrature, monic recurrence, Jacobi matrix), https://dlmf.nist.gov/3.5; locator: eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29; read: direct
- source: DLMF Table 18.3.1 (weights, supports, parameter rules, normalizations), https://dlmf.nist.gov/18.3; locator: Table 18.3.1; read 2026-11-29; read: direct
- source: DLMF 18.9.2 (the Jacobi recurrence coefficients), https://dlmf.nist.gov/18.9; locator: eq. 18.9.2; read 2026-11-29; read: direct

## Validation routes

- Route O: mpmath at 60 digits, recurrence.tsv and its _f32 twin; the bound of the fixture header (test: tests/recurrence.rs)
- Route X: no scipy routine: route X is the second oracle formula of the generator (closed-form moments of moments.tsv / mpmath functions); the test checks the fixture bound (test: tests/recurrence.rs)
- Route P: the properties of the helper in tests/common/ (parity, order, support, positive weights, moments, symmetric alpha = 0, the direct sum, as the helper doc says) (test: tests/recurrence.rs)

## Fixture rows

Counts select the spec fixture key `all` from the first column, including error rows. Here `all` selects every family.

Report values preserve the JSON field order and numeric spelling. Counts in the report describe the rows actually replayed, which can differ from these fixture counts.

Here `max_o_err` is the largest error divided by the complete fixture bound, including the row tolerance factor.

| function | type | fixture file | fixture rows | report values |
| --- | --- | --- | --- | --- |
| recurrence_coefficients | f64 | recurrence.tsv | 1533 | rows=1533, max_o_err=5.645e-1 |
| recurrence_coefficients | f32 | recurrence_f32.tsv | 1533 | rows=1533, max_o_err=5.957e-1 |
| recurrence_table | f64 | recurrence.tsv | 1533 | rows=1430, max_o_err=5.645e-1 |
| recurrence_table | f32 | recurrence_f32.tsv | 1533 | rows=1430, max_o_err=5.957e-1 |

## Limits

None stated in the spec.
