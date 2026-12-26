# Methods of src/uncertain.rs

What the code does, for each public function that is not a same-as form. Checked by `tools/bibliography.py --check`.

The module gives a plain value of a polynomial together with a first-order standard deviation. No source was read for the propagation rule (`read: none`); each section that claims a complete method has its derivation. A `_u` function takes one `Measured` (value and standard deviation, same unit) for each real input in the order of the plain function; the order `n` stays a plain integer. A `_propagate` function takes arrays of values and standard deviations and an optional correlation matrix `R`, and also returns the gradient.

## Measured::new

**Calculates:** a `Measured` number from a value and a standard deviation (same unit).

**Steps:** reject a standard deviation that is NaN, infinite or negative (`UncertainError::BadStdDev`); otherwise store both numbers. The value is not checked here; the function that gets it checks its range.

**Range and errors:** `UncertainError::BadStdDev`.

**Source:** a definition of the type.

## Measured::exact

**Calculates:** a `Measured` number with the standard deviation 0.

**Steps:** store the value and `0`.

**Range and errors:** none.

**Source:** a definition of the type.

## Measured::value

**Calculates:** the nominal value of a `Measured` number.

**Steps:** return the stored value.

**Range and errors:** none.

**Source:** a definition of the type.

## Measured::std_dev

**Calculates:** the standard deviation of a `Measured` number.

**Steps:** return the stored standard deviation.

**Range and errors:** none.

**Source:** a definition of the type.

## value_u_and_propagate

For the functions `<f>_u` and `<f>_propagate` with `<f>` one of `chebyshev_t`, `gegenbauer_c`, `hermite_h`, `hermite_he`, `jacobi_p`, `laguerre_l`, `gen_laguerre_l`, `legendre_p`.

**Calculates:** the plain value `p_n` of the polynomial with its standard deviation `sd = sqrt(g^T D R D g)`, where `g` is the gradient of `p_n` with respect to the real inputs, `D = diag(u)` holds the standard deviations and `R` is the correlation matrix (the identity for `_u`). The `_propagate` form also returns `g`.

**Inputs (in this order, the last one is `x`):** Chebyshev T, Hermite H, Hermite He, Laguerre, Legendre: `[x]`. Generalised Laguerre: `[alpha, x]`. Gegenbauer: `[lambda, x]`. Jacobi: `[alpha, beta, x]`.

**Steps:**

1. Compute the plain value with the plain function; its errors are returned.
2. `prepare`: each standard deviation must be finite and not negative (`BadStdDev`, with the input name); a correlation matrix must have a unit diagonal, be symmetric and be positive semidefinite within `1e-10` (`BadCorrelation`, checked by an elimination).
3. `poly`: run the three-term recurrence `p_{k+1} = (A_k x + B_k) p_k - C_k p_{k-1}` for `k = 0 .. n-1` on second-order jets (value, gradient, Hessian in the inputs) in `f64`, with the coefficients `A_k`, `B_k`, `C_k` of the family as jets of the parameters. A nonfinite term gives a NaN jet.
4. `finish`: if the value or a gradient entry is not finite, or the result is not finite, the answer is `Unavailable`. Otherwise `sd = sqrt(sum_ij g_i g_j u_i u_j R_ij)` (`combine`; an input with `u = 0` adds nothing, whatever its slope).
5. The warning `near_limit` is set when a parameter has `nominal - 2 u` at or below the lower edge of its domain (`-1` for `alpha`, `beta`; `-1/2` for `lambda`), or, for `lambda`, when `|lambda| <= 2 u` (the hole at 0).

**Range and errors:** the errors of the plain function (`UncertainError::Plain`), `BadStdDev`, `BadCorrelation`, `Unavailable`.

Derivation (complete): let `f(theta)` be the value as a function of the inputs `theta` with small errors `delta` of mean 0 and covariance `D R D`. The first-order Taylor expansion is `f(theta + delta) = f(theta) + g^T delta`, so the variance is `E[(g^T delta)^2] = g^T D R D g`; its square root is `sd`. The gradient `g` is exact, because the jets follow the sum, difference, product and quotient rules of the derivative through each step of the recurrence, and the recurrence is the definition of `p_n`.

## value_with_derivative_u_and_propagate

For the functions `<f>_with_derivative_u` and `<f>_with_derivative_propagate` with `<f>` one of `chebyshev_t`, `chebyshev_u`, `gegenbauer_c`, `hermite_h`, `hermite_he`, `jacobi_p`, `laguerre_l`, `gen_laguerre_l`, `legendre_p`.

**Calculates:** the pair `(p_n, dp_n/dx)` of the plain function, each with its own standard deviation (and, for `_propagate`, its own gradient). The inputs are those of `value_u_and_propagate`.

**Steps:** as `value_u_and_propagate`, with these changes: the plain pair comes from the plain `_with_derivative` function; the gradient of the value is the gradient of the jet; the gradient of the derivative is the row of the Hessian for `x` (`jet.h[N-1]`), because `d/dtheta_i (dp/dx) = d^2 p / (dx dtheta_i)`. Each of the two outputs is `finish`ed on its own; the call fails with `Unavailable` only when both fail.

**Range and errors:** as `value_u_and_propagate`.

Derivation (complete): the value is as for `value_u_and_propagate`. The gradient of `dp/dx` with respect to the inputs is the mixed second derivative, which the jets carry in the Hessian (second-order product and quotient rules); the standard deviation of the derivative then follows from the same first-order variance formula.

## recurrence_coefficients_propagate

**Calculates:** the monic coefficients `(alpha_k, beta_k)` of `recurrence_coefficients` with the standard deviation and gradient of each, for the two real parameters `(a, b)` of the family (an unused parameter has standard deviation 0 and gradient 0).

**Steps:**

1. Compute the plain pair with `recurrence_coefficients`.
2. Take the parameters of the family (`family_inputs`: Laguerre `[alpha]`, Gegenbauer `[lambda]`, Jacobi `[alpha, beta]`, other families none); `prepare` checks the standard deviations and the matrix as above, and the standard deviations of unused slots are set to 0.
3. `recurrence_jets` evaluates the closed forms of `recurrence_coefficients` on jets in `f64`; the weight integrals `beta_0` use `exp(lgamma)` with the digamma function for the gradient (`d/da Gamma(a + 1) = Gamma(a + 1) psi(a + 1)`). Jacobi uses `jacobi_jets`.
4. `finish` each of `alpha` and `beta`; if both fail, the call returns `Unavailable`.

**Range and errors:** the errors of `recurrence_coefficients`, `BadStdDev`, `BadCorrelation`, `Unavailable`.

Derivation (complete): the closed forms are rational functions of the parameters, or the weight integral `exp(ln_gamma(.))`; the jets differentiate them by the product, quotient and chain rules, and the variance follows from the first-order formula of `value_u_and_propagate`. The closed forms themselves are those of `recurrence_coefficients` (DLMF, read 2026-11-29).

## recurrence_coefficients_u

**Calculates:** the same as `recurrence_coefficients_propagate` with no correlation matrix, for a family whose parameters are `Measured` numbers; each coefficient is returned with its standard deviation or as unavailable.

**Steps:** split the family into the plain family (the values) and the standard deviations of its parameters (0 for the families without parameter); call `recurrence_coefficients_propagate` with `None`; keep only the outputs, not the gradients.

**Range and errors:** as `recurrence_coefficients_propagate`.

Derivation (complete): as `recurrence_coefficients_propagate`, with `R` the identity matrix.
