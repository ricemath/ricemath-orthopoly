# Compute Gaussian quadrature nodes and weights

Compute Gaussian quadrature nodes and weights for weighted integrals in dimensionless coordinates with Gauss-Legendre, Gauss-Chebyshev, Radau, Lobatto, or Golub–Welsch rules.
Sum `weight * integrand(node)`; the rule already includes the family's weight function.

## Compute a Gauss-Legendre integral

Run this body in a function returning `Result<(), ricemath_orthopoly::Error>`.
```rust
    use ricemath_orthopoly::gauss_legendre;
    let (mut nodes, mut weights) = ([0.0_f64; 4], [0.0_f64; 4]);
    gauss_legendre(&mut nodes, &mut weights)?;
    let integral: f64 = nodes.iter().zip(weights).map(|(x, w)| w * x * x).sum();
    println!("Integral of x^2 over [-1, 1] = {integral}; nodes = {nodes:?}");
    assert!((integral - 2.0 / 3.0).abs() < 16.0 * f64::EPSILON);
    Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `nodes.len()` = `n` | count | `1..=MAX_ORDER` (`2^20`); Lobatto needs `n >= 2` | `EmptySlice`, `OrderTooLarge`, or `InvalidInput` |
| `weights`, required `work` | dimensionless outputs / scratch | Each length `n` | `LengthMismatch` |
| Laguerre `alpha`; Jacobi `alpha`, `beta` | dimensionless | Finite and greater than `-1` | `InvalidInput` |
| Gegenbauer `lambda` | dimensionless | Finite, greater than `-1/2`, nonzero | `InvalidInput` |
| `gauss_from_recurrence` input `alpha`, `beta` | Recurrence units | Each length `n`; finite entries; all `beta > 0` | `LengthMismatch` or `InvalidInput` |

Classical nodes and weights are dimensionless. For an application recurrence, nodes have node units, positive-index beta has squared node units, and beta zero and weights have measure units.
Only the Golub–Welsch routines require `work` of length `n`. Inputs and exact signatures are in the [function index](../../README.md#find-a-public-function).

## Handle errors

Propagate errors with `?`, or display them and fix invalid parameters or slice sizes.
On `NoConvergence`, discard outputs; try a smaller order or `f64`, then check that choice against the application's needs.
Use a fallback arm when matching the non-exhaustive `Error` enum. Do not use partially written arrays after an error.

## Accuracy

The [validation report](../validation-report.json) gives these measured node / weight maxima. Node errors are divided by `epsilon * max |node|`; weight errors by `epsilon * oracle_weight` ([PLAN O7](../../PLAN.md#design-points)).

| Function suffix after `gauss_` | Weight and support | `f64` node / weight | `f32` node / weight |
|---|---|---|---|
| `legendre` | 1 on `[-1,1]` | 0.5207 / 39.29 | 0.5462 / 34.15 |
| `chebyshev_t` | `(1-x²)^(-1/2)` on `[-1,1]` | 1.000 / 0.9549 | 0.7504 / 0.2334 |
| `chebyshev_u` | `(1-x²)^(1/2)` on `[-1,1]` | 1.000 / 2.865 | 1.066 / 2.182 |
| `radau_legendre` | 1 on `[-1,1]`, includes -1 | 0.5000 / 9831 | 0.4397 / 883.0 |
| `lobatto_legendre` | 1 on `[-1,1]`, includes both ends | 0.5000 / 19.53 | 0.3758 / 11.50 |
| `hermite` | `exp(-x²)` on real line | 0.8712 / 71.28 | 0.5112 / 15.50 |
| `hermite_e` | `exp(-x²/2)` on real line | 0.8231 / 56.57 | 0.5593 / 32.58 |
| `laguerre` | `exp(-x)` on `[0,infinity)` | 0.6189 / 91.03 | 0.4283 / 20.03 |
| `gen_laguerre` | `x^alpha exp(-x)` on `[0,infinity)` | 0.7532 / 224.7 | 0.4236 / 40.37 |
| `gegenbauer` | `(1-x²)^(lambda-1/2)` on `[-1,1]` | 0.7353 / 197.6 | 0.5588 / 29.37 |
| `jacobi` | `(1-x)^alpha (1+x)^beta` on `[-1,1]` | 0.6455 / 265.5 | 0.4881 / 68.10 |
| `from_recurrence` | Supplied measure | 0.8712 / 266.6 | 0.5593 / 77.83 |

These are fixture results, not bounds for all accepted inputs. The [specs](../../spec/gauss_legendre.yaml) test selected orders through 50 for `f64` and 20 for `f32`; parameterized rules test selected parameters ([spec directory](../../spec/)).
Legendre uses Newton iteration, Chebyshev uses closed forms, and the other classical families use Golub and Welsch's Jacobi-matrix method with implicit QL. Radau and Lobatto use Newton iteration ([PLAN O8](../../PLAN.md#design-points)).

## Pitfalls

Do not multiply the family's weight function into the integrand again. Hermite H and He use different weights and coordinate scales.
For a finite physical interval, transform nodes and weights with the interval's coordinate change and Jacobian; Legendre's default interval is `[-1,1]`.
Returned nodes are increasing. Radau fixes the left endpoint only; Lobatto needs at least two nodes.
`f32` can lose tiny weights; an accepted order up to `MAX_ORDER` is not a promise of convergence or accuracy at that order.

## Related

Build custom rules from [monic recurrence coefficients](compute-monic-recurrence-coefficients.md).
See [polynomial evaluation](evaluate-orthogonal-polynomials.md) and [Clenshaw series](sum-chebyshev-and-legendre-series.md).
