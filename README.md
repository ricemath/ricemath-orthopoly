# ricemath-orthopoly

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#vb)

This library does two jobs with special families of curves called orthogonal polynomials. First, it gives you the values of those curves at any point. Second, it gives you short lists of points and factors, called Gauss rules, to find the area under a curve. Engineers, scientists and data analysts use it when they must integrate or fit a smooth curve and do not want to compute it at thousands of points. For example, suppose each computation of your curve takes a long time. A Gauss rule with 5 points lets you compute the curve only 5 times, multiply each result by its factor and add them. For a smooth curve, the sum is very close to the true area. The library works on small devices, makes no memory requests and gives the same result on every platform.

- It supports `no_std`.
- It does not allocate memory.
- The default build has no unsafe code.
- It supports `f32` and `f64`.
- All transcendental math uses `libm`. See [platform checks and limitations](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/platforms.md).

- **polynomial**: A sum of powers of a number, such as 1 + 2x + 3x squared.
- **order**: The highest power in a polynomial; also the position of a polynomial in its family.
- **orthogonal polynomials**: A family of polynomials that do not overlap in a special sense, one for each order.
- **family**: A set of polynomials with one rule, for example the Legendre family.
- **weight**: A function that says how much each point counts in an integral; also the factor in a Gauss rule.
- **derivative**: The slope of a curve at a point.
- **recurrence**: A rule that gives each polynomial from the two before it.
- **monic**: A form of a polynomial where the highest power has the factor 1.
- **quadrature**: The calculation of an area under a curve by a sum of a few values.
- **Gauss rule**: A list of nodes and weights that gives a very good area for few points.
- **node**: A point where you compute your function in a Gauss rule.
- **Clenshaw summation**: A fast, stable way to add a series of polynomials.
- **Golub–Welsch method**: A way to find a Gauss rule from the eigenvalues of a small matrix.
- **Stieltjes procedure**: A way to find recurrence coefficients for a list of weighted points.
- **Lanczos method**: A second way to find these coefficients, which keeps more digits.
- **discrete measure**: A finite list of points, each with a mass.
- **slice**: A list of numbers that the caller makes and gives to a function.
- **`f32` and `f64`**: Number types with about 7 and 16 digits.
- **`MAX_ORDER`**: The largest order that the library accepts: 1,048,576.
- **NaN**: A value that means 'not a number'.

## Install

```sh
cargo add ricemath-orthopoly
```

Or add this line below `[dependencies]` in `Cargo.toml`:

```toml
ricemath-orthopoly = "0.1"
```

For `no_std`, use `ricemath-orthopoly = { version = "0.1", default-features = false }`.

Requires Rust 1.85 or later (edition 2024). The crate supports `f32` and `f64`.
The host tests check `std` and `no_std` modes.
The platform checks include Linux, Windows, macOS, WebAssembly and embedded targets.
Available checks depend on the installed tools; this is not a claim that every platform was tested.
See the [platform checks and limitations](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/platforms.md) for the checks available on each target.
Import a function with `use ricemath_orthopoly::legendre_p;`.

## Quick start

This program evaluates a Legendre polynomial and its slope.
Then it integrates `x²` over `[-1, 1]` with a Gauss-Legendre rule.
All inputs and outputs are dimensionless (they have no physical unit).

```rust
use ricemath_orthopoly::{gauss_legendre, legendre_p_with_derivative};

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let (value, derivative) = legendre_p_with_derivative(2, 1.0_f64)?;
    assert_eq!((value, derivative), (1.0, 3.0));
    let mut nodes = [0.0_f64; 4];
    let mut weights = [0.0_f64; 4];
    gauss_legendre(&mut nodes, &mut weights)?;
    let integral: f64 = nodes.iter().zip(weights).map(|(x, w)| w * x * x).sum();
    assert!((integral - 2.0 / 3.0).abs() < 16.0 * f64::EPSILON);
    assert!(nodes.windows(2).all(|pair| pair.first() < pair.get(1)));
    println!("P_2(1) = {value}, slope = {derivative}");
    println!("Integral of x^2 over [-1, 1] = {integral:.15}");
    Ok(())
}
```

```text
P_2(1) = 1, slope = 3
Integral of x^2 over [-1, 1] = 0.666666666666667
```

This program shows an input error. Replace NaN with a finite point to correct it.

```rust
use ricemath_orthopoly::{legendre_p, Error};

fn main() -> Result<(), Error> {
    match legendre_p(2, f64::NAN) {
        Err(error) => println!("{error}"),
        Ok(value) => println!("{value}"),
    }
    Ok(())
}
```

```text
invalid input x: must be finite
```

- [Evaluate Legendre, Chebyshev, Hermite, Laguerre, Gegenbauer (ultraspherical) and Jacobi polynomials and derivatives](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/guide/evaluate-orthogonal-polynomials.md).
- [Calculate monic recurrence coefficients for classical families](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/guide/compute-monic-recurrence-coefficients.md).
- [Calculate Gaussian quadrature nodes and weights, including Radau and Lobatto rules](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/guide/compute-gaussian-quadrature.md).
- [Sum Chebyshev and Legendre series with Clenshaw summation](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/guide/sum-chebyshev-and-legendre-series.md).
- [Recover recurrence coefficients from a discrete measure with Stieltjes or Lanczos](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/guide/compute-discrete-measure-recurrence.md).

The [guide index](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/guide/index.md) has a "Which function do I need?" map.

## Functions

