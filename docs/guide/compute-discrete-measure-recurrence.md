# Compute recurrence coefficients of a discrete measure

Recover the monic three-term recurrence coefficients `alpha_k` and `beta_k` (Jacobi matrix entries) of orthogonal polynomials for a weighted set of points, with the discrete Stieltjes procedure (`stieltjes`) or the Lanczos method (`lanczos`).
The convention is `x p_k = p_{k+1} + alpha_k p_k + beta_k p_{k-1}`; `beta_0` is the sum of the weights.

## Compute alpha and beta from nodes and weights

Run this body in a function returning `Result<(), ricemath_orthopoly::Error>`.
```rust
    use ricemath_orthopoly::{lanczos, stieltjes};
    let nodes = [-1.0_f64, 1.0]; // Node units.
    let weights = [1.0_f64, 1.0]; // Measure units.
    let (mut alpha, mut beta, mut work) = ([0.0_f64; 2], [0.0_f64; 2], [0.0_f64; 4]);
    stieltjes(&nodes, &weights, &mut alpha, &mut beta, &mut work)?;
    let (mut alpha_l, mut beta_l) = ([0.0_f64; 2], [0.0_f64; 2]);
    lanczos(&nodes, &weights, &mut alpha_l, &mut beta_l, &mut work)?;
    println!("alpha = {alpha:?}, beta = {beta:?}; Lanczos beta = {beta_l:?}");
    assert!(alpha.iter().chain(&alpha_l).all(|a| a.abs() < 1e-14));
    assert!((beta[0] - 2.0).abs() < 1e-14 && (beta[1] - 1.0).abs() < 1e-14);
    assert!((beta_l[0] - 2.0).abs() < 1e-14 && (beta_l[1] - 1.0).abs() < 1e-14);
    Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `nodes` | node units | `N >= 1` finite values | `EmptySlice` or `InvalidInput` |
| `weights` | measure units | Length `N`, finite and positive | `LengthMismatch` or `InvalidInput` |
| `alpha`, `beta` | node units, squared node units | Equal length `m`, `1 <= m <= N` | `LengthMismatch` |
| `work` | same as nodes | Length `2N` | `LengthMismatch` |

`beta[0]` has measure units and equals the total mass. Too many nodes give `OrderTooLarge`.

## Handle errors

Propagate errors with `?`, or display them and correct the named input. Use a fallback arm when matching the non-exhaustive `Error` enum.
`NoConvergence` reports a nonpositive or nonfinite residual norm, including breakdown when `m` exceeds the number of distinct support points.

## Accuracy

The [validation report](../validation-report.json) records `max_o_err` below for each routine, divided by its fixture bound.
The [spec](../../spec/stieltjes.yaml) fixtures are the Gauss rules with `n <= 20` and `m = n`; see also the [Lanczos spec](../../spec/lanczos.yaml).

| Routine | `f64` rows / maximum | `f32` rows / maximum |
|---|---|---|
| `stieltjes` | 1300 / 0.2194 | 1300 / 0.1777 |
| `lanczos` | 1300 / 0.8287 | 1300 / 0.6275 |

These are measured fixture results, not bounds for every accepted input.

## Pitfalls

Do not normalize `beta[0]` away: Golub–Welsch uses it as the total mass.
Asking for more pairs `m` than the measure has distinct support points can cause `NoConvergence`.
Both methods are cited from Gautschi (2004) and Gragg and Harrod (1984) with `read: none`; see the specs.

## Related

Feed the result to `gauss_from_recurrence` in [Gaussian quadrature](compute-gaussian-quadrature.md).
For classical families use [monic recurrence coefficients](compute-monic-recurrence-coefficients.md).
See [the function index](../../README.md#find-a-public-function) and [the guide index](index.md).
