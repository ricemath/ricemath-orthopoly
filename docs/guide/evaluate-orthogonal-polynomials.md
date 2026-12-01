# Evaluate orthogonal polynomials and derivatives

Evaluate Legendre, Chebyshev, Hermite, Laguerre, Gegenbauer (ultraspherical), and Jacobi polynomials and their first derivatives at a dimensionless coordinate using the three-term recurrence.
Use the value function for one order, `_with_derivative` for value and derivative, or `_all` for all orders through the output length minus one.

## Compute a value and derivative

Run this body in a function returning `Result<(), ricemath_orthopoly::Error>`.
```rust
    use ricemath_orthopoly::{legendre_p_all, legendre_p_with_derivative};
    let x = 1.0_f64; // Dimensionless coordinate.
    let (value, derivative) = legendre_p_with_derivative(2, x)?;
    let mut values = [0.0_f64; 3];
    legendre_p_all(x, &mut values)?;
    println!("P_2({x}) = {value}, dP_2/dx = {derivative}; P_0..P_2 = {values:?}");
    assert_eq!((value, derivative), (1.0, 3.0));
    assert_eq!(values, [1.0; 3]);
    Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `n` | count | `0..=MAX_ORDER` (`2^20`) | `OrderTooLarge` |
| `x` | dimensionless | Every finite value | `InvalidInput` |
| `out.len()` for `_all` | count | `1..=MAX_ORDER + 1` | `EmptySlice` or `OrderTooLarge` |
| Laguerre `alpha`; Jacobi `alpha`, `beta` | dimensionless | Finite and greater than `-1` | `InvalidInput` |
| Gegenbauer `lambda` | dimensionless | Finite, greater than `-1/2`, nonzero | `InvalidInput` |

Values and derivatives with respect to `x` are dimensionless. The complete function names and signatures are in the [function index](../../README.md#find-a-public-function).

## Handle errors

Propagate errors with `?`, or display the error to identify the invalid input.
Correct the order, parameter, or output length before retrying. `Error` is non-exhaustive; use a fallback arm when matching it.
Overflow can return signed infinity in `Ok`; check `is_finite()` if the application needs a finite result.

## Accuracy

The [validation report](../validation-report.json) gives these maxima for value / derivative; value-only and fill routines have the same value maxima.
Each error is divided by `epsilon * (n + 1) * max_{j<=n}|p_j(x)|`, using derivatives for the derivative column ([PLAN O6](../../PLAN.md#design-points)). These are measured scaled errors, not relative-error promises.

| Family | `f64` value / derivative | `f32` value / derivative |
|---|---|---|
| Legendre | 0.6634 / 0.8512 | 1.689 / 0.9970 |
| Chebyshev T | 0.5202 / 0.5943 | 0.9806 / 0.8488 |
| Chebyshev U | 0.4909 / 1.250 | 1.345 / 0.8996 |
| Hermite H | 0.2426 / 0.2664 | 0.4060 / 0.2253 |
| Hermite He | 0.2023 / 0.2664 | 0.1480 / 0.6974 |
| Laguerre | 0.6634 / 1.093 | 1.667 / 0.7238 |
| Generalized Laguerre | 3.580 / 5.317 | 2.878 / 2.218 |
| Gegenbauer | 1.505 / 1.438 | 1.689 / 0.9970 |
| Jacobi | 3.322 / 2.063 | 1.689 / 2.171 |

## Pitfalls

Polynomial normalization matters: physicists' Hermite `hermite_h` and probabilists' `hermite_he` differ; Chebyshev T and U differ too.
Orthogonality supports do not restrict evaluation to those supports. Accepted finite inputs extend beyond fixture coverage; see each [spec's range note](../../spec/).
`f32` overflows sooner. Inside the Hermite zeros, overflowing values have no accuracy promise ([Hermite spec](../../spec/hermite_h.yaml)).
Map physical coordinates to dimensionless `x` before evaluating; derivatives returned here are with respect to that `x`.

## Related

[Monic coefficients](compute-monic-recurrence-coefficients.md), [Gaussian quadrature](compute-gaussian-quadrature.md), and [Clenshaw series](sum-chebyshev-and-legendre-series.md) use the same classical families.