The table shows each free function that [the crate root](https://github.com/ricemath/ricemath-orthopoly/blob/main/src/lib.rs) exports.

- `x`, family parameters, polynomial values, derivatives with respect to `x`, nodes and classical weights are dimensionless.
- Orders, indices and slice lengths are counts.
- Series coefficients set the units of the series result.
- For an application measure, recurrence `alpha` has node units.
- For that measure, positive-index `beta` has squared node units.
- For that measure, `beta[0]` and quadrature weights have measure units.
- Classical normalized coordinates are dimensionless.
- Each function returns `Result<…, Error>`.
- Fill forms return `()` and write caller slices.

| Function | Returns or writes (units) | Main inputs (units) | Note |
|---|---|---|---|
| [`chebyshev_t`](#chebyshev_t) | T_n (dimensionless) | n (count), x (dimensionless) | Chebyshev first kind; forward recurrence. |
| [`chebyshev_t_all`](#chebyshev_t_all) | T_k in out (dimensionless) | x (dimensionless), out (slice) | Chebyshev first kind; orders 0 through out.len() − 1. |
| [`chebyshev_t_with_derivative`](#chebyshev_t_with_derivative) | T_n and d/dx (dimensionless) | n (count), x (dimensionless) | Chebyshev first kind; differentiated recurrence. |
| [`chebyshev_u`](#chebyshev_u) | U_n (dimensionless) | n (count), x (dimensionless) | Chebyshev second kind; forward recurrence. |
| [`chebyshev_u_all`](#chebyshev_u_all) | U_k in out (dimensionless) | x (dimensionless), out (slice) | Chebyshev second kind; orders 0 through out.len() − 1. |
| [`chebyshev_u_with_derivative`](#chebyshev_u_with_derivative) | U_n and d/dx (dimensionless) | n (count), x (dimensionless) | Chebyshev second kind; differentiated recurrence. |
| [`legendre_p`](#legendre_p) | P_n (dimensionless) | n (count), x (dimensionless) | Legendre; forward recurrence. |
| [`legendre_p_all`](#legendre_p_all) | P_k in out (dimensionless) | x (dimensionless), out (slice) | Legendre; orders 0 through out.len() − 1. |
| [`legendre_p_with_derivative`](#legendre_p_with_derivative) | P_n and d/dx (dimensionless) | n (count), x (dimensionless) | Legendre; differentiated recurrence. |
| [`lanczos`](#lanczos) | alpha, beta (recurrence units above) | nodes (node units), weights (measure units), outputs, work | Lanczos; m output pairs, work length 2N. |
| [`stieltjes`](#stieltjes) | alpha, beta (recurrence units above) | nodes (node units), weights (measure units), outputs, work | Discrete Stieltjes; m output pairs, work length 2N. |
| [`gauss_chebyshev_t`](#gauss_chebyshev_t) | nodes, weights (dimensionless) | equal output slices; n = nodes.len() | Weight (1−x²)^(−1/2) on [−1, 1]; closed form. |
| [`gauss_chebyshev_u`](#gauss_chebyshev_u) | nodes, weights (dimensionless) | equal output slices; n = nodes.len() | Weight (1−x²)^(1/2) on [−1, 1]; closed form. |
| [`gauss_gegenbauer`](#gauss_gegenbauer) | nodes, weights (dimensionless) | lambda (dimensionless), equal nodes/weights/work | Weight (1−x²)^(lambda−1/2) on [−1, 1]; Golub–Welsch. |
| [`gauss_gen_laguerre`](#gauss_gen_laguerre) | nodes, weights (dimensionless) | alpha (dimensionless), equal nodes/weights/work | Weight x^alpha exp(−x) on [0, ∞); Golub–Welsch. |
| [`gauss_hermite`](#gauss_hermite) | nodes, weights (dimensionless) | nodes, weights, work (equal slices) | Weight exp(−x²) on the real line; Golub–Welsch. |
| [`gauss_hermite_e`](#gauss_hermite_e) | nodes, weights (dimensionless) | nodes, weights, work (equal slices) | Weight exp(−x²/2) on the real line; Golub–Welsch. |
| [`gauss_jacobi`](#gauss_jacobi) | nodes, weights (dimensionless) | alpha, beta (dimensionless), equal nodes/weights/work | Weight (1−x)^alpha (1+x)^beta on [−1, 1]; Golub–Welsch. |
| [`gauss_laguerre`](#gauss_laguerre) | nodes, weights (dimensionless) | nodes, weights, work (equal slices) | Weight exp(−x) on [0, ∞); Golub–Welsch. |
| [`gauss_legendre`](#gauss_legendre) | nodes, weights (dimensionless) | equal output slices; n = nodes.len() | Weight 1 on [−1, 1]; Newton iteration. |
| [`gauss_lobatto_legendre`](#gauss_lobatto_legendre) | nodes, weights (dimensionless) | equal output slices; n ≥ 2 (count) | Weight 1 on [−1, 1]; includes both endpoints. |
| [`gauss_radau_legendre`](#gauss_radau_legendre) | nodes, weights (dimensionless) | equal output slices; n ≥ 1 (count) | Weight 1 on [−1, 1]; includes left endpoint −1. |
| [`gegenbauer_c`](#gegenbauer_c) | C_n^(lambda) (dimensionless) | n (count), lambda, x (dimensionless) | Gegenbauer / ultraspherical; forward recurrence. |
| [`gegenbauer_c_all`](#gegenbauer_c_all) | C_k^(lambda) in out (dimensionless) | lambda, x (dimensionless), out (slice) | Gegenbauer / ultraspherical; orders 0 through out.len() − 1. |
| [`gegenbauer_c_with_derivative`](#gegenbauer_c_with_derivative) | C_n^(lambda) and d/dx (dimensionless) | n (count), lambda, x (dimensionless) | Gegenbauer / ultraspherical; differentiated recurrence. |
| [`gauss_from_recurrence`](#gauss_from_recurrence) | nodes (node units), weights (measure units) | alpha, beta (recurrence units), equal nodes/weights/work | All slices length n; Golub–Welsch with implicit QL and refinement. |
| [`hermite_h`](#hermite_h) | H_n (dimensionless) | n (count), x (dimensionless) | Physicists’ Hermite; forward recurrence. |
| [`hermite_h_all`](#hermite_h_all) | H_k in out (dimensionless) | x (dimensionless), out (slice) | Physicists’ Hermite; orders 0 through out.len() − 1. |
| [`hermite_h_with_derivative`](#hermite_h_with_derivative) | H_n and d/dx (dimensionless) | n (count), x (dimensionless) | Physicists’ Hermite; differentiated recurrence. |
| [`hermite_he`](#hermite_he) | He_n (dimensionless) | n (count), x (dimensionless) | Probabilists’ Hermite; forward recurrence. |
| [`hermite_he_all`](#hermite_he_all) | He_k in out (dimensionless) | x (dimensionless), out (slice) | Probabilists’ Hermite; orders 0 through out.len() − 1. |
| [`hermite_he_with_derivative`](#hermite_he_with_derivative) | He_n and d/dx (dimensionless) | n (count), x (dimensionless) | Probabilists’ Hermite; differentiated recurrence. |
| [`jacobi_p`](#jacobi_p) | P_n^(alpha,beta) (dimensionless) | n (count), alpha, beta, x (dimensionless) | Jacobi; forward recurrence. |
| [`jacobi_p_all`](#jacobi_p_all) | P_k^(alpha,beta) in out (dimensionless) | alpha, beta, x (dimensionless), out (slice) | Jacobi; orders 0 through out.len() − 1. |
| [`jacobi_p_with_derivative`](#jacobi_p_with_derivative) | P_n^(alpha,beta) and d/dx (dimensionless) | n (count), alpha, beta, x (dimensionless) | Jacobi; differentiated recurrence. |
| [`gen_laguerre_l`](#gen_laguerre_l) | L_n^(alpha) (dimensionless) | n (count), alpha, x (dimensionless) | Generalized Laguerre; forward recurrence. |
| [`gen_laguerre_l_all`](#gen_laguerre_l_all) | L_k^(alpha) in out (dimensionless) | alpha, x (dimensionless), out (slice) | Generalized Laguerre; orders 0 through out.len() − 1. |
| [`gen_laguerre_l_with_derivative`](#gen_laguerre_l_with_derivative) | L_n^(alpha) and d/dx (dimensionless) | n (count), alpha, x (dimensionless) | Generalized Laguerre; differentiated recurrence. |
| [`laguerre_l`](#laguerre_l) | L_n (dimensionless) | n (count), x (dimensionless) | Laguerre; forward recurrence. |
| [`laguerre_l_all`](#laguerre_l_all) | L_k in out (dimensionless) | x (dimensionless), out (slice) | Laguerre; orders 0 through out.len() − 1. |
| [`laguerre_l_with_derivative`](#laguerre_l_with_derivative) | L_n and d/dx (dimensionless) | n (count), x (dimensionless) | Laguerre; differentiated recurrence. |
| [`recurrence_coefficients`](#recurrence_coefficients) | (alpha_k, beta_k) (recurrence units above) | Family, k (count) | Monic convention; beta_0 is weight integral. |
| [`recurrence_table`](#recurrence_table) | alpha, beta (recurrence units above) | Family, equal output slices | Indices 0 through len − 1. |
| [`chebyshev_series`](#chebyshev_series) | sum c_k T_k(x) (coefficient units) | finite coeffs (result units), x (dimensionless) | Clenshaw summation; c_0 is not halved. |
| [`legendre_series`](#legendre_series) | sum c_k P_k(x) (coefficient units) | finite coeffs (result units), x (dimensionless) | Clenshaw summation. |

Family methods: [`Family::check`](#familycheck), [`Family::support`](#familysupport),
and [`Family::is_symmetric`](#familyis_symmetric).

Use `T = f32` or `T = f64` in every signature below.
`Float` is the sealed trait that permits only these two types.
The **Call** blocks show signatures; the **Example** blocks are complete programs.

### legendre_p

**In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

**Call:**

```text
pub fn legendre_p<T: Float>(n: usize, x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Polynomial order | 0 through `MAX_ORDER` |
| `x` | `T` | dimensionless | Point for the value | Any finite value |

**Result:** `Result<T, Error>`. The value, as a number of the same type as `x` (`f32` or `f64`). Units: dimensionless. Slopes are with respect to dimensionless `x`.

`Error` is a non-exhaustive enum. Each variant gives details:

| Variant | Fields and their types | Meaning |
|---|---|---|
| `InvalidInput` | `name: &'static str`, `reason: &'static str` | Input name and cause |
| `OrderTooLarge` | `name: &'static str`, `value: usize`, `max: usize` | Input, given count and upper limit |
| `LengthMismatch` | `name: &'static str`, `expected: usize`, `found: usize` | Slice, required length and given length |
| `EmptySlice` | `name: &'static str` | Empty slice name |
| `NoConvergence` | `reason: &'static str` | Cause of the numerical failure |

All fields have no physical unit. See [Errors](#errors) for recovery advice.

**Errors:**

- `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::legendre_p;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let result = legendre_p(3, 0.5_f64)?;
    println!("{result:?}");
    Ok(())
}
```

```text
-0.4375
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### legendre_p_with_derivative

**In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Call:**

```text
pub fn legendre_p_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Polynomial order | 0 through `MAX_ORDER` |
| `x` | `T` | dimensionless | Point for the value | Any finite value |

**Result:** `Result<(T, T), Error>`. A pair: the value and the slope, both of the same type as `x`. Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::legendre_p_with_derivative;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let result = legendre_p_with_derivative(3, 0.5_f64)?;
    println!("{result:?}");
    Ok(())
}
```

```text
(-0.4375, 0.3750000000000001)
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### legendre_p_all

**In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Call:**

```text
pub fn legendre_p_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | dimensionless | Point for the value | Any finite value |
| `out` | `&mut [T]` | dimensionless | Receives orders 0 through `out.len() - 1` | 1 through `MAX_ORDER + 1` entries |

**Result:** `Result<(), Error>`. Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged. Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::EmptySlice`: `out` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::legendre_p_all;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut out = [0.0_f64; 4];
    legendre_p_all(0.5_f64, &mut out)?;
    println!("out = {out:?}");
    Ok(())
}
```

```text
out = [1.0, 0.5, -0.125, -0.4375]
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### chebyshev_t

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

**Call:**

```text
pub fn chebyshev_t<T: Float>(n: usize, x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Polynomial order | 0 through `MAX_ORDER` |
| `x` | `T` | dimensionless | Point for the value | Any finite value |

**Result:** `Result<T, Error>`. The value, as a number of the same type as `x` (`f32` or `f64`). Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::chebyshev_t;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let result = chebyshev_t(3, 0.5_f64)?;
    println!("{result:?}");
    Ok(())
}
```

```text
-1.0
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### chebyshev_t_with_derivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Call:**

```text
pub fn chebyshev_t_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Polynomial order | 0 through `MAX_ORDER` |
| `x` | `T` | dimensionless | Point for the value | Any finite value |

**Result:** `Result<(T, T), Error>`. A pair: the value and the slope, both of the same type as `x`. Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::chebyshev_t_with_derivative;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let result = chebyshev_t_with_derivative(3, 0.5_f64)?;
    println!("{result:?}");
    Ok(())
}
```

```text
(-1.0, 0.0)
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### chebyshev_t_all

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Call:**

```text
pub fn chebyshev_t_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | dimensionless | Point for the value | Any finite value |
| `out` | `&mut [T]` | dimensionless | Receives orders 0 through `out.len() - 1` | 1 through `MAX_ORDER + 1` entries |

**Result:** `Result<(), Error>`. Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged. Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::EmptySlice`: `out` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::chebyshev_t_all;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut out = [0.0_f64; 4];
    chebyshev_t_all(0.5_f64, &mut out)?;
    println!("out = {out:?}");
    Ok(())
}
```

```text
out = [1.0, 0.5, -0.5, -1.0]
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### chebyshev_u

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

**Call:**

```text
pub fn chebyshev_u<T: Float>(n: usize, x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Polynomial order | 0 through `MAX_ORDER` |
| `x` | `T` | dimensionless | Point for the value | Any finite value |

**Result:** `Result<T, Error>`. The value, as a number of the same type as `x` (`f32` or `f64`). Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::chebyshev_u;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let result = chebyshev_u(3, 0.5_f64)?;
    println!("{result:?}");
    Ok(())
}
```

```text
-1.0
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### chebyshev_u_with_derivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Call:**

```text
pub fn chebyshev_u_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Polynomial order | 0 through `MAX_ORDER` |
| `x` | `T` | dimensionless | Point for the value | Any finite value |

**Result:** `Result<(T, T), Error>`. A pair: the value and the slope, both of the same type as `x`. Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::chebyshev_u_with_derivative;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let result = chebyshev_u_with_derivative(3, 0.5_f64)?;
    println!("{result:?}");
    Ok(())
}
```

```text
(-1.0, 2.0)
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### chebyshev_u_all

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Call:**

```text
pub fn chebyshev_u_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | dimensionless | Point for the value | Any finite value |
| `out` | `&mut [T]` | dimensionless | Receives orders 0 through `out.len() - 1` | 1 through `MAX_ORDER + 1` entries |

**Result:** `Result<(), Error>`. Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged. Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::EmptySlice`: `out` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::chebyshev_u_all;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut out = [0.0_f64; 4];
    chebyshev_u_all(0.5_f64, &mut out)?;
    println!("out = {out:?}");
    Ok(())
}
```

```text
out = [1.0, 1.0, 0.0, -1.0]
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### hermite_h

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

**Call:**

```text
pub fn hermite_h<T: Float>(n: usize, x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Polynomial order | 0 through `MAX_ORDER` |
| `x` | `T` | dimensionless | Point for the value | Any finite value |

**Result:** `Result<T, Error>`. The value, as a number of the same type as `x` (`f32` or `f64`). Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::hermite_h;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let result = hermite_h(3, 0.5_f64)?;
    println!("{result:?}");
    Ok(())
}
```

```text
-5.0
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### hermite_h_with_derivative

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Call:**

```text
pub fn hermite_h_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Polynomial order | 0 through `MAX_ORDER` |
| `x` | `T` | dimensionless | Point for the value | Any finite value |

**Result:** `Result<(T, T), Error>`. A pair: the value and the slope, both of the same type as `x`. Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::hermite_h_with_derivative;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let result = hermite_h_with_derivative(3, 0.5_f64)?;
    println!("{result:?}");
    Ok(())
}
```

```text
(-5.0, -6.0)
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### hermite_h_all

**In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Call:**

```text
pub fn hermite_h_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | dimensionless | Point for the value | Any finite value |
| `out` | `&mut [T]` | dimensionless | Receives orders 0 through `out.len() - 1` | 1 through `MAX_ORDER + 1` entries |

**Result:** `Result<(), Error>`. Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged. Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::EmptySlice`: `out` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::hermite_h_all;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut out = [0.0_f64; 4];
    hermite_h_all(0.5_f64, &mut out)?;
    println!("out = {out:?}");
    Ok(())
}
```

```text
out = [1.0, 1.0, -1.0, -5.0]
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### hermite_he

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

**Call:**

```text
pub fn hermite_he<T: Float>(n: usize, x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Polynomial order | 0 through `MAX_ORDER` |
| `x` | `T` | dimensionless | Point for the value | Any finite value |

**Result:** `Result<T, Error>`. The value, as a number of the same type as `x` (`f32` or `f64`). Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::hermite_he;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let result = hermite_he(3, 0.5_f64)?;
    println!("{result:?}");
    Ok(())
}
```

```text
-1.375
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### hermite_he_with_derivative

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Call:**

```text
pub fn hermite_he_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Polynomial order | 0 through `MAX_ORDER` |
| `x` | `T` | dimensionless | Point for the value | Any finite value |

**Result:** `Result<(T, T), Error>`. A pair: the value and the slope, both of the same type as `x`. Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::hermite_he_with_derivative;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let result = hermite_he_with_derivative(3, 0.5_f64)?;
    println!("{result:?}");
    Ok(())
}
```

```text
(-1.375, -2.25)
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### hermite_he_all

**In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Call:**

```text
pub fn hermite_he_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | dimensionless | Point for the value | Any finite value |
| `out` | `&mut [T]` | dimensionless | Receives orders 0 through `out.len() - 1` | 1 through `MAX_ORDER + 1` entries |

**Result:** `Result<(), Error>`. Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged. Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::EmptySlice`: `out` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::hermite_he_all;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut out = [0.0_f64; 4];
    hermite_he_all(0.5_f64, &mut out)?;
    println!("out = {out:?}");
    Ok(())
}
```

```text
out = [1.0, 0.5, -0.75, -1.375]
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### laguerre_l

**In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

**Call:**

```text
pub fn laguerre_l<T: Float>(n: usize, x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Polynomial order | 0 through `MAX_ORDER` |
| `x` | `T` | dimensionless | Point for the value | Any finite value |

**Result:** `Result<T, Error>`. The value, as a number of the same type as `x` (`f32` or `f64`). Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::laguerre_l;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let result = laguerre_l(3, 0.5_f64)?;
    println!("{result:?}");
    Ok(())
}
```

```text
-0.14583333333333331
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### laguerre_l_with_derivative

**In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Call:**

```text
pub fn laguerre_l_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Polynomial order | 0 through `MAX_ORDER` |
| `x` | `T` | dimensionless | Point for the value | Any finite value |

**Result:** `Result<(T, T), Error>`. A pair: the value and the slope, both of the same type as `x`. Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::laguerre_l_with_derivative;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let result = laguerre_l_with_derivative(3, 0.5_f64)?;
    println!("{result:?}");
    Ok(())
}
```

```text
(-0.14583333333333331, -1.625)
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### laguerre_l_all

**In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Call:**

```text
pub fn laguerre_l_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | dimensionless | Point for the value | Any finite value |
| `out` | `&mut [T]` | dimensionless | Receives orders 0 through `out.len() - 1` | 1 through `MAX_ORDER + 1` entries |

**Result:** `Result<(), Error>`. Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged. Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::EmptySlice`: `out` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::laguerre_l_all;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut out = [0.0_f64; 4];
    laguerre_l_all(0.5_f64, &mut out)?;
    println!("out = {out:?}");
    Ok(())
}
```

```text
out = [1.0, 0.5, 0.125, -0.14583333333333331]
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### gen_laguerre_l

**In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

**Call:**

```text
pub fn gen_laguerre_l<T: Float>(n: usize, alpha: T, x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Polynomial order | 0 through `MAX_ORDER` |
| `alpha` | `T` | dimensionless | Shape parameter | Finite; greater than -1 |
| `x` | `T` | dimensionless | Point for the value | Any finite value |

**Result:** `Result<T, Error>`. The value, as a number of the same type as `x` (`f32` or `f64`). Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `alpha` is NaN, infinite or outside its allowed range. Use finite inputs within the input limits above.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::gen_laguerre_l;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let result = gen_laguerre_l(3, 0.5_f64, 0.5_f64)?;
    println!("{result:?}");
    Ok(())
}
```

```text
0.41666666666666663
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### gen_laguerre_l_with_derivative

**In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Call:**

```text
pub fn gen_laguerre_l_with_derivative<T: Float>(n: usize, alpha: T, x: T) -> Result<(T, T), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Polynomial order | 0 through `MAX_ORDER` |
| `alpha` | `T` | dimensionless | Shape parameter | Finite; greater than -1 |
| `x` | `T` | dimensionless | Point for the value | Any finite value |

**Result:** `Result<(T, T), Error>`. A pair: the value and the slope, both of the same type as `x`. Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `alpha` is NaN, infinite or outside its allowed range. Use finite inputs within the input limits above.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::gen_laguerre_l_with_derivative;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let result = gen_laguerre_l_with_derivative(3, 0.5_f64, 0.5_f64)?;
    println!("{result:?}");
    Ok(())
}
```

```text
(0.41666666666666663, -2.7499999999999996)
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### gen_laguerre_l_all

**In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Call:**

```text
pub fn gen_laguerre_l_all<T: Float>(alpha: T, x: T, out: &mut [T]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `T` | dimensionless | Shape parameter | Finite; greater than -1 |
| `x` | `T` | dimensionless | Point for the value | Any finite value |
| `out` | `&mut [T]` | dimensionless | Receives orders 0 through `out.len() - 1` | 1 through `MAX_ORDER + 1` entries |

**Result:** `Result<(), Error>`. Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged. Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::EmptySlice`: `out` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `alpha` is NaN, infinite or outside its allowed range. Use finite inputs within the input limits above.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::gen_laguerre_l_all;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut out = [0.0_f64; 4];
    gen_laguerre_l_all(0.5_f64, 0.5_f64, &mut out)?;
    println!("out = {out:?}");
    Ok(())
}
```

```text
out = [1.0, 1.0, 0.75, 0.41666666666666663]
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### gegenbauer_c

**In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

**Call:**

```text
pub fn gegenbauer_c<T: Float>(n: usize, lambda: T, x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Polynomial order | 0 through `MAX_ORDER` |
| `lambda` | `T` | dimensionless | Shape parameter | Finite; greater than -1/2 and not zero |
| `x` | `T` | dimensionless | Point for the value | Any finite value |

**Result:** `Result<T, Error>`. The value, as a number of the same type as `x` (`f32` or `f64`). Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `lambda` is NaN, infinite or outside its allowed range. Use finite inputs within the input limits above.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::gegenbauer_c;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let result = gegenbauer_c(3, 0.5_f64, 0.5_f64)?;
    println!("{result:?}");
    Ok(())
}
```

```text
-0.4375
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### gegenbauer_c_with_derivative

**In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Call:**

```text
pub fn gegenbauer_c_with_derivative<T: Float>(n: usize, lambda: T, x: T) -> Result<(T, T), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Polynomial order | 0 through `MAX_ORDER` |
| `lambda` | `T` | dimensionless | Shape parameter | Finite; greater than -1/2 and not zero |
| `x` | `T` | dimensionless | Point for the value | Any finite value |

**Result:** `Result<(T, T), Error>`. A pair: the value and the slope, both of the same type as `x`. Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `lambda` is NaN, infinite or outside its allowed range. Use finite inputs within the input limits above.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::gegenbauer_c_with_derivative;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let result = gegenbauer_c_with_derivative(3, 0.5_f64, 0.5_f64)?;
    println!("{result:?}");
    Ok(())
}
```

```text
(-0.4375, 0.3750000000000001)
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### gegenbauer_c_all

**In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Call:**

```text
pub fn gegenbauer_c_all<T: Float>(lambda: T, x: T, out: &mut [T]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | `T` | dimensionless | Shape parameter | Finite; greater than -1/2 and not zero |
| `x` | `T` | dimensionless | Point for the value | Any finite value |
| `out` | `&mut [T]` | dimensionless | Receives orders 0 through `out.len() - 1` | 1 through `MAX_ORDER + 1` entries |

**Result:** `Result<(), Error>`. Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged. Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::EmptySlice`: `out` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `lambda` is NaN, infinite or outside its allowed range. Use finite inputs within the input limits above.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::gegenbauer_c_all;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut out = [0.0_f64; 4];
    gegenbauer_c_all(0.5_f64, 0.5_f64, &mut out)?;
    println!("out = {out:?}");
    Ok(())
}
```

```text
out = [1.0, 0.5, -0.125, -0.4375]
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### jacobi_p

**In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

**Call:**

```text
pub fn jacobi_p<T: Float>(n: usize, alpha: T, beta: T, x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Polynomial order | 0 through `MAX_ORDER` |
| `alpha` | `T` | dimensionless | Shape parameter | Finite; greater than -1 |
| `beta` | `T` | dimensionless | Shape parameter | Finite; greater than -1 |
| `x` | `T` | dimensionless | Point for the value | Any finite value |

**Result:** `Result<T, Error>`. The value, as a number of the same type as `x` (`f32` or `f64`). Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `alpha` is NaN, infinite or outside its allowed range. Use finite inputs within the input limits above.
- `Error::InvalidInput`: `beta` is NaN, infinite or outside its allowed range. Use finite inputs within the input limits above.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::jacobi_p;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let result = jacobi_p(3, 0.5_f64, 0.5_f64, 0.5_f64)?;
    println!("{result:?}");
    Ok(())
}
```

```text
-0.546875
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### jacobi_p_with_derivative

**In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Call:**

```text
pub fn jacobi_p_with_derivative<T: Float>(
    n: usize,
    alpha: T,
    beta: T,
    x: T,
) -> Result<(T, T), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `usize` | count | Polynomial order | 0 through `MAX_ORDER` |
| `alpha` | `T` | dimensionless | Shape parameter | Finite; greater than -1 |
| `beta` | `T` | dimensionless | Shape parameter | Finite; greater than -1 |
| `x` | `T` | dimensionless | Point for the value | Any finite value |

**Result:** `Result<(T, T), Error>`. A pair: the value and the slope, both of the same type as `x`. Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `alpha` is NaN, infinite or outside its allowed range. Use finite inputs within the input limits above.
- `Error::InvalidInput`: `beta` is NaN, infinite or outside its allowed range. Use finite inputs within the input limits above.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::jacobi_p_with_derivative;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let result = jacobi_p_with_derivative(3, 0.5_f64, 0.5_f64, 0.5_f64)?;
    println!("{result:?}");
    Ok(())
}
```

```text
(-0.546875, 1.09375)
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### jacobi_p_all

**In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Call:**

```text
pub fn jacobi_p_all<T: Float>(alpha: T, beta: T, x: T, out: &mut [T]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `T` | dimensionless | Shape parameter | Finite; greater than -1 |
| `beta` | `T` | dimensionless | Shape parameter | Finite; greater than -1 |
| `x` | `T` | dimensionless | Point for the value | Any finite value |
| `out` | `&mut [T]` | dimensionless | Receives orders 0 through `out.len() - 1` | 1 through `MAX_ORDER + 1` entries |

**Result:** `Result<(), Error>`. Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged. Units: dimensionless. Slopes are with respect to dimensionless `x`.

**Errors:**

- `Error::EmptySlice`: `out` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: `alpha` is NaN, infinite or outside its allowed range. Use finite inputs within the input limits above.
- `Error::InvalidInput`: `beta` is NaN, infinite or outside its allowed range. Use finite inputs within the input limits above.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::jacobi_p_all;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut out = [0.0_f64; 4];
    jacobi_p_all(0.5_f64, 0.5_f64, 0.5_f64, &mut out)?;
    println!("out = {out:?}");
    Ok(())
}
```

```text
out = [1.0, 0.75, 0.0, -0.546875]
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### recurrence_coefficients

**In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

**Call:**

```text
pub fn recurrence_coefficients<T: Float>(family: Family<T>, k: usize) -> Result<(T, T), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | `Family<T>` | dimensionless | Classical family (variants below) | Finite shape parameters in the ranges below |
| `k` | `usize` | count | Coefficient index | 0 through `MAX_ORDER` |

**Result:** `Result<(T, T), Error>`: `Ok((alpha_k, beta_k))`, dimensionless monic coefficients. The convention is `x p_k = p_{k+1} + alpha_k p_k + beta_k p_{k-1}`. `beta_0` is the integral of the weight. Symmetric families have exact zero `alpha_k`.

`Family<T>` is a non-exhaustive enum (more variants can be added).
Its fields are dimensionless shape parameters.

| Variant and fields | Weight | Interval | Limits |
|---|---|---|---|
| `Legendre` | 1 | [-1, 1] | No fields |
| `ChebyshevT` | (1-x²)^(-1/2) | [-1, 1] | No fields |
| `ChebyshevU` | (1-x²)^(1/2) | [-1, 1] | No fields |
| `HermiteH` | exp(-x²) | Real line | No fields |
| `HermiteHe` | exp(-x²/2) | Real line | No fields |
| `Laguerre { alpha: T }` | x^alpha exp(-x) | [0, infinity) | Finite alpha > -1 |
| `Gegenbauer { lambda: T }` | (1-x²)^(lambda-1/2) | [-1, 1] | Finite lambda > -1/2; lambda != 0 |
| `Jacobi { alpha: T, beta: T }` | (1-x)^alpha (1+x)^beta | [-1, 1] | Finite alpha > -1; finite beta > -1 |

`family.check()` checks these limits and returns `Result<(), Error>`.
`family.support()` returns the interval ends as `(T, T)` without checking parameters.
`family.is_symmetric()` returns a `bool` for an even weight (equal at x and -x).
Jacobi uses exact `alpha == beta`; Laguerre is not symmetric.

**Errors:**

- `Error::OrderTooLarge`: `k` is above `MAX_ORDER`. Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: A shape parameter of `family` is NaN, infinite or outside its allowed range. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::recurrence_coefficients;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let result = recurrence_coefficients(ricemath_orthopoly::Family::<f64>::Legendre, 2)?;
    println!("{result:?}");
    Ok(())
}
```

```text
(0.0, 0.26666666666666666)
```

**Method:** It uses closed formulas for each family.

### recurrence_table

**In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

**Call:**

```text
pub fn recurrence_table<T: Float>(
    family: Family<T>,
    alpha: &mut [T],
    beta: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | `Family<T>` | dimensionless | Classical family (variants below) | Finite shape parameters in the ranges below |
| `alpha` | `&mut [T]` | dimensionless | Receives monic recurrence coefficients | 1 through `MAX_ORDER + 1` entries; alpha and beta lengths equal |
| `beta` | `&mut [T]` | dimensionless | Receives monic recurrence coefficients; entry 0 of beta is total mass | 1 through `MAX_ORDER + 1` entries; alpha and beta lengths equal |

**Result:** `Result<(), Error>`: `Ok(())` after writing dimensionless `alpha[k]` and `beta[k]`. The convention is `x p_k = p_{k+1} + alpha_k p_k + beta_k p_{k-1}`. `beta_0` is the integral of the weight. Symmetric families have exact zero `alpha_k`.

**Errors:**

- `Error::EmptySlice`: `alpha` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `alpha` has more than 1,048,577 entries. Reduce the order or slice length to the input limit.
- `Error::LengthMismatch`: `beta` and `alpha` have different lengths. Set the lengths to the input rules above.
- `Error::InvalidInput`: A shape parameter of `family` is NaN, infinite or outside its allowed range. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::recurrence_table;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut alpha = [0.0_f64; 2];
    let mut beta = [0.0_f64; 2];
    recurrence_table(ricemath_orthopoly::Family::<f64>::Legendre, &mut alpha, &mut beta)?;
    println!("alpha = {alpha:?}, beta = {beta:?}");
    Ok(())
}
```

```text
alpha = [0.0, 0.0], beta = [2.0, 0.3333333333333333]
```

**Method:** It uses closed formulas for each family.

### gauss_legendre

**In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

**Call:**

```text
pub fn gauss_legendre<T: Float>(nodes: &mut [T], weights: &mut [T]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `&mut [T]` | dimensionless | Receives nodes in rising order | 1 through `MAX_ORDER` entries |
| `weights` | `&mut [T]` | dimensionless | Receives quadrature weights | same length as `nodes` |

**Result:** `Result<(), Error>`: `Ok(())` after writing sorted `nodes` and positive `weights`, both dimensionless.

**Errors:**

- `Error::EmptySlice`: `nodes` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. Reduce the order or slice length to the input limit.
- `Error::LengthMismatch`: `weights` has a different length than `nodes`. Set the lengths to the input rules above.
- `Error::NoConvergence`: The method does not converge. Use f64, reduce the order, or rescale the data; use enough distinct points for a discrete measure.

**Example:**

```rust
use ricemath_orthopoly::gauss_legendre;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut nodes = [0.0_f64; 2];
    let mut weights = [0.0_f64; 2];
    gauss_legendre(&mut nodes, &mut weights)?;
    println!("nodes = {nodes:?}, weights = {weights:?}");
    Ok(())
}
```

```text
nodes = [-0.5773502691896257, 0.5773502691896257], weights = [1.0, 1.0]
```

**Method:** It refines each node with Newton steps on the Legendre polynomial.

### gauss_chebyshev_t

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

**Call:**

```text
pub fn gauss_chebyshev_t<T: Float>(nodes: &mut [T], weights: &mut [T]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `&mut [T]` | dimensionless | Receives nodes in rising order | 1 through `MAX_ORDER` entries |
| `weights` | `&mut [T]` | dimensionless | Receives quadrature weights | same length as `nodes` |

**Result:** `Result<(), Error>`: `Ok(())` after writing sorted `nodes` and positive `weights`, both dimensionless.

**Errors:**

- `Error::EmptySlice`: `nodes` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. Reduce the order or slice length to the input limit.
- `Error::LengthMismatch`: `weights` has a different length than `nodes`. Set the lengths to the input rules above.

**Example:**

```rust
use ricemath_orthopoly::gauss_chebyshev_t;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut nodes = [0.0_f64; 2];
    let mut weights = [0.0_f64; 2];
    gauss_chebyshev_t(&mut nodes, &mut weights)?;
    println!("nodes = {nodes:?}, weights = {weights:?}");
    Ok(())
}
```

```text
nodes = [-0.7071067811865476, 0.7071067811865476], weights = [1.5707963267948966, 1.5707963267948966]
```

**Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### gauss_chebyshev_u

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

**Call:**

```text
pub fn gauss_chebyshev_u<T: Float>(nodes: &mut [T], weights: &mut [T]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `&mut [T]` | dimensionless | Receives nodes in rising order | 1 through `MAX_ORDER` entries |
| `weights` | `&mut [T]` | dimensionless | Receives quadrature weights | same length as `nodes` |

**Result:** `Result<(), Error>`: `Ok(())` after writing sorted `nodes` and positive `weights`, both dimensionless.

**Errors:**

- `Error::EmptySlice`: `nodes` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. Reduce the order or slice length to the input limit.
- `Error::LengthMismatch`: `weights` has a different length than `nodes`. Set the lengths to the input rules above.

**Example:**

```rust
use ricemath_orthopoly::gauss_chebyshev_u;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut nodes = [0.0_f64; 2];
    let mut weights = [0.0_f64; 2];
    gauss_chebyshev_u(&mut nodes, &mut weights)?;
    println!("nodes = {nodes:?}, weights = {weights:?}");
    Ok(())
}
```

```text
nodes = [-0.5000000000000001, 0.5000000000000001], weights = [0.7853981633974482, 0.7853981633974482]
```

**Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### gauss_lobatto_legendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

**Call:**

```text
pub fn gauss_lobatto_legendre<T: Float>(nodes: &mut [T], weights: &mut [T]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `&mut [T]` | dimensionless | Receives nodes in rising order | 2 through `MAX_ORDER` entries |
| `weights` | `&mut [T]` | dimensionless | Receives quadrature weights | same length as `nodes` |

**Result:** `Result<(), Error>`: `Ok(())` after writing sorted `nodes` and positive `weights`, both dimensionless.

**Errors:**

- `Error::EmptySlice`: `nodes` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. Reduce the order or slice length to the input limit.
- `Error::LengthMismatch`: `weights` has a different length than `nodes`. Set the lengths to the input rules above.
- `Error::InvalidInput`: `nodes` has exactly 1 entry. Supply at least two nodes.
- `Error::NoConvergence`: The Newton steps do not converge in 64 steps. Then the outputs may be partly written. Use f64, reduce the order, or rescale the data; use enough distinct points for a discrete measure.

**Example:**

```rust
use ricemath_orthopoly::gauss_lobatto_legendre;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut nodes = [0.0_f64; 2];
    let mut weights = [0.0_f64; 2];
    gauss_lobatto_legendre(&mut nodes, &mut weights)?;
    println!("nodes = {nodes:?}, weights = {weights:?}");
    Ok(())
}
```

```text
nodes = [-1.0, 1.0], weights = [1.0, 1.0]
```

**Method:** It finds the inner nodes with Newton steps on the slope of a Legendre polynomial.

### gauss_radau_legendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

**Call:**

```text
pub fn gauss_radau_legendre<T: Float>(nodes: &mut [T], weights: &mut [T]) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `&mut [T]` | dimensionless | Receives nodes in rising order | 1 through `MAX_ORDER` entries |
| `weights` | `&mut [T]` | dimensionless | Receives quadrature weights | same length as `nodes` |

**Result:** `Result<(), Error>`: `Ok(())` after writing sorted `nodes` and positive `weights`, both dimensionless.

**Errors:**

- `Error::EmptySlice`: `nodes` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. Reduce the order or slice length to the input limit.
- `Error::LengthMismatch`: `weights` has a different length than `nodes`. Set the lengths to the input rules above.
- `Error::NoConvergence`: The Newton steps do not converge in 64 steps. Then the outputs may be partly written. Use f64, reduce the order, or rescale the data; use enough distinct points for a discrete measure.

**Example:**

```rust
use ricemath_orthopoly::gauss_radau_legendre;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut nodes = [0.0_f64; 2];
    let mut weights = [0.0_f64; 2];
    gauss_radau_legendre(&mut nodes, &mut weights)?;
    println!("nodes = {nodes:?}, weights = {weights:?}");
    Ok(())
}
```

```text
nodes = [-1.0, 0.33333333333333337], weights = [0.5, 1.4999999999999996]
```

**Method:** It finds the other nodes with Newton steps on a mix of two Legendre polynomials.

### gauss_hermite

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

**Call:**

```text
pub fn gauss_hermite<T: Float>(
    nodes: &mut [T],
    weights: &mut [T],
    work: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `&mut [T]` | dimensionless | Receives nodes in rising order | 1 through `MAX_ORDER` entries |
| `weights` | `&mut [T]` | dimensionless | Receives quadrature weights | same length as `nodes` |
| `work` | `&mut [T]` | scratch space | Temporary storage; overwritten | Same length as `nodes` |

**Result:** `Result<(), Error>`: `Ok(())` after writing sorted `nodes` and positive `weights`, both dimensionless.

**Errors:**

- `Error::EmptySlice`: `nodes` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. Reduce the order or slice length to the input limit.
- `Error::LengthMismatch`: `weights` or `work` has a different length than `nodes`. Set the lengths to the input rules above.
- `Error::NoConvergence`: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Use f64, reduce the order, or rescale the data; use enough distinct points for a discrete measure.

**Example:**

```rust
use ricemath_orthopoly::gauss_hermite;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut nodes = [0.0_f64; 2];
    let mut weights = [0.0_f64; 2];
    let mut work = [0.0_f64; 2];
    gauss_hermite(&mut nodes, &mut weights, &mut work)?;
    println!("nodes = {nodes:?}, weights = {weights:?}");
    Ok(())
}
```

```text
nodes = [-0.7071067811865476, 0.7071067811865476], weights = [0.8862269254527579, 0.8862269254527579]
```

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### gauss_hermite_e

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

**Call:**

```text
pub fn gauss_hermite_e<T: Float>(
    nodes: &mut [T],
    weights: &mut [T],
    work: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `&mut [T]` | dimensionless | Receives nodes in rising order | 1 through `MAX_ORDER` entries |
| `weights` | `&mut [T]` | dimensionless | Receives quadrature weights | same length as `nodes` |
| `work` | `&mut [T]` | scratch space | Temporary storage; overwritten | Same length as `nodes` |

**Result:** `Result<(), Error>`: `Ok(())` after writing sorted `nodes` and positive `weights`, both dimensionless.

**Errors:**

- `Error::EmptySlice`: `nodes` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. Reduce the order or slice length to the input limit.
- `Error::LengthMismatch`: `weights` or `work` has a different length than `nodes`. Set the lengths to the input rules above.
- `Error::NoConvergence`: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Use f64, reduce the order, or rescale the data; use enough distinct points for a discrete measure.

**Example:**

```rust
use ricemath_orthopoly::gauss_hermite_e;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut nodes = [0.0_f64; 2];
    let mut weights = [0.0_f64; 2];
    let mut work = [0.0_f64; 2];
    gauss_hermite_e(&mut nodes, &mut weights, &mut work)?;
    println!("nodes = {nodes:?}, weights = {weights:?}");
    Ok(())
}
```

```text
nodes = [-1.0, 1.0], weights = [1.2533141373155001, 1.2533141373155001]
```

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### gauss_laguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

**Call:**

```text
pub fn gauss_laguerre<T: Float>(
    nodes: &mut [T],
    weights: &mut [T],
    work: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `&mut [T]` | dimensionless | Receives nodes in rising order | 1 through `MAX_ORDER` entries |
| `weights` | `&mut [T]` | dimensionless | Receives quadrature weights | same length as `nodes` |
| `work` | `&mut [T]` | scratch space | Temporary storage; overwritten | Same length as `nodes` |

**Result:** `Result<(), Error>`: `Ok(())` after writing sorted `nodes` and positive `weights`, both dimensionless.

**Errors:**

- `Error::EmptySlice`: `nodes` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. Reduce the order or slice length to the input limit.
- `Error::LengthMismatch`: `weights` or `work` has a different length than `nodes`. Set the lengths to the input rules above.
- `Error::NoConvergence`: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Use f64, reduce the order, or rescale the data; use enough distinct points for a discrete measure.

**Example:**

```rust
use ricemath_orthopoly::gauss_laguerre;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut nodes = [0.0_f64; 2];
    let mut weights = [0.0_f64; 2];
    let mut work = [0.0_f64; 2];
    gauss_laguerre(&mut nodes, &mut weights, &mut work)?;
    println!("nodes = {nodes:?}, weights = {weights:?}");
    Ok(())
}
```

```text
nodes = [0.585786437626905, 3.414213562373095], weights = [0.8535533905932737, 0.14644660940672624]
```

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### gauss_gen_laguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

**Call:**

```text
pub fn gauss_gen_laguerre<T: Float>(
    alpha: T,
    nodes: &mut [T],
    weights: &mut [T],
    work: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `T` | dimensionless | Shape parameter | Finite; greater than -1 |
| `nodes` | `&mut [T]` | dimensionless | Receives nodes in rising order | 1 through `MAX_ORDER` entries |
| `weights` | `&mut [T]` | dimensionless | Receives quadrature weights | same length as `nodes` |
| `work` | `&mut [T]` | scratch space | Temporary storage; overwritten | Same length as `nodes` |

**Result:** `Result<(), Error>`: `Ok(())` after writing sorted `nodes` and positive `weights`, both dimensionless.

**Errors:**

- `Error::EmptySlice`: `nodes` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. Reduce the order or slice length to the input limit.
- `Error::LengthMismatch`: `weights` or `work` has a different length than `nodes`. Set the lengths to the input rules above.
- `Error::InvalidInput`: `alpha` is NaN, infinite or outside its allowed range. Use finite inputs within the input limits above.
- `Error::NoConvergence`: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Use f64, reduce the order, or rescale the data; use enough distinct points for a discrete measure.
- `Error::InvalidInput`: extreme parameters produce nonfinite recurrence coefficients or nonpositive beta. Use less extreme parameters or f64.

**Example:**

```rust
use ricemath_orthopoly::gauss_gen_laguerre;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut nodes = [0.0_f64; 2];
    let mut weights = [0.0_f64; 2];
    let mut work = [0.0_f64; 2];
    gauss_gen_laguerre(0.5_f64, &mut nodes, &mut weights, &mut work)?;
    println!("nodes = {nodes:?}, weights = {weights:?}");
    Ok(())
}
```

```text
nodes = [0.9188611699158105, 4.08113883008419], weights = [0.7233630235462755, 0.16286390190648253]
```

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### gauss_gegenbauer

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

**Call:**

```text
pub fn gauss_gegenbauer<T: Float>(
    lambda: T,
    nodes: &mut [T],
    weights: &mut [T],
    work: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | `T` | dimensionless | Shape parameter | Finite; greater than -1/2 and not zero |
| `nodes` | `&mut [T]` | dimensionless | Receives nodes in rising order | 1 through `MAX_ORDER` entries |
| `weights` | `&mut [T]` | dimensionless | Receives quadrature weights | same length as `nodes` |
| `work` | `&mut [T]` | scratch space | Temporary storage; overwritten | Same length as `nodes` |

**Result:** `Result<(), Error>`: `Ok(())` after writing sorted `nodes` and positive `weights`, both dimensionless.

**Errors:**

- `Error::EmptySlice`: `nodes` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. Reduce the order or slice length to the input limit.
- `Error::LengthMismatch`: `weights` or `work` has a different length than `nodes`. Set the lengths to the input rules above.
- `Error::InvalidInput`: `lambda` is NaN, infinite or outside its allowed range. Use finite inputs within the input limits above.
- `Error::NoConvergence`: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Use f64, reduce the order, or rescale the data; use enough distinct points for a discrete measure.
- `Error::InvalidInput`: extreme parameters produce nonfinite recurrence coefficients or nonpositive beta. Use less extreme parameters or f64.

**Example:**

```rust
use ricemath_orthopoly::gauss_gegenbauer;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut nodes = [0.0_f64; 2];
    let mut weights = [0.0_f64; 2];
    let mut work = [0.0_f64; 2];
    gauss_gegenbauer(0.5_f64, &mut nodes, &mut weights, &mut work)?;
    println!("nodes = {nodes:?}, weights = {weights:?}");
    Ok(())
}
```

```text
nodes = [-0.5773502691896257, 0.5773502691896257], weights = [1.0, 1.0]
```

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### gauss_jacobi

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

**Call:**

```text
pub fn gauss_jacobi<T: Float>(
    alpha: T,
    beta: T,
    nodes: &mut [T],
    weights: &mut [T],
    work: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `T` | dimensionless | Shape parameter | Finite; greater than -1 |
| `beta` | `T` | dimensionless | Shape parameter | Finite; greater than -1 |
| `nodes` | `&mut [T]` | dimensionless | Receives nodes in rising order | 1 through `MAX_ORDER` entries |
| `weights` | `&mut [T]` | dimensionless | Receives quadrature weights | same length as `nodes` |
| `work` | `&mut [T]` | scratch space | Temporary storage; overwritten | Same length as `nodes` |

**Result:** `Result<(), Error>`: `Ok(())` after writing sorted `nodes` and positive `weights`, both dimensionless.

**Errors:**

- `Error::EmptySlice`: `nodes` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. Reduce the order or slice length to the input limit.
- `Error::LengthMismatch`: `weights` or `work` has a different length than `nodes`. Set the lengths to the input rules above.
- `Error::InvalidInput`: `alpha` or `beta` is NaN, infinite or outside its allowed range. Use finite inputs within the input limits above.
- `Error::NoConvergence`: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Use f64, reduce the order, or rescale the data; use enough distinct points for a discrete measure.
- `Error::InvalidInput`: extreme parameters produce nonfinite recurrence coefficients or nonpositive beta. Use less extreme parameters or f64.

**Example:**

```rust
use ricemath_orthopoly::gauss_jacobi;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut nodes = [0.0_f64; 2];
    let mut weights = [0.0_f64; 2];
    let mut work = [0.0_f64; 2];
    gauss_jacobi(0.5_f64, 0.5_f64, &mut nodes, &mut weights, &mut work)?;
    println!("nodes = {nodes:?}, weights = {weights:?}");
    Ok(())
}
```

```text
nodes = [-0.5, 0.5], weights = [0.7853981633974483, 0.7853981633974483]
```

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### gauss_from_recurrence

**In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

**Call:**

```text
pub fn gauss_from_recurrence<T: Float>(
    alpha: &[T],
    beta: &[T],
    nodes: &mut [T],
    weights: &mut [T],
    work: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `&[T]` | node units | Monic recurrence input | Finite entries; same length as `nodes` |
| `beta` | `&[T]` | squared node units; entry 0: measure units | Monic recurrence input; entry 0 of beta is total mass | Finite and positive entries; same length as `nodes` |
| `nodes` | `&mut [T]` | node units | Receives nodes in rising order | 1 through `MAX_ORDER` entries |
| `weights` | `&mut [T]` | measure units | Receives quadrature weights | same length as `nodes` |
| `work` | `&mut [T]` | scratch space | Temporary storage; overwritten | Same length as `nodes` |

**Result:** `Result<(), Error>`: `Ok(())` after writing sorted `nodes` and positive `weights` in node and measure units.

**Errors:**

- `Error::EmptySlice`: `alpha` (the first list) is empty. Supply at least one entry.
- `Error::OrderTooLarge`: The length is above 1,048,576. Reduce the order or slice length to the input limit.
- `Error::LengthMismatch`: The five lists have different lengths. Set the lengths to the input rules above.
- `Error::OrderTooLarge`: An entry of `alpha` is NaN or infinite, or an entry of `beta` is NaN, infinite or not above 0. Reduce the order or slice length to the input limit.
- `Error::NoConvergence`: The method uses more than 30 times the length of QL sweeps, a value overflows, or a node or weight cannot be stored. Use f64, reduce the order, or rescale the coefficients.

**Example:**

```rust
use ricemath_orthopoly::gauss_from_recurrence;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut nodes = [0.0_f64; 2];
    let mut weights = [0.0_f64; 2];
    let mut work = [0.0_f64; 2];
    gauss_from_recurrence(&[0.0_f64, 0.0], &[2.0_f64, 1.0 / 3.0], &mut nodes, &mut weights, &mut work)?;
    println!("nodes = {nodes:?}, weights = {weights:?}");
    Ok(())
}
```

```text
nodes = [-0.5773502691896257, 0.5773502691896257], weights = [1.0, 1.0]
```

**Method:** It finds the nodes as the eigenvalues of a small matrix that the coefficients make (Golub–Welsch method).

### chebyshev_series

**In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

**Call:**

```text
pub fn chebyshev_series<T: Float>(coeffs: &[T], x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `&[T]` | result units | Entry k multiplies order k; `c_0` is not halved | Finite entries; 1 through `MAX_ORDER + 1` entries |
| `x` | `T` | dimensionless | Point for the value | Finite; measured series accuracy on [-1, 1] |

**Result:** `Result<T, Error>`. The value of the sum, as a number of the same type as `x`. Units: coefficient units.

**Errors:**

- `Error::EmptySlice`: `coeffs` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `coeffs` has more than 1,048,577 entries. Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: An entry of `coeffs` is NaN or infinite. Use finite inputs within the input limits above.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::chebyshev_series;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let result = chebyshev_series(&[1.0_f64, 2.0, 3.0], 0.5_f64)?;
    println!("{result:?}");
    Ok(())
}
```

```text
0.5
```

**Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### legendre_series

**In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

**Call:**

```text
pub fn legendre_series<T: Float>(coeffs: &[T], x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `&[T]` | result units | Entry k multiplies order k; `c_0` is not halved | Finite entries; 1 through `MAX_ORDER + 1` entries |
| `x` | `T` | dimensionless | Point for the value | Finite; measured series accuracy on [-1, 1] |

**Result:** `Result<T, Error>`. The value of the sum, as a number of the same type as `x`. Units: coefficient units.

**Errors:**

- `Error::EmptySlice`: `coeffs` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `coeffs` has more than 1,048,577 entries. Reduce the order or slice length to the input limit.
- `Error::InvalidInput`: An entry of `coeffs` is NaN or infinite. Use finite inputs within the input limits above.
- `Error::InvalidInput`: `x` is NaN or infinite. Use finite inputs within the input limits above.

**Example:**

```rust
use ricemath_orthopoly::legendre_series;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let result = legendre_series(&[1.0_f64, 2.0, 3.0], 0.5_f64)?;
    println!("{result:?}");
    Ok(())
}
```

```text
1.625
```

**Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### stieltjes

**In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

**Call:**

```text
pub fn stieltjes<T: Float>(
    nodes: &[T],
    weights: &[T],
    alpha: &mut [T],
    beta: &mut [T],
    work: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `&[T]` | node units | Input points | Finite entries; 1 through `MAX_ORDER` entries |
| `weights` | `&[T]` | measure units | Input masses | Finite and positive; same length as `nodes` |
| `alpha` | `&mut [T]` | node units | Receives monic recurrence coefficients | 1 through `nodes.len()` entries; alpha and beta lengths equal |
| `beta` | `&mut [T]` | squared node units; entry 0: measure units | Receives monic recurrence coefficients; entry 0 of beta is total mass | 1 through `nodes.len()` entries; alpha and beta lengths equal |
| `work` | `&mut [T]` | scratch space | Temporary storage; overwritten | Exactly `2 * nodes.len()` entries |

**Result:** `Result<(), Error>`: `Ok(())` after writing `alpha` (node units) and `beta` (squared node units for positive indices). `beta[0]` is total mass, in measure units.

**Errors:**

- `Error::EmptySlice`: `nodes` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. Reduce the order or slice length to the input limit.
- `Error::LengthMismatch`: `weights`, `alpha`, `beta` or `work` has a wrong length. Set the lengths to the input rules above.
- `Error::OrderTooLarge`: A node is NaN or infinite, or a weight is NaN, infinite or not above 0. Reduce the order or slice length to the input limit.
- `Error::OrderTooLarge`: A residual norm is not above 0 or is not finite. This happens when there are too few different points. Reduce the order or slice length to the input limit.

**Example:**

```rust
use ricemath_orthopoly::stieltjes;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut alpha = [0.0_f64; 2];
    let mut beta = [0.0_f64; 2];
    let mut work = [0.0_f64; 4];
    stieltjes(&[-1.0_f64, 1.0], &[1.0_f64, 1.0], &mut alpha, &mut beta, &mut work)?;
    println!("alpha = {alpha:?}, beta = {beta:?}");
    Ok(())
}
```

```text
alpha = [0.0, 0.0], beta = [2.0, 0.9999999999999998]
```

**Method:** It builds each polynomial from the two before it and measures its size with the weights (the discrete Stieltjes procedure).

### lanczos

**In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

**Call:**

```text
pub fn lanczos<T: Float>(
    nodes: &[T],
    weights: &[T],
    alpha: &mut [T],
    beta: &mut [T],
    work: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `&[T]` | node units | Input points | Finite entries; 1 through `MAX_ORDER` entries |
| `weights` | `&[T]` | measure units | Input masses | Finite and positive; same length as `nodes` |
| `alpha` | `&mut [T]` | node units | Receives monic recurrence coefficients | 1 through `nodes.len()` entries; alpha and beta lengths equal |
| `beta` | `&mut [T]` | squared node units; entry 0: measure units | Receives monic recurrence coefficients; entry 0 of beta is total mass | 1 through `nodes.len()` entries; alpha and beta lengths equal |
| `work` | `&mut [T]` | scratch space | Temporary storage; overwritten | Exactly `2 * nodes.len()` entries |

**Result:** `Result<(), Error>`: `Ok(())` after writing `alpha` (node units) and `beta` (squared node units for positive indices). `beta[0]` is total mass, in measure units.

Outputs are not checked for overflow. `Ok(())` can contain infinite coefficients for extreme data.

**Errors:**

- `Error::EmptySlice`: `nodes` is empty. Supply at least one entry.
- `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. Reduce the order or slice length to the input limit.
- `Error::LengthMismatch`: `weights`, `alpha`, `beta` or `work` has a wrong length. Set the lengths to the input rules above.
- `Error::OrderTooLarge`: A node is NaN or infinite, or a weight is NaN, infinite or not above 0. Reduce the order or slice length to the input limit.

**Example:**

```rust
use ricemath_orthopoly::lanczos;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let mut alpha = [0.0_f64; 2];
    let mut beta = [0.0_f64; 2];
    let mut work = [0.0_f64; 4];
    lanczos(&[-1.0_f64, 1.0], &[1.0_f64, 1.0], &mut alpha, &mut beta, &mut work)?;
    println!("alpha = {alpha:?}, beta = {beta:?}");
    Ok(())
}
```

```text
alpha = [0.0, 0.0], beta = [2.0, 0.9999999999999996]
```

**Method:** It turns the problem into a matrix and reduces it with plane rotations (the Lanczos method).

### Family::check

**In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

**Call:**

```text
impl<T: Float> Family<T>
pub fn check(&self) -> Result<(), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Family<T>` | dimensionless parameters | Family and its shape | Finite parameters in the [Family table](#recurrence_coefficients) |

**Result:** `Result<(), Error>`: `Ok(())` means the parameters meet the family limits. No physical unit.

**Errors:** `Error::InvalidInput`: a parameter is nonfinite or outside its family limits. Correct the named parameter using the Family table.

**Example:**

```rust
use ricemath_orthopoly::Family;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let family = Family::Jacobi { alpha: 0.5_f64, beta: -0.5 };
    println!("{:?}", family.check());
    Ok(())
}
```

```text
Ok(())
```

**Method:** It compares each parameter with its bound.

### Family::support

**In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

**Call:**

```text
impl<T: Float> Family<T>
pub fn support(&self) -> (T, T)
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Family<T>` | dimensionless parameters | Family and its shape | Parameters are not checked |

**Result:** `(T, T)`: low and high interval ends, dimensionless. Laguerre gives `(0, infinity)`. Hermite gives `(-infinity, infinity)`. All other families give `(-1, 1)`.

**Errors:** None. This method does not validate parameters. Use `check()` first when their validity matters.

**Example:**

```rust
use ricemath_orthopoly::Family;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let family = Family::<f64>::Laguerre { alpha: 0.0 };
    println!("{:?}", family.support());
    Ok(())
}
```

```text
(0.0, inf)
```

**Method:** It reads the range from a table of families.

### Family::is_symmetric

**In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

**Call:**

```text
impl<T: Float> Family<T>
pub fn is_symmetric(&self) -> bool
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Family<T>` | dimensionless parameters | Family and its shape | Parameters are not checked |

**Result:** `bool`, with no unit. True means the weight is even for valid parameters. Jacobi uses exact `alpha == beta`; Laguerre gives false; all other families give true.

**Errors:** None. This method does not validate parameters. Use `check()` first when their validity matters.

**Example:**

```rust
use ricemath_orthopoly::Family;

fn main() -> Result<(), ricemath_orthopoly::Error> {
    let family = Family::<f64>::Legendre;
    println!("{:?}", family.is_symmetric());
    Ok(())
}
```

```text
true
```

**Method:** It reads the answer from a table of families.

## Errors

`Error` is a non-exhaustive enum. It implements `Display` and `core::error::Error`.

- `InvalidInput`: nonfinite inputs, invalid family parameters, nonpositive measure weights or recurrence beta, or a one-node Lobatto rule.
- `OrderTooLarge`: a polynomial order, coefficient index or rule length is more than `MAX_ORDER` (`2^20`). Fill and series lengths allow degree `MAX_ORDER`.
- `LengthMismatch`: paired output slices or workspace lengths do not have the necessary lengths.
- `EmptySlice`: a necessary output, coefficient or measure slice is empty.
- `NoConvergence`: Newton or QL iteration fails, discrete recurrence breaks down, or a necessary numerical result has no representation.

Input rules:

- Evaluation and series accept each finite `x`. Measured coverage is narrower than this input domain.
- Family parameters must be finite.
- Laguerre and Jacobi require `alpha > -1`. Jacobi also requires `beta > -1`.
- Gegenbauer requires `lambda > -1/2` and `lambda != 0`.
- Polynomial evaluation can return signed infinity on overflow.
- Inside the Hermite zeros, values that overflow have no accuracy promise.
- Gauss output nodes increase.
- Classical rules need equal node and weight lengths. Golub–Welsch rules also need workspace of that length.
- Discrete routines require `N` finite nodes and positive finite weights, with `1 ≤ m ≤ N`.
- Discrete routines require alpha and beta output lengths of `m`, and workspace length `2N`.
- The [routine specs](https://github.com/ricemath/ricemath-orthopoly/blob/main/spec/) give the check order and the output behavior on errors.

## Number types

- The sealed `Float` trait supports only `f32` and `f64`.
- Select the type with a literal suffix or a type parameter.
- The caller supplies arrays and workspace.
- Batch SIMD kernels are optional: `cargo add ricemath-orthopoly --features simd`.
- This feature compiles the unsafe code in `src/simd/`.
- The default batch kernels are scalar and give the same result bits.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/validation-report.json) records 45 routines for each of `f64` and `f32`.
The counts include repeated comparisons across routines.

- `f64`: 17,735 value/coefficient rows, 461 rules, 6,341 nodes and 2,135 moments.
- `f32`: 17,627 rows, 377 rules, 2,897 nodes and 1,715 moments.
- Each type also records 135 expected-error rows.
- Infinity checks total 12 for `f64` and 288 for `f32`.

The first reference uses mpmath at 60 digits.
The second reference uses scipy float64, or a second oracle formula where scipy has no routine.
Property tests check mathematical properties.

Report maxima are scaled errors, so you cannot compare them as absolute errors.
Evaluation uses epsilon times a magnitude.
Gauss uses node scale or weight.
Other groups use the full reference bound.

The [specs](https://github.com/ricemath/ricemath-orthopoly/blob/main/spec/) and [validation pages](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/validation/) give ranges, tolerance factors and properties.
Measured coverage is not a promise for each accepted input.

The largest reported scaled error is 9,831 for f64 and 883 for f32.
Both occur in Gauss-Radau weights. This is error divided by machine epsilon and the reference weight.
Machine epsilon is the gap from 1 to the next number of the chosen type.
These maxima correspond to relative weight errors of about 2.19e-12 and 1.06e-4.
The bounds depend on the function and inputs; the report does not promise these errors for all inputs.

## Sources

Polynomial values use three-term recurrences and their derivatives.
Legendre Gauss rules refine roots with Newton steps.
Chebyshev rules use closed formulas.
General rules use the Golub–Welsch matrix method with implicit QL iteration and refinement.
Series use Clenshaw summation. Discrete measures use Stieltjes or Lanczos.
The NIST Digital Library of Mathematical Functions gives the family definitions and formulas.
The recorded references also name Golub and Welsch, Golub and Van Loan, Clenshaw, Gautschi, and Gragg and Harrod.
Those papers and books have recorded read state `none`.
See [provenance and citation details](https://github.com/ricemath/ricemath-orthopoly/blob/main/PROVENANCE.md) for the sources, methods and read states.
No upstream code is ported.

## Release notes

### 0.1.1 (2026-12-08)

- The version number of the crate is now 0.1.1, the same as in the Python and JavaScript packages. The functions do not change.

### 0.1.0 (2026-12-08)

First release of the crate `ricemath-orthopoly` on crates.io.

- Polynomial values for `f32` and `f64`: `legendre_p`, `chebyshev_t`, `chebyshev_u`, `hermite_h`, `hermite_he`, `laguerre_l`, `gen_laguerre_l`, `gegenbauer_c` and `jacobi_p`. Each has a form with the derivative (`_with_derivative`) and a form that fills a list of orders (`_all`). This makes 27 functions.
- Recurrence coefficients of each family: `recurrence_coefficients` and `recurrence_table`.
- Gauss rules (nodes and weights): `gauss_legendre`, `gauss_chebyshev_t`, `gauss_chebyshev_u`, `gauss_lobatto_legendre`, `gauss_radau_legendre`, `gauss_from_recurrence`, `gauss_hermite`, `gauss_hermite_e`, `gauss_laguerre`, `gauss_gen_laguerre`, `gauss_gegenbauer` and `gauss_jacobi`.
- Sums of series: `chebyshev_series` and `legendre_series`.
- Recurrence coefficients of a list of weighted points: `stieltjes` and `lanczos`.
- All 45 functions are at the top level of the crate and in their modules. The types `Float`, `Family` and `Error`, and the constant `MAX_ORDER`, are public.
- The crate works without the standard library (`no_std`), makes no memory requests, has no unsafe code in the default build and uses only `libm` as a dependency.
- The optional feature `simd` turns on fast batch code. The default build uses plain scalar code.
- Results are checked against high-precision values and against a second source. The [measured report](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/validation-report.json) shows the accuracy for both number types.

See the [full release notes](https://github.com/ricemath/ricemath-orthopoly/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-orthopoly/issues).

The repository also provides these language interfaces:

- [C library](https://github.com/ricemath/ricemath-orthopoly/blob/main/capi/): C99 header, static and shared libraries; [build guide](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md).
- [WebAssembly](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/): JavaScript and TypeScript wrapper; npm package `@ricemath/orthopoly`.
- [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/): standard-library port for float32 and float64; [checkout build guide](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/go.md).
- [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/): ctypes binding with standard library only; platform wheels use pyo3. Install `pyrmathorthopoly` from PyPI.
- [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/perl/): `Math::RiceMath::Orthopoly` through FFI::Platypus; [build guide](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md).
- [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/matlab/): `ricemath.orthopoly` through one MEX gateway; [build guide](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md).
- [Excel Office add-in](https://github.com/ricemath/ricemath-orthopoly/blob/main/excel/): Office.js `ORTHOPOLY.*` functions over WebAssembly, f64 only; [build guide](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md).
- [Excel XLL](https://github.com/ricemath/ricemath-orthopoly/blob/main/excel-xll/): unsigned add-in for 64-bit Excel for Windows; `ORTHOPOLY.<ID>` functions; [build guide](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel-xll.md).

Go, C, Perl, MATLAB and Octave, and Excel require a checkout build. Their guides give the commands.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
