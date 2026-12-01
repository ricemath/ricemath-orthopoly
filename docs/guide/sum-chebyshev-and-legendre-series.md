# Sum Chebyshev and Legendre series

Sum Chebyshev first-kind or Legendre polynomial series with Clenshaw summation at a dimensionless coordinate; the result has the units of the coefficients.
Both functions compute `sum c_k p_k(x)` using the supplied coefficients in increasing order of degree.

## Compute a series value

Run this body in a function returning `Result<(), ricemath_orthopoly::Error>`.
```rust
    use ricemath_orthopoly::{chebyshev_series, legendre_series};
    let coefficients = [1.0_f64, 2.0, 3.0]; // Dimensionless in this example.
    let x = 0.5_f64; // Dimensionless coordinate.
    let chebyshev = chebyshev_series(&coefficients, x)?;
    let legendre = legendre_series(&coefficients, x)?;
    println!("Chebyshev sum = {chebyshev}; Legendre sum = {legendre}");
    assert_eq!(chebyshev, 0.5);
    assert_eq!(legendre, 1.625);
    Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `coeffs` values | Result units | Every value finite | `InvalidInput` |
| `coeffs.len()` | count | `1..=MAX_ORDER + 1`, degree at most `2^20` | `EmptySlice` or `OrderTooLarge` |
| `x` | dimensionless | Every finite value | `InvalidInput` |

## Handle errors

Use `?` to propagate errors, or display the error and correct the named input.
Supply at least a constant coefficient, remove nonfinite coefficients, and check the degree limit before retrying.
Use a fallback arm when matching the non-exhaustive `Error` enum.
The routines validate inputs; a finite input does not guarantee a finite result. Check `is_finite()` when overflow matters.

## Accuracy

The [validation report](../validation-report.json) records 140 rows per routine and type.
These `max_o_err` values are errors divided by the full fixture bound, `16 * epsilon * sum |c_k|` ([PLAN O10](../../PLAN.md#design-points)).

| Routine | `f64` maximum | `f32` maximum |
|---|---|---|
| `chebyshev_series` | 0.07857 | 0.04373 |
| `legendre_series` | 0.1882 | 0.1333 |

The [Chebyshev spec](../../spec/chebyshev_series.yaml) and [Legendre spec](../../spec/legendre_series.yaml) cover coefficient counts 1, 2, 5, 16, and 50, with `x` in `[-1, 1]`.
The fixture bound applies there; acceptance of other finite `x` is not an accuracy promise.
The method is Clenshaw (1955); the specs record the paper as `read: none`, with locator `missing`.

## Pitfalls

The constant coefficient `c_0` is used in full, without halving. Convert coefficients from conventions that use `c_0/2`.
Chebyshev coefficients multiply `T_k`, not `U_k` or powers of `x`; Legendre coefficients multiply `P_k`.
Cancellation near a zero makes relative error misleading; the validation bound uses the coefficient sum.
Map physical coordinates to dimensionless `x`. Keep coefficient units consistent.
`f32` has less precision and range; large coefficients or evaluation outside `[-1, 1]` can overflow.

## Related

Use [polynomial evaluation](evaluate-orthogonal-polynomials.md) for individual basis values.
See [monic coefficients](compute-monic-recurrence-coefficients.md), [Gaussian quadrature](compute-gaussian-quadrature.md), and [the function index](../../README.md#find-a-public-function).
