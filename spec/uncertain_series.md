# Measured series sums

Functions: `uncertain::chebyshev_series_u`, `uncertain::legendre_series_u`.

Both take `coeffs: &[Measured<T>]`, `x: Measured<T>` and `work: &mut [T]`,
and return `Result<Uncertain<T>, UncertainError>`, for `T: Float`.
The work slice must have exactly one entry per coefficient; it receives their
nominal values. No allocation or covariance storage is used.

For the basis `p_k` of the plain series, the derivatives are
`df/dc_k = p_k(x)` and `df/dx = sum c_k p'_k(x)`.
For independent inputs the variance is
`sum (p_k(x) u(c_k))² + (sum c_k p'_k(x) u(x))²`.
This is the task's first-order propagation rule applied to the plain sum;
it is derived directly by linearity and the chain rule.
The plain function calculates the nominal value in `T`, bit for bit.
Derivatives and variance are evaluated in `f64`, and the standard deviation
is rounded to `T`. All finite x are allowed, including endpoints and values
outside the fixture interval. Nonfinite results or spreads are unavailable.
Empty input, order, nonfinite input and work-size errors use the plain Error.
Coefficient and output units agree; x is dimensionless.

Validation: `tests/uncertain_series.rs::series_values_match_bits_and_analytic_variance`
checks the one-line quadratic derivatives independently and nominal result bits.
The other tests cover exact inputs, constant sums, endpoints, outside-interval
points, f32 bits, empty inputs, work mismatch and overflow.
The existing plain `tests/series.rs` replays the O and X oracles and P identities;
no new oracle fixtures or reference values are introduced.
