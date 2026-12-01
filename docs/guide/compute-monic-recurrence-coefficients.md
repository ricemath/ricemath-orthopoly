# Compute monic recurrence coefficients

Compute classical orthogonal polynomial monic recurrence coefficients `alpha_k` and `beta_k` in dimensionless coordinates for Legendre, Chebyshev, Hermite, Laguerre, Gegenbauer, or Jacobi families.
The convention is `x p_k = p_{k+1} + alpha_k p_k + beta_k p_{k-1}`; `beta_0` is the integral of the weight.

## Compute one pair or a table

Run this body in a function returning `Result<(), ricemath_orthopoly::Error>`.
```rust
    use ricemath_orthopoly::{Family, recurrence_coefficients, recurrence_table};
    let family = Family::<f64>::Legendre;
    let pair = recurrence_coefficients(family, 0)?;
    let (mut alpha, mut beta) = ([0.0_f64; 3], [0.0_f64; 3]);
    recurrence_table(family, &mut alpha, &mut beta)?;
    println!("(alpha_0, beta_0) = {pair:?}; alpha = {alpha:?}, beta = {beta:?}");
    assert_eq!(pair, (0.0, 2.0));
    assert_eq!(alpha, [0.0; 3]);
    assert_eq!(beta[0], pair.1);
    Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `family` | choice | `Family` variant with valid parameters | `InvalidInput` |
| `k` | count | `0..=MAX_ORDER` (`2^20`) | `OrderTooLarge` |
| `alpha.len()` | count | `1..=MAX_ORDER + 1` | `EmptySlice` or `OrderTooLarge` |
| `beta.len()` | count | Equal to `alpha.len()` | `LengthMismatch` |
| Laguerre `alpha`; Jacobi `alpha`, `beta` | dimensionless | Finite and greater than `-1` | `InvalidInput` |
| Gegenbauer `lambda` | dimensionless | Finite, greater than `-1/2`, nonzero | `InvalidInput` |

The table fills indices from zero through length minus one. Classical coefficients are dimensionless.
For a physical measure, recurrence `alpha` has node units, positive-index `beta` has squared node units, and `beta[0]` has measure units; these routines use the classical dimensionless coordinates.

## Handle errors

Propagate errors with `?`, or display them and correct the named input. Table input errors leave both outputs unchanged.
Use a fallback arm when matching the non-exhaustive `Error` enum.
Very large finite parameters can produce unrepresentable coefficients; check output finiteness before using a table to construct a quadrature rule.

## Accuracy

The [validation report](../validation-report.json) records `max_o_err` below for each routine, divided by its full fixture bound.
The [spec](../../spec/recurrence_coefficients.yaml) covers indices through 64 plus 100, 1000, 100000, and `2^20`.

| Routine | `f64` rows / maximum | `f32` rows / maximum |
|---|---|---|
| `recurrence_coefficients` | 1533 / 0.5645 | 1533 / 0.5957 |
| `recurrence_table` | 1430 / 0.5645 | 1430 / 0.5957 |

[PLAN O9](../../PLAN.md#design-points) scales alpha error by `epsilon * (|alpha| + sqrt(beta))`, and beta error by `epsilon * beta`, with a fixture factor.
These are measured fixture results, not bounds for every accepted parameter.

## Pitfalls

Monic polynomials have leading coefficient one. The coefficients here do not directly reproduce the standard normalization of every evaluation function.
Do not replace `beta[0]` with zero: Golub–Welsch uses it as the total mass.
Symmetric families have exactly zero `alpha_k`. Removable singularities in Jacobi and Gegenbauer formulas are handled internally.
`f32` offers less precision and range; switching to `f64` does not extend the tested parameter set.

## Related

Use `gauss_from_recurrence` in [Gaussian quadrature](compute-gaussian-quadrature.md) to consume a table.
See [polynomial evaluation](evaluate-orthogonal-polynomials.md), [the function index](../../README.md#find-a-public-function), and [Clenshaw series](sum-chebyshev-and-legendre-series.md).
