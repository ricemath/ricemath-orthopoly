# ricemath-orthopoly

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-orthopoly/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orthopoly/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orthopoly/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orthopoly/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orthopoly/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orthopoly/blob/main/cobol/README.md)

This library does two jobs with special families of curves called orthogonal polynomials. First, it gives you the values of those curves at any point. Second, it gives you short lists of points and factors, called Gauss rules, to find the area under a curve. Engineers, scientists and data analysts use it when they must integrate or fit a smooth curve and do not want to compute it at thousands of points. For example, suppose each computation of your curve takes a long time. A Gauss rule with 5 points lets you compute the curve only 5 times, multiply each result by its factor and add them. For a smooth curve, the sum is very close to the true area. The library works on small devices, makes no memory requests and gives the same result on every platform.

This Rust crate calculates classical orthogonal polynomials and Gaussian quadrature for engineers and scientists.
It uses three-term recurrences, Golub–Welsch, Clenshaw summation, Stieltjes and Lanczos methods.

- It supports `no_std`.
- It does not allocate memory.
- The default build has no unsafe code.
- It supports `f32` and `f64`.
- All transcendental math uses `libm`. See [platform checks and limitations](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/platforms.md).

There is also a native Ada port. The package is not on the Alire index yet. To use it today, build it from the source with the steps on the [Ada page](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md).

## Install

See [Worked examples](docs/pages/examples.md) for short examples from common tasks.

Add the crate to your project:

```sh
cargo add ricemath-orthopoly
```

Or add this line below `[dependencies]` in `Cargo.toml`:

```toml
ricemath-orthopoly = "0.1"
```

- Releases on crates.io: 0.1.0 (2026-12-08), 0.1.1 (2026-12-08) and 0.1.2 (2026-12-14).
- The crate needs Rust 1.85 or newer. It uses the 2024 edition.
- The crate works on every platform that Rust supports. See [platform checks and limitations](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/platforms.md).
- For `no_std`, use `ricemath-orthopoly = { version = "0.1", default-features = false }`.
- For faster batch kernels, use `cargo add ricemath-orthopoly --features simd`. See [Number types](#number-types).

Import what you need at the top of your file:

```rust
use ricemath_orthopoly::{gauss_legendre, legendre_p};
```

### The same library in other languages

- Python: `pip install pyrmathorthopoly` (PyPI). See [the Python page](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/python.md).
- JavaScript and TypeScript: `npm install @ricemath/orthopoly` (npm). See [the JavaScript page](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/wasm.md).
- Go: install with `go get ricemath.com/orthopoly@v0.1.2` (Go module proxy). To build from a checkout of this repository instead, see [the Go page](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/go.md).
- Perl: install with `cpanm Math::RiceMath::Orthopoly`. See the [Perl page](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) for the native library and source build.
- C, MATLAB and Octave, and Excel: build them from a checkout: see [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md), [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md), [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md), [Excel add-in](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) and [Excel XLL](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel-xll.md).

## Quick start

This program evaluates a Legendre polynomial and its slope. Then it finds the integral of `x²` over `[-1, 1]` with a Gauss-Legendre rule.
All inputs and outputs are dimensionless.

```rust
use ricemath_orthopoly::{
    Error, gauss_legendre, legendre_p_with_derivative,
};

fn main() -> Result<(), Error> {
    let (value, slope) = legendre_p_with_derivative(2, 1.0_f64)?;
    println!("P2(1) = {value}, slope = {slope}");
    let mut nodes = [0.0_f64; 4];
    let mut weights = [0.0_f64; 4];
    gauss_legendre(&mut nodes, &mut weights)?;
    let integral: f64 =
        nodes.iter().zip(weights).map(|(x, w)| w * x * x).sum();
    println!("integral of x^2 on [-1, 1] = {integral:.6}");
    Ok(())
}
```

Printed result:

```text
P2(1) = 1, slope = 3
integral of x^2 on [-1, 1] = 0.666667
```

This program shows an error. `NaN` is not a finite number, so the function returns `Error::InvalidInput`.

```rust
use ricemath_orthopoly::legendre_p;

fn main() {
    match legendre_p(2, f64::NAN) {
        Ok(value) => println!("value = {value}"),
        Err(error) => println!("error: {error}"),
    }
}
```

Printed result:

```text
error: invalid input x: must be finite
```

## Functions

Each function has its own section below. The table is an index: click a name to go to its section.
Each section works for `f32` and `f64`. In a call, `T` means one of these two types.

The plain name takes `f64`, or `f32` when `T` is `f32`: `legendre_p(2, 0.5)` gives `-0.125`, and `legendre_p(2, 0.5_f32)` gives `-0.125` as an `f32`. This release has no separate `_f32` function; the `f32` column of `docs/number-forms.tsv` names the forms of each function. `name_u` takes measured numbers with their uncertainty and gives an uncertain result; `legendre_p_u` is one example. `name_ratio` takes integers and exact ratios: `legendre_p_ratio(2, (1, 2))` gives `-0.125`. The ratio is rounded one time to `f64`, so the result is exact when the value is an `f64` number. A 64-bit integer that `f64` cannot hold, such as `9_007_199_254_740_993_i64`, is an error, not a rounded value. The file `docs/number-forms.tsv` has the list of the forms of all functions.

- [Evaluate Legendre, Chebyshev, Hermite, Laguerre, Gegenbauer (ultraspherical) and Jacobi polynomials and derivatives](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/guide/evaluate-orthogonal-polynomials.md).
- [Calculate monic recurrence coefficients for classical families](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/guide/compute-monic-recurrence-coefficients.md).
- [Calculate Gaussian quadrature nodes and weights, including Radau and Lobatto rules](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/guide/compute-gaussian-quadrature.md).
- [Sum Chebyshev and Legendre series with Clenshaw summation](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/guide/sum-chebyshev-and-legendre-series.md).
- [Recover recurrence coefficients from a discrete measure with Stieltjes or Lanczos](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/guide/compute-discrete-measure-recurrence.md).

The [guide index](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/guide/index.md) has a "Which function do I need?" map.
The index lists each free function that [the crate root](https://github.com/ricemath/ricemath-orthopoly/blob/main/src/lib.rs) exports, and the three methods of `Family`.

- `x`, family parameters, polynomial values, derivatives with respect to `x`, nodes and classical weights are dimensionless.
- Orders, indices and slice lengths are counts.
- Series coefficients set the units of the series result.
- For an application measure, recurrence `alpha` has node units.
- For that measure, positive-index `beta` has squared node units.
- For that measure, `beta[0]` and quadrature weights have measure units.
- Classical normalized coordinates are dimensionless.
- Each function returns `Result<…, Error>`, except the `Family` methods `support` and `is_symmetric`.
- Fill forms return `()` and write caller slices.

- [`chebyshev_t`](#chebyshev_t): returns T_n (dimensionless); inputs n (count), x (dimensionless). Chebyshev first kind; forward recurrence.
- [`chebyshev_t_all`](#chebyshev_t_all): returns T_k in out (dimensionless); inputs x (dimensionless), out (slice). Chebyshev first kind; orders 0 through out.len() − 1.
- [`chebyshev_t_with_derivative`](#chebyshev_t_with_derivative): returns T_n and d/dx (dimensionless); inputs n (count), x (dimensionless). Chebyshev first kind; differentiated recurrence.
- [`chebyshev_u`](#chebyshev_u): returns U_n (dimensionless); inputs n (count), x (dimensionless). Chebyshev second kind; forward recurrence.
- [`chebyshev_u_all`](#chebyshev_u_all): returns U_k in out (dimensionless); inputs x (dimensionless), out (slice). Chebyshev second kind; orders 0 through out.len() − 1.
- [`chebyshev_u_with_derivative`](#chebyshev_u_with_derivative): returns U_n and d/dx (dimensionless); inputs n (count), x (dimensionless). Chebyshev second kind; differentiated recurrence.
- [`legendre_p`](#legendre_p): returns P_n (dimensionless); inputs n (count), x (dimensionless). Legendre; forward recurrence.
- [`legendre_p_all`](#legendre_p_all): returns P_k in out (dimensionless); inputs x (dimensionless), out (slice). Legendre; orders 0 through out.len() − 1.
- [`legendre_p_with_derivative`](#legendre_p_with_derivative): returns P_n and d/dx (dimensionless); inputs n (count), x (dimensionless). Legendre; differentiated recurrence.
- [`lanczos`](#lanczos): returns alpha, beta (recurrence units above); inputs nodes (node units), weights (measure units), outputs, work. Lanczos; m output pairs, work length 2N.
- [`stieltjes`](#stieltjes): returns alpha, beta (recurrence units above); inputs nodes (node units), weights (measure units), outputs, work. Discrete Stieltjes; m output pairs, work length 2N.
- [`gauss_chebyshev_t`](#gauss_chebyshev_t): returns nodes, weights (dimensionless); inputs equal output slices; n = nodes.len(). Weight (1−x²)^(−1/2) on [−1, 1]; closed form.
- [`gauss_chebyshev_u`](#gauss_chebyshev_u): returns nodes, weights (dimensionless); inputs equal output slices; n = nodes.len(). Weight (1−x²)^(1/2) on [−1, 1]; closed form.
- [`gauss_gegenbauer`](#gauss_gegenbauer): returns nodes, weights (dimensionless); inputs lambda (dimensionless), equal nodes/weights/work. Weight (1−x²)^(lambda−1/2) on [−1, 1]; Golub–Welsch.
- [`gauss_gen_laguerre`](#gauss_gen_laguerre): returns nodes, weights (dimensionless); inputs alpha (dimensionless), equal nodes/weights/work. Weight x^alpha exp(−x) on [0, ∞); Golub–Welsch.
- [`gauss_hermite`](#gauss_hermite): returns nodes, weights (dimensionless); inputs nodes, weights, work (equal slices). Weight exp(−x²) on the real line; Golub–Welsch.
- [`gauss_hermite_e`](#gauss_hermite_e): returns nodes, weights (dimensionless); inputs nodes, weights, work (equal slices). Weight exp(−x²/2) on the real line; Golub–Welsch.
- [`gauss_jacobi`](#gauss_jacobi): returns nodes, weights (dimensionless); inputs alpha, beta (dimensionless), equal nodes/weights/work. Weight (1−x)^alpha (1+x)^beta on [−1, 1]; Golub–Welsch.
- [`gauss_laguerre`](#gauss_laguerre): returns nodes, weights (dimensionless); inputs nodes, weights, work (equal slices). Weight exp(−x) on [0, ∞); Golub–Welsch.
- [`gauss_legendre`](#gauss_legendre): returns nodes, weights (dimensionless); inputs equal output slices; n = nodes.len(). Weight 1 on [−1, 1]; Newton iteration.
- [`gauss_lobatto_legendre`](#gauss_lobatto_legendre): returns nodes, weights (dimensionless); inputs equal output slices; n ≥ 2 (count). Weight 1 on [−1, 1]; includes both endpoints.
- [`gauss_radau_legendre`](#gauss_radau_legendre): returns nodes, weights (dimensionless); inputs equal output slices; n ≥ 1 (count). Weight 1 on [−1, 1]; includes left endpoint −1.
- [`gegenbauer_c`](#gegenbauer_c): returns C_n^(lambda) (dimensionless); inputs n (count), lambda, x (dimensionless). Gegenbauer / ultraspherical; forward recurrence.
- [`gegenbauer_c_all`](#gegenbauer_c_all): returns C_k^(lambda) in out (dimensionless); inputs lambda, x (dimensionless), out (slice). Gegenbauer / ultraspherical; orders 0 through out.len() − 1.
- [`gegenbauer_c_with_derivative`](#gegenbauer_c_with_derivative): returns C_n^(lambda) and d/dx (dimensionless); inputs n (count), lambda, x (dimensionless). Gegenbauer / ultraspherical; differentiated recurrence.
- [`gauss_from_recurrence`](#gauss_from_recurrence): returns nodes (node units), weights (measure units); inputs alpha, beta (recurrence units), equal nodes/weights/work. All slices length n; Golub–Welsch with implicit QL and refinement.
- [`hermite_h`](#hermite_h): returns H_n (dimensionless); inputs n (count), x (dimensionless). Physicists’ Hermite; forward recurrence.
- [`hermite_h_all`](#hermite_h_all): returns H_k in out (dimensionless); inputs x (dimensionless), out (slice). Physicists’ Hermite; orders 0 through out.len() − 1.
- [`hermite_h_with_derivative`](#hermite_h_with_derivative): returns H_n and d/dx (dimensionless); inputs n (count), x (dimensionless). Physicists’ Hermite; differentiated recurrence.
- [`hermite_he`](#hermite_he): returns He_n (dimensionless); inputs n (count), x (dimensionless). Probabilists’ Hermite; forward recurrence.
- [`hermite_he_all`](#hermite_he_all): returns He_k in out (dimensionless); inputs x (dimensionless), out (slice). Probabilists’ Hermite; orders 0 through out.len() − 1.
- [`hermite_he_with_derivative`](#hermite_he_with_derivative): returns He_n and d/dx (dimensionless); inputs n (count), x (dimensionless). Probabilists’ Hermite; differentiated recurrence.
- [`jacobi_p`](#jacobi_p): returns P_n^(alpha,beta) (dimensionless); inputs n (count), alpha, beta, x (dimensionless). Jacobi; forward recurrence.
- [`jacobi_p_all`](#jacobi_p_all): returns P_k^(alpha,beta) in out (dimensionless); inputs alpha, beta, x (dimensionless), out (slice). Jacobi; orders 0 through out.len() − 1.
- [`jacobi_p_with_derivative`](#jacobi_p_with_derivative): returns P_n^(alpha,beta) and d/dx (dimensionless); inputs n (count), alpha, beta, x (dimensionless). Jacobi; differentiated recurrence.
- [`gen_laguerre_l`](#gen_laguerre_l): returns L_n^(alpha) (dimensionless); inputs n (count), alpha, x (dimensionless). Generalized Laguerre; forward recurrence.
- [`gen_laguerre_l_all`](#gen_laguerre_l_all): returns L_k^(alpha) in out (dimensionless); inputs alpha, x (dimensionless), out (slice). Generalized Laguerre; orders 0 through out.len() − 1.
- [`gen_laguerre_l_with_derivative`](#gen_laguerre_l_with_derivative): returns L_n^(alpha) and d/dx (dimensionless); inputs n (count), alpha, x (dimensionless). Generalized Laguerre; differentiated recurrence.
- [`laguerre_l`](#laguerre_l): returns L_n (dimensionless); inputs n (count), x (dimensionless). Laguerre; forward recurrence.
- [`laguerre_l_all`](#laguerre_l_all): returns L_k in out (dimensionless); inputs x (dimensionless), out (slice). Laguerre; orders 0 through out.len() − 1.
- [`laguerre_l_with_derivative`](#laguerre_l_with_derivative): returns L_n and d/dx (dimensionless); inputs n (count), x (dimensionless). Laguerre; differentiated recurrence.
- [`recurrence_coefficients`](#recurrence_coefficients): returns (alpha_k, beta_k) (recurrence units above); inputs Family, k (count). Monic convention; beta_0 is weight integral.
- [`recurrence_table`](#recurrence_table): returns alpha, beta (recurrence units above); inputs Family, equal output slices. Indices 0 through len − 1.
- [`chebyshev_series`](#chebyshev_series): returns sum c_k T_k(x) (coefficient units); inputs finite coeffs (result units), x (dimensionless). Clenshaw summation; c_0 is not halved.
- [`legendre_series`](#legendre_series): returns sum c_k P_k(x) (coefficient units); inputs finite coeffs (result units), x (dimensionless). Clenshaw summation.
- [`chebyshev_series_u`](#chebyshev_series_u): returns the sum and standard deviation (coefficient units); inputs measured coefficients, measured x (dimensionless), work slice. Independent first-order propagation.
- [`legendre_series_u`](#legendre_series_u): returns the sum and standard deviation (coefficient units); inputs measured coefficients, measured x (dimensionless), work slice. Independent first-order propagation.
- [`Family::check`](#familycheck): returns nothing (`()`); inputs the family. Checks the shape parameters.
- [`Family::support`](#familysupport): returns low and high end (dimensionless); inputs the family. Gives the range of the weight.
- [`Family::is_symmetric`](#familyis_symmetric): returns `bool`; inputs the family. Tells if the family is symmetric about zero.
### `chebyshev_series_u`

Use `uncertain::chebyshev_series_u` for independent measured coefficients and a measured point.
Pass `&[Measured<T>]`, a `Measured<T>` point and a `&mut [T]` work slice with one entry per coefficient.
The result gives the plain series value bit for bit and its first-order standard deviation, in coefficient units.
Precision: nominal values use the plain `f32` or `f64` calculation; analytic derivatives and variance use `f64` before rounding the standard deviation to `T`.
See [`chebyshev_series`](#chebyshev_series) for the series convention and domain.

### `legendre_series_u`

Use `uncertain::legendre_series_u` for independent measured coefficients and a measured point.
Pass `&[Measured<T>]`, a `Measured<T>` point and a `&mut [T]` work slice with one entry per coefficient.
The result gives the plain series value bit for bit and its first-order standard deviation, in coefficient units.
Precision: nominal values use the plain `f32` or `f64` calculation; analytic derivatives and variance use `f64` before rounding the standard deviation to `T`.
See [`legendre_series`](#legendre_series) for the series convention and domain.

### `recurrence_coefficients_u`

**In plain words:** Tells you the two monic recurrence coefficients `alpha_k` and `beta_k` of `recurrence_coefficients` for a family whose real parameters have an uncertainty, together with the uncertainty of each result. Use it when the family parameters are measured numbers.

### `recurrence_coefficients_propagate`

**In plain words:** Tells you the coefficients `alpha_k` and `beta_k` with their uncertainty and the full gradient over the family parameters. Use it when the parameters are correlated or when you need the partial derivatives.

### `legendre_p`

- **In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

- **Call:**

  ```rust
  pub fn legendre_p<T: Float>(n: usize, x: T) -> Result<T, Error>;
  ```

- **Inputs:**

  - `n` (`usize`, unit count): the order of the polynomial. Limits: It must be 0 or more and at most `MAX_ORDER` (1,048,576).
  - `x` (`T`, no unit): the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

- **Result:** `Result<T, Error>`. The value, as a number of the same type as `x` (`f32` or `f64`).

- **Errors:**

  - `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::legendre_p;
  let value = legendre_p(3, 0.5_f64)?;
  println!("{value:.6}");
  ```

  Printed result:

  ```text
  -0.437500
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `legendre_p_with_derivative`

- **In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:**

  ```rust
  pub fn legendre_p_with_derivative<T: Float>(
      n: usize,
      x: T,
  ) -> Result<(T, T), Error>;
  ```

- **Inputs:**

  - `n` (`usize, x: T) -> Result<(T`, unit count): the order of the polynomial. Limits: It must be 0 or more and at most `MAX_ORDER` (1,048,576).
  - `x` (`?`, no unit): the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

- **Result:** `Result<(T, T), Error>`. A pair: the value and the slope, both of the same type as `x`.

- **Errors:**

  - `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::legendre_p_with_derivative;
  let (value, slope) = legendre_p_with_derivative(3, 0.5_f64)?;
  println!("{value:.6} {slope:.6}");
  ```

  Printed result:

  ```text
  -0.437500 0.375000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `legendre_p_all`

- **In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:**

  ```rust
  pub fn legendre_p_all<T: Float>(
      x: T,
      out: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `x` (`T`, no unit): the point where you want the values. Limits: It must be finite (not NaN and not infinite).
  - `out` (`&mut [T]) -> Result<(`, no unit): the list (slice) that receives the values. Limits: The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

- **Result:** `Result<(), Error>`. Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:**

  - `Error::EmptySlice`: `out` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::legendre_p_all;
  let mut out = [0.0_f64; 4];
  legendre_p_all(0.5_f64, &mut out)?;
  println!("{out:.6?}");
  ```

  Printed result:

  ```text
  [1.000000, 0.500000, -0.125000, -0.437500]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_t`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

- **Call:**

  ```rust
  pub fn chebyshev_t<T: Float>(n: usize, x: T) -> Result<T, Error>;
  ```

- **Inputs:**

  - `n` (`usize`, unit count): the order of the polynomial. Limits: It must be 0 or more and at most `MAX_ORDER` (1,048,576).
  - `x` (`T`, no unit): the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

- **Result:** `Result<T, Error>`. The value, as a number of the same type as `x` (`f32` or `f64`).

- **Errors:**

  - `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::chebyshev_t;
  let value = chebyshev_t(3, 0.5_f64)?;
  println!("{value:.6}");
  ```

  Printed result:

  ```text
  -1.000000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_t_with_derivative`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:**

  ```rust
  pub fn chebyshev_t_with_derivative<T: Float>(
      n: usize,
      x: T,
  ) -> Result<(T, T), Error>;
  ```

- **Inputs:**

  - `n` (`usize, x: T) -> Result<(T`, unit count): the order of the polynomial. Limits: It must be 0 or more and at most `MAX_ORDER` (1,048,576).
  - `x` (`?`, no unit): the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

- **Result:** `Result<(T, T), Error>`. A pair: the value and the slope, both of the same type as `x`.

- **Errors:**

  - `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::chebyshev_t_with_derivative;
  let (value, slope) = chebyshev_t_with_derivative(3, 0.5_f64)?;
  println!("{value:.6} {slope:.6}");
  ```

  Printed result:

  ```text
  -1.000000 0.000000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_t_all`

- **In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:**

  ```rust
  pub fn chebyshev_t_all<T: Float>(
      x: T,
      out: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `x` (`T`, no unit): the point where you want the values. Limits: It must be finite (not NaN and not infinite).
  - `out` (`&mut [T]) -> Result<(`, no unit): the list (slice) that receives the values. Limits: The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

- **Result:** `Result<(), Error>`. Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:**

  - `Error::EmptySlice`: `out` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::chebyshev_t_all;
  let mut out = [0.0_f64; 4];
  chebyshev_t_all(0.5_f64, &mut out)?;
  println!("{out:.6?}");
  ```

  Printed result:

  ```text
  [1.000000, 0.500000, -0.500000, -1.000000]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_u`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

- **Call:**

  ```rust
  pub fn chebyshev_u<T: Float>(n: usize, x: T) -> Result<T, Error>;
  ```

- **Inputs:**

  - `n` (`usize`, unit count): the order of the polynomial. Limits: It must be 0 or more and at most `MAX_ORDER` (1,048,576).
  - `x` (`T`, no unit): the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

- **Result:** `Result<T, Error>`. The value, as a number of the same type as `x` (`f32` or `f64`).

- **Errors:**

  - `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::chebyshev_u;
  let value = chebyshev_u(3, 0.5_f64)?;
  println!("{value:.6}");
  ```

  Printed result:

  ```text
  -1.000000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_u_with_derivative`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:**

  ```rust
  pub fn chebyshev_u_with_derivative<T: Float>(
      n: usize,
      x: T,
  ) -> Result<(T, T), Error>;
  ```

- **Inputs:**

  - `n` (`usize, x: T) -> Result<(T`, unit count): the order of the polynomial. Limits: It must be 0 or more and at most `MAX_ORDER` (1,048,576).
  - `x` (`?`, no unit): the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

- **Result:** `Result<(T, T), Error>`. A pair: the value and the slope, both of the same type as `x`.

- **Errors:**

  - `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::chebyshev_u_with_derivative;
  let (value, slope) = chebyshev_u_with_derivative(3, 0.5_f64)?;
  println!("{value:.6} {slope:.6}");
  ```

  Printed result:

  ```text
  -1.000000 2.000000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_u_all`

- **In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:**

  ```rust
  pub fn chebyshev_u_all<T: Float>(
      x: T,
      out: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `x` (`T`, no unit): the point where you want the values. Limits: It must be finite (not NaN and not infinite).
  - `out` (`&mut [T]) -> Result<(`, no unit): the list (slice) that receives the values. Limits: The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

- **Result:** `Result<(), Error>`. Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:**

  - `Error::EmptySlice`: `out` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::chebyshev_u_all;
  let mut out = [0.0_f64; 4];
  chebyshev_u_all(0.5_f64, &mut out)?;
  println!("{out:.6?}");
  ```

  Printed result:

  ```text
  [1.000000, 1.000000, 0.000000, -1.000000]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_h`

- **In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

- **Call:**

  ```rust
  pub fn hermite_h<T: Float>(n: usize, x: T) -> Result<T, Error>;
  ```

- **Inputs:**

  - `n` (`usize`, unit count): the order of the polynomial. Limits: It must be 0 or more and at most `MAX_ORDER` (1,048,576).
  - `x` (`T`, no unit): the point where you want the value. Limits: It must be finite (not NaN and not infinite). Any finite number is allowed.

- **Result:** `Result<T, Error>`. The value, as a number of the same type as `x` (`f32` or `f64`).

- **Errors:**

  - `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::hermite_h;
  let value = hermite_h(3, 1.5_f64)?;
  println!("{value:.6}");
  ```

  Printed result:

  ```text
  9.000000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_h_with_derivative`

- **In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:**

  ```rust
  pub fn hermite_h_with_derivative<T: Float>(
      n: usize,
      x: T,
  ) -> Result<(T, T), Error>;
  ```

- **Inputs:**

  - `n` (`usize, x: T) -> Result<(T`, unit count): the order of the polynomial. Limits: It must be 0 or more and at most `MAX_ORDER` (1,048,576).
  - `x` (`?`, no unit): the point where you want the value. Limits: It must be finite (not NaN and not infinite). Any finite number is allowed.

- **Result:** `Result<(T, T), Error>`. A pair: the value and the slope, both of the same type as `x`.

- **Errors:**

  - `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::hermite_h_with_derivative;
  let (value, slope) = hermite_h_with_derivative(3, 1.5_f64)?;
  println!("{value:.6} {slope:.6}");
  ```

  Printed result:

  ```text
  9.000000 42.000000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_h_all`

- **In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:**

  ```rust
  pub fn hermite_h_all<T: Float>(
      x: T,
      out: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `x` (`T`, no unit): the point where you want the values. Limits: It must be finite (not NaN and not infinite).
  - `out` (`&mut [T]) -> Result<(`, no unit): the list (slice) that receives the values. Limits: The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

- **Result:** `Result<(), Error>`. Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:**

  - `Error::EmptySlice`: `out` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::hermite_h_all;
  let mut out = [0.0_f64; 4];
  hermite_h_all(1.5_f64, &mut out)?;
  println!("{out:.6?}");
  ```

  Printed result:

  ```text
  [1.000000, 3.000000, 7.000000, 9.000000]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_he`

- **In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

- **Call:**

  ```rust
  pub fn hermite_he<T: Float>(n: usize, x: T) -> Result<T, Error>;
  ```

- **Inputs:**

  - `n` (`usize`, unit count): the order of the polynomial. Limits: It must be 0 or more and at most `MAX_ORDER` (1,048,576).
  - `x` (`T`, no unit): the point where you want the value. Limits: It must be finite (not NaN and not infinite). Any finite number is allowed.

- **Result:** `Result<T, Error>`. The value, as a number of the same type as `x` (`f32` or `f64`).

- **Errors:**

  - `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::hermite_he;
  let value = hermite_he(3, 1.5_f64)?;
  println!("{value:.6}");
  ```

  Printed result:

  ```text
  -1.125000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_he_with_derivative`

- **In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:**

  ```rust
  pub fn hermite_he_with_derivative<T: Float>(
      n: usize,
      x: T,
  ) -> Result<(T, T), Error>;
  ```

- **Inputs:**

  - `n` (`usize, x: T) -> Result<(T`, unit count): the order of the polynomial. Limits: It must be 0 or more and at most `MAX_ORDER` (1,048,576).
  - `x` (`?`, no unit): the point where you want the value. Limits: It must be finite (not NaN and not infinite). Any finite number is allowed.

- **Result:** `Result<(T, T), Error>`. A pair: the value and the slope, both of the same type as `x`.

- **Errors:**

  - `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::hermite_he_with_derivative;
  let (value, slope) = hermite_he_with_derivative(3, 1.5_f64)?;
  println!("{value:.6} {slope:.6}");
  ```

  Printed result:

  ```text
  -1.125000 3.750000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_he_all`

- **In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:**

  ```rust
  pub fn hermite_he_all<T: Float>(
      x: T,
      out: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `x` (`T`, no unit): the point where you want the values. Limits: It must be finite (not NaN and not infinite).
  - `out` (`&mut [T]) -> Result<(`, no unit): the list (slice) that receives the values. Limits: The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

- **Result:** `Result<(), Error>`. Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:**

  - `Error::EmptySlice`: `out` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::hermite_he_all;
  let mut out = [0.0_f64; 4];
  hermite_he_all(1.5_f64, &mut out)?;
  println!("{out:.6?}");
  ```

  Printed result:

  ```text
  [1.000000, 1.500000, 1.250000, -1.125000]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerre_l`

- **In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

- **Call:**

  ```rust
  pub fn laguerre_l<T: Float>(n: usize, x: T) -> Result<T, Error>;
  ```

- **Inputs:**

  - `n` (`usize`, unit count): the order of the polynomial. Limits: It must be 0 or more and at most `MAX_ORDER` (1,048,576).
  - `x` (`T`, no unit): the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family.

- **Result:** `Result<T, Error>`. The value, as a number of the same type as `x` (`f32` or `f64`).

- **Errors:**

  - `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::laguerre_l;
  let value = laguerre_l(3, 1.5_f64)?;
  println!("{value:.6}");
  ```

  Printed result:

  ```text
  -0.687500
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerre_l_with_derivative`

- **In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:**

  ```rust
  pub fn laguerre_l_with_derivative<T: Float>(
      n: usize,
      x: T,
  ) -> Result<(T, T), Error>;
  ```

- **Inputs:**

  - `n` (`usize, x: T) -> Result<(T`, unit count): the order of the polynomial. Limits: It must be 0 or more and at most `MAX_ORDER` (1,048,576).
  - `x` (`?`, no unit): the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family.

- **Result:** `Result<(T, T), Error>`. A pair: the value and the slope, both of the same type as `x`.

- **Errors:**

  - `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::laguerre_l_with_derivative;
  let (value, slope) = laguerre_l_with_derivative(3, 1.5_f64)?;
  println!("{value:.6} {slope:.6}");
  ```

  Printed result:

  ```text
  -0.687500 0.375000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerre_l_all`

- **In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:**

  ```rust
  pub fn laguerre_l_all<T: Float>(
      x: T,
      out: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `x` (`T`, no unit): the point where you want the values. Limits: It must be finite (not NaN and not infinite).
  - `out` (`&mut [T]) -> Result<(`, no unit): the list (slice) that receives the values. Limits: The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

- **Result:** `Result<(), Error>`. Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:**

  - `Error::EmptySlice`: `out` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::laguerre_l_all;
  let mut out = [0.0_f64; 4];
  laguerre_l_all(1.5_f64, &mut out)?;
  println!("{out:.6?}");
  ```

  Printed result:

  ```text
  [1.000000, -0.500000, -0.875000, -0.687500]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gen_laguerre_l`

- **In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

- **Call:**

  ```rust
  pub fn gen_laguerre_l<T: Float>(
      n: usize,
      alpha: T,
      x: T,
  ) -> Result<T, Error>;
  ```

- **Inputs:**

  - `n` (`usize`, unit count): the order of the polynomial. Limits: It must be 0 or more and at most `MAX_ORDER` (1,048,576).
  - `alpha` (`T`, no unit): the shape parameter. Limits: It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial.
  - `x` (`T`, no unit): the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family.

- **Result:** `Result<T, Error>`. The value, as a number of the same type as `x` (`f32` or `f64`).

- **Errors:**

  - `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `alpha` is NaN, infinite or outside its allowed range. To correct it, give finite values that are inside the limits in the table.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::gen_laguerre_l;
  let value = gen_laguerre_l(3, 0.5_f64, 1.5_f64)?;
  println!("{value:.6}");
  ```

  Printed result:

  ```text
  -1.000000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gen_laguerre_l_with_derivative`

- **In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:**

  ```rust
  pub fn gen_laguerre_l_with_derivative<T: Float>(
      n: usize,
      alpha: T,
      x: T,
  ) -> Result<(T, T), Error>;
  ```

- **Inputs:**

  - `n` (`usize, alpha: T, x: T, ) -> Result<(T`, unit count): the order of the polynomial. Limits: It must be 0 or more and at most `MAX_ORDER` (1,048,576).
  - `alpha` (`?`, no unit): the shape parameter. Limits: It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial.
  - `x` (`?`, no unit): the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family.

- **Result:** `Result<(T, T), Error>`. A pair: the value and the slope, both of the same type as `x`.

- **Errors:**

  - `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `alpha` is NaN, infinite or outside its allowed range. To correct it, give finite values that are inside the limits in the table.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::gen_laguerre_l_with_derivative;
  let (value, slope) =
      gen_laguerre_l_with_derivative(3, 0.5_f64, 1.5_f64)?;
  println!("{value:.6} {slope:.6}");
  ```

  Printed result:

  ```text
  -1.000000 -0.250000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gen_laguerre_l_all`

- **In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:**

  ```rust
  pub fn gen_laguerre_l_all<T: Float>(
      alpha: T,
      x: T,
      out: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `x` (`T`, no unit): the point where you want the values. Limits: It must be finite (not NaN and not infinite).
  - `alpha` (`T`, no unit): the shape parameter. Limits: It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial.
  - `out` (`&mut [T]) -> Result<(`, no unit): the list (slice) that receives the values. Limits: The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

- **Result:** `Result<(), Error>`. Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:**

  - `Error::EmptySlice`: `out` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `alpha` is NaN, infinite or outside its allowed range. To correct it, give finite values that are inside the limits in the table.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::gen_laguerre_l_all;
  let mut out = [0.0_f64; 4];
  gen_laguerre_l_all(0.5_f64, 1.5_f64, &mut out)?;
  println!("{out:.6?}");
  ```

  Printed result:

  ```text
  [1.000000, 0.000000, -0.750000, -1.000000]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauer_c`

- **In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

- **Call:**

  ```rust
  pub fn gegenbauer_c<T: Float>(
      n: usize,
      lambda: T,
      x: T,
  ) -> Result<T, Error>;
  ```

- **Inputs:**

  - `n` (`usize`, unit count): the order of the polynomial. Limits: It must be 0 or more and at most `MAX_ORDER` (1,048,576).
  - `lambda` (`T`, no unit): the shape parameter. Limits: It must be finite, greater than -1/2 and not 0.
  - `x` (`T`, no unit): the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

- **Result:** `Result<T, Error>`. The value, as a number of the same type as `x` (`f32` or `f64`).

- **Errors:**

  - `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `lambda` is NaN, infinite or outside its allowed range. To correct it, give finite values that are inside the limits in the table.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::gegenbauer_c;
  let value = gegenbauer_c(3, 1.5_f64, 0.5_f64)?;
  println!("{value:.6}");
  ```

  Printed result:

  ```text
  -1.562500
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauer_c_with_derivative`

- **In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:**

  ```rust
  pub fn gegenbauer_c_with_derivative<T: Float>(
      n: usize,
      lambda: T,
      x: T,
  ) -> Result<(T, T), Error>;
  ```

- **Inputs:**

  - `n` (`usize, lambda: T, x: T, ) -> Result<(T`, unit count): the order of the polynomial. Limits: It must be 0 or more and at most `MAX_ORDER` (1,048,576).
  - `lambda` (`?`, no unit): the shape parameter. Limits: It must be finite, greater than -1/2 and not 0.
  - `x` (`?`, no unit): the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

- **Result:** `Result<(T, T), Error>`. A pair: the value and the slope, both of the same type as `x`.

- **Errors:**

  - `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `lambda` is NaN, infinite or outside its allowed range. To correct it, give finite values that are inside the limits in the table.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::gegenbauer_c_with_derivative;
  let (value, slope) =
      gegenbauer_c_with_derivative(3, 1.5_f64, 0.5_f64)?;
  println!("{value:.6} {slope:.6}");
  ```

  Printed result:

  ```text
  -1.562500 5.625000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauer_c_all`

- **In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:**

  ```rust
  pub fn gegenbauer_c_all<T: Float>(
      lambda: T,
      x: T,
      out: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `x` (`T`, no unit): the point where you want the values. Limits: It must be finite (not NaN and not infinite).
  - `lambda` (`T`, no unit): the shape parameter. Limits: It must be finite, greater than -1/2 and not 0.
  - `out` (`&mut [T]) -> Result<(`, no unit): the list (slice) that receives the values. Limits: The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

- **Result:** `Result<(), Error>`. Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:**

  - `Error::EmptySlice`: `out` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `lambda` is NaN, infinite or outside its allowed range. To correct it, give finite values that are inside the limits in the table.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::gegenbauer_c_all;
  let mut out = [0.0_f64; 4];
  gegenbauer_c_all(1.5_f64, 0.5_f64, &mut out)?;
  println!("{out:.6?}");
  ```

  Printed result:

  ```text
  [1.000000, 1.500000, 0.375000, -1.562500]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobi_p`

- **In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

- **Call:**

  ```rust
  pub fn jacobi_p<T: Float>(
      n: usize,
      alpha: T,
      beta: T,
      x: T,
  ) -> Result<T, Error>;
  ```

- **Inputs:**

  - `n` (`usize`, unit count): the order of the polynomial. Limits: It must be 0 or more and at most `MAX_ORDER` (1,048,576).
  - `alpha` (`T`, no unit): the first shape parameter. Limits: It must be finite and greater than -1.
  - `beta` (`T`, no unit): the second shape parameter. Limits: It must be finite and greater than -1.
  - `x` (`T`, no unit): the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

- **Result:** `Result<T, Error>`. The value, as a number of the same type as `x` (`f32` or `f64`).

- **Errors:**

  - `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `alpha` is NaN, infinite or outside its allowed range. To correct it, give finite values that are inside the limits in the table.
  - `Error::InvalidInput`: `beta` is NaN, infinite or outside its allowed range. To correct it, give finite values that are inside the limits in the table.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::jacobi_p;
  let value = jacobi_p(3, 0.5_f64, 1.0_f64, 0.5_f64)?;
  println!("{value:.6}");
  ```

  Printed result:

  ```text
  -0.616211
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobi_p_with_derivative`

- **In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:**

  ```rust
  pub fn jacobi_p_with_derivative<T: Float>(
      n: usize,
      alpha: T,
      beta: T,
      x: T,
  ) -> Result<(T, T), Error>;
  ```

- **Inputs:**

  - `n` (`usize, alpha: T, beta: T, x: T, ) -> Result<(T`, unit count): the order of the polynomial. Limits: It must be 0 or more and at most `MAX_ORDER` (1,048,576).
  - `alpha` (`?`, no unit): the first shape parameter. Limits: It must be finite and greater than -1.
  - `beta` (`?`, no unit): the second shape parameter. Limits: It must be finite and greater than -1.
  - `x` (`?`, no unit): the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

- **Result:** `Result<(T, T), Error>`. A pair: the value and the slope, both of the same type as `x`.

- **Errors:**

  - `Error::OrderTooLarge`: `n` is above `MAX_ORDER` (1,048,576). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `alpha` is NaN, infinite or outside its allowed range. To correct it, give finite values that are inside the limits in the table.
  - `Error::InvalidInput`: `beta` is NaN, infinite or outside its allowed range. To correct it, give finite values that are inside the limits in the table.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::jacobi_p_with_derivative;
  let (value, slope) =
      jacobi_p_with_derivative(3, 0.5_f64, 1.0_f64, 0.5_f64)?;
  println!("{value:.6} {slope:.6}");
  ```

  Printed result:

  ```text
  -0.616211 0.580078
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobi_p_all`

- **In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:**

  ```rust
  pub fn jacobi_p_all<T: Float>(
      alpha: T,
      beta: T,
      x: T,
      out: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `x` (`T`, no unit): the point where you want the values. Limits: It must be finite (not NaN and not infinite).
  - `alpha` (`T`, no unit): the first shape parameter. Limits: It must be finite and greater than -1.
  - `beta` (`T`, no unit): the second shape parameter. Limits: It must be finite and greater than -1.
  - `out` (`&mut [T]) -> Result<(`, no unit): the list (slice) that receives the values. Limits: The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

- **Result:** `Result<(), Error>`. Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:**

  - `Error::EmptySlice`: `out` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: `alpha` is NaN, infinite or outside its allowed range. To correct it, give finite values that are inside the limits in the table.
  - `Error::InvalidInput`: `beta` is NaN, infinite or outside its allowed range. To correct it, give finite values that are inside the limits in the table.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::jacobi_p_all;
  let mut out = [0.0_f64; 4];
  jacobi_p_all(0.5_f64, 1.0_f64, 0.5_f64, &mut out)?;
  println!("{out:.6?}");
  ```

  Printed result:

  ```text
  [1.000000, 0.625000, -0.164062, -0.616211]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `recurrence_coefficients`

- **In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

- **Call:**

  ```rust
  pub fn recurrence_coefficients<T: Float>(
      family: Family<T>,
      k: usize,
  ) -> Result<(T, T), Error>;
  ```

- **Inputs:**

  - `family` (`Family<T>, k: usize) -> Result<(T`, no unit): the family, as a `Family` value (for example `Family::Legendre` or `Family::Jacobi { alpha, beta }`). Limits: Laguerre and Jacobi need `alpha` and Jacobi needs `beta`, each finite and greater than -1. Gegenbauer needs `lambda`, finite, greater than -1/2 and not 0.
  - `k` (`?`, unit count): the step. Limits: It must be 0 or more and at most `MAX_ORDER` (1,048,576).

- **Result:** `Result<(T, T), Error>`. A pair `(alpha, beta)` of numbers of the same type as the shape parameters of `family`.

- **Errors:**

  - `Error::OrderTooLarge`: `k` is above `MAX_ORDER`. To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: A shape parameter of `family` is NaN, infinite or outside its allowed range. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::{Family, recurrence_coefficients};
  let (alpha, beta) =
      recurrence_coefficients(Family::<f64>::Legendre, 3)?;
  println!("{alpha:.6} {beta:.6}");
  ```

  Printed result:

  ```text
  0.000000 0.257143
  ```

- **Method:** It uses closed formulas for each family.

### `recurrence_table`

- **In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

- **Call:**

  ```rust
  pub fn recurrence_table<T: Float>(
      family: Family<T>,
      alpha: &mut [T],
      beta: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `family` (`Family<T>`, no unit): the family, as a `Family` value (for example `Family::Legendre` or `Family::Jacobi { alpha, beta }`). Limits: Laguerre and Jacobi need `alpha` and Jacobi needs `beta`, each finite and greater than -1. Gegenbauer needs `lambda`, finite, greater than -1/2 and not 0.
  - `alpha` (`&mut [T]`, unit recurrence units of the family): the list that receives the first number of each pair. Limits: It must have 1 or more entries, and at most 1,048,577.
  - `beta` (`&mut [T], ) -> Result<(`, unit recurrence units of the family): the list that receives the second number of each pair. Limits: It must have the same length as `alpha`.

- **Result:** `Result<(), Error>`. Nothing. On success, `alpha[k]` and `beta[k]` hold the pair for step `k`.

- **Errors:**

  - `Error::EmptySlice`: `alpha` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `alpha` has more than 1,048,577 entries. To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::LengthMismatch`: `beta` and `alpha` have different lengths. To correct it, give slices with the lengths that the table states.
  - `Error::InvalidInput`: A shape parameter of `family` is NaN, infinite or outside its allowed range. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::{Family, recurrence_table};
  let mut alpha = [0.0_f64; 4];
  let mut beta = [0.0_f64; 4];
  recurrence_table(Family::<f64>::Legendre, &mut alpha, &mut beta)?;
  println!("{alpha:.6?}");
  println!("{beta:.6?}");
  ```

  Printed result:

  ```text
  [0.000000, 0.000000, 0.000000, 0.000000]
  [2.000000, 0.333333, 0.266667, 0.257143]
  ```

- **Method:** It uses closed formulas for each family.

### `gauss_legendre`

- **In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

- **Call:**

  ```rust
  pub fn gauss_legendre<T: Float>(
      nodes: &mut [T],
      weights: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `nodes` (`&mut [T]`, no unit): the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
  - `weights` (`&mut [T]) -> Result<(`, no unit): the list that receives the weights. Limits: It must have the same length as `nodes`.

- **Result:** `Result<(), Error>`. Nothing. On success, `nodes` and `weights` hold the rule.

- **Errors:**

  - `Error::EmptySlice`: `nodes` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::LengthMismatch`: `weights` has a different length than `nodes`. To correct it, give slices with the lengths that the table states.
  - `Error::NoConvergence`: The method does not converge. To correct it, use other inputs, because the method did not reach a result.

- **Example:**

  ```rust
  use ricemath_orthopoly::gauss_legendre;
  let mut nodes = [0.0_f64; 3];
  let mut weights = [0.0_f64; 3];
  gauss_legendre(&mut nodes, &mut weights)?;
  println!("{nodes:.6?}");
  println!("{weights:.6?}");
  ```

  Printed result:

  ```text
  [-0.774597, 0.000000, 0.774597]
  [0.555556, 0.888889, 0.555556]
  ```

- **Method:** It refines each node with Newton steps on the Legendre polynomial.

### `gauss_chebyshev_t`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

- **Call:**

  ```rust
  pub fn gauss_chebyshev_t<T: Float>(
      nodes: &mut [T],
      weights: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `nodes` (`&mut [T]`, no unit): the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
  - `weights` (`&mut [T]) -> Result<(`, no unit): the list that receives the weights. Limits: It must have the same length as `nodes`.

- **Result:** `Result<(), Error>`. Nothing. On success, `nodes` and `weights` hold the rule.

- **Errors:**

  - `Error::EmptySlice`: `nodes` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::LengthMismatch`: `weights` has a different length than `nodes`. To correct it, give slices with the lengths that the table states.

- **Example:**

  ```rust
  use ricemath_orthopoly::gauss_chebyshev_t;
  let mut nodes = [0.0_f64; 3];
  let mut weights = [0.0_f64; 3];
  gauss_chebyshev_t(&mut nodes, &mut weights)?;
  println!("{nodes:.6?}");
  println!("{weights:.6?}");
  ```

  Printed result:

  ```text
  [-0.866025, 0.000000, 0.866025]
  [1.047198, 1.047198, 1.047198]
  ```

- **Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### `gauss_chebyshev_u`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

- **Call:**

  ```rust
  pub fn gauss_chebyshev_u<T: Float>(
      nodes: &mut [T],
      weights: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `nodes` (`&mut [T]`, no unit): the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
  - `weights` (`&mut [T]) -> Result<(`, no unit): the list that receives the weights. Limits: It must have the same length as `nodes`.

- **Result:** `Result<(), Error>`. Nothing. On success, `nodes` and `weights` hold the rule.

- **Errors:**

  - `Error::EmptySlice`: `nodes` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::LengthMismatch`: `weights` has a different length than `nodes`. To correct it, give slices with the lengths that the table states.

- **Example:**

  ```rust
  use ricemath_orthopoly::gauss_chebyshev_u;
  let mut nodes = [0.0_f64; 3];
  let mut weights = [0.0_f64; 3];
  gauss_chebyshev_u(&mut nodes, &mut weights)?;
  println!("{nodes:.6?}");
  println!("{weights:.6?}");
  ```

  Printed result:

  ```text
  [-0.707107, 0.000000, 0.707107]
  [0.392699, 0.785398, 0.392699]
  ```

- **Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### `gauss_lobatto_legendre`

- **In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

- **Call:**

  ```rust
  pub fn gauss_lobatto_legendre<T: Float>(
      nodes: &mut [T],
      weights: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `nodes` (`&mut [T]`, no unit): the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. It needs at least 2 nodes.
  - `weights` (`&mut [T], ) -> Result<(`, no unit): the list that receives the weights. Limits: It must have the same length as `nodes`.

- **Result:** `Result<(), Error>`. Nothing. On success, `nodes` and `weights` hold the rule.

- **Errors:**

  - `Error::EmptySlice`: `nodes` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::LengthMismatch`: `weights` has a different length than `nodes`. To correct it, give slices with the lengths that the table states.
  - `Error::InvalidInput`: `nodes` has exactly 1 entry. To correct it, give finite values that are inside the limits in the table.
  - `Error::NoConvergence`: The Newton steps do not converge in 64 steps. Then the outputs may be partly written. To correct it, use other inputs, because the method did not reach a result.

- **Example:**

  ```rust
  use ricemath_orthopoly::gauss_lobatto_legendre;
  let mut nodes = [0.0_f64; 4];
  let mut weights = [0.0_f64; 4];
  gauss_lobatto_legendre(&mut nodes, &mut weights)?;
  println!("{nodes:.6?}");
  println!("{weights:.6?}");
  ```

  Printed result:

  ```text
  [-1.000000, -0.447214, 0.447214, 1.000000]
  [0.166667, 0.833333, 0.833333, 0.166667]
  ```

- **Method:** It finds the inner nodes with Newton steps on the slope of a Legendre polynomial.

### `gauss_radau_legendre`

- **In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

- **Call:**

  ```rust
  pub fn gauss_radau_legendre<T: Float>(
      nodes: &mut [T],
      weights: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `nodes` (`&mut [T]`, no unit): the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. One node is allowed.
  - `weights` (`&mut [T]) -> Result<(`, no unit): the list that receives the weights. Limits: It must have the same length as `nodes`.

- **Result:** `Result<(), Error>`. Nothing. On success, `nodes` and `weights` hold the rule.

- **Errors:**

  - `Error::EmptySlice`: `nodes` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::LengthMismatch`: `weights` has a different length than `nodes`. To correct it, give slices with the lengths that the table states.
  - `Error::NoConvergence`: The Newton steps do not converge in 64 steps. Then the outputs may be partly written. To correct it, use other inputs, because the method did not reach a result.

- **Example:**

  ```rust
  use ricemath_orthopoly::gauss_radau_legendre;
  let mut nodes = [0.0_f64; 3];
  let mut weights = [0.0_f64; 3];
  gauss_radau_legendre(&mut nodes, &mut weights)?;
  println!("{nodes:.6?}");
  println!("{weights:.6?}");
  ```

  Printed result:

  ```text
  [-1.000000, -0.289898, 0.689898]
  [0.222222, 1.024972, 0.752806]
  ```

- **Method:** It finds the other nodes with Newton steps on a mix of two Legendre polynomials.

### `gauss_hermite`

- **In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

- **Call:**

  ```rust
  pub fn gauss_hermite<T: Float>(
      nodes: &mut [T],
      weights: &mut [T],
      work: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `nodes` (`&mut [T]`, no unit): the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
  - `weights` (`&mut [T]`, no unit): the list that receives the weights. Limits: It must have the same length as `nodes`.
  - `work` (`&mut [T], ) -> Result<(`, no unit): scratch space that the function overwrites. Limits: It must have the same length as `nodes`.

- **Result:** `Result<(), Error>`. Nothing. On success, `nodes` and `weights` hold the rule.

- **Errors:**

  - `Error::EmptySlice`: `nodes` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::LengthMismatch`: `weights` or `work` has a different length than `nodes`. To correct it, give slices with the lengths that the table states.
  - `Error::NoConvergence`: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. To correct it, use other inputs, because the method did not reach a result.

- **Example:**

  ```rust
  use ricemath_orthopoly::gauss_hermite;
  let mut nodes = [0.0_f64; 3];
  let mut weights = [0.0_f64; 3];
  let mut work = [0.0_f64; 3];
  gauss_hermite(&mut nodes, &mut weights, &mut work)?;
  println!("{nodes:.6?}");
  println!("{weights:.6?}");
  ```

  Printed result:

  ```text
  [-1.224745, 0.000000, 1.224745]
  [0.295409, 1.181636, 0.295409]
  ```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_hermite_e`

- **In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

- **Call:**

  ```rust
  pub fn gauss_hermite_e<T: Float>(
      nodes: &mut [T],
      weights: &mut [T],
      work: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `nodes` (`&mut [T]`, no unit): the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
  - `weights` (`&mut [T]`, no unit): the list that receives the weights. Limits: It must have the same length as `nodes`.
  - `work` (`&mut [T], ) -> Result<(`, no unit): scratch space that the function overwrites. Limits: It must have the same length as `nodes`.

- **Result:** `Result<(), Error>`. Nothing. On success, `nodes` and `weights` hold the rule.

- **Errors:**

  - `Error::EmptySlice`: `nodes` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::LengthMismatch`: `weights` or `work` has a different length than `nodes`. To correct it, give slices with the lengths that the table states.
  - `Error::NoConvergence`: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. To correct it, use other inputs, because the method did not reach a result.

- **Example:**

  ```rust
  use ricemath_orthopoly::gauss_hermite_e;
  let mut nodes = [0.0_f64; 3];
  let mut weights = [0.0_f64; 3];
  let mut work = [0.0_f64; 3];
  gauss_hermite_e(&mut nodes, &mut weights, &mut work)?;
  println!("{nodes:.6?}");
  println!("{weights:.6?}");
  ```

  Printed result:

  ```text
  [-1.732051, 0.000000, 1.732051]
  [0.417771, 1.671086, 0.417771]
  ```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_laguerre`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

- **Call:**

  ```rust
  pub fn gauss_laguerre<T: Float>(
      nodes: &mut [T],
      weights: &mut [T],
      work: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `nodes` (`&mut [T]`, no unit): the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
  - `weights` (`&mut [T]`, no unit): the list that receives the weights. Limits: It must have the same length as `nodes`.
  - `work` (`&mut [T], ) -> Result<(`, no unit): scratch space that the function overwrites. Limits: It must have the same length as `nodes`.

- **Result:** `Result<(), Error>`. Nothing. On success, `nodes` and `weights` hold the rule.

- **Errors:**

  - `Error::EmptySlice`: `nodes` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::LengthMismatch`: `weights` or `work` has a different length than `nodes`. To correct it, give slices with the lengths that the table states.
  - `Error::NoConvergence`: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. To correct it, use other inputs, because the method did not reach a result.

- **Example:**

  ```rust
  use ricemath_orthopoly::gauss_laguerre;
  let mut nodes = [0.0_f64; 3];
  let mut weights = [0.0_f64; 3];
  let mut work = [0.0_f64; 3];
  gauss_laguerre(&mut nodes, &mut weights, &mut work)?;
  println!("{nodes:.6?}");
  println!("{weights:.6?}");
  ```

  Printed result:

  ```text
  [0.415775, 2.294280, 6.289945]
  [0.711093, 0.278518, 0.010389]
  ```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_gen_laguerre`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

- **Call:**

  ```rust
  pub fn gauss_gen_laguerre<T: Float>(
      alpha: T,
      nodes: &mut [T],
      weights: &mut [T],
      work: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `alpha` (`T`, no unit): the shape parameter. Limits: It must be finite and greater than -1.
  - `nodes` (`&mut [T]`, no unit): the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
  - `weights` (`&mut [T]`, no unit): the list that receives the weights. Limits: It must have the same length as `nodes`.
  - `work` (`&mut [T], ) -> Result<(`, no unit): scratch space that the function overwrites. Limits: It must have the same length as `nodes`.

- **Result:** `Result<(), Error>`. Nothing. On success, `nodes` and `weights` hold the rule.

- **Errors:**

  - `Error::EmptySlice`: `nodes` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::LengthMismatch`: `weights` or `work` has a different length than `nodes`. To correct it, give slices with the lengths that the table states.
  - `Error::InvalidInput`: `alpha` is NaN, infinite or outside its allowed range. To correct it, give finite values that are inside the limits in the table.
  - `Error::NoConvergence`: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. To correct it, use other inputs, because the method did not reach a result.

- **Example:**

  ```rust
  use ricemath_orthopoly::gauss_gen_laguerre;
  let mut nodes = [0.0_f64; 3];
  let mut weights = [0.0_f64; 3];
  let mut work = [0.0_f64; 3];
  gauss_gen_laguerre(0.5_f64, &mut nodes, &mut weights, &mut work)?;
  println!("{nodes:.6?}");
  println!("{weights:.6?}");
  ```

  Printed result:

  ```text
  [0.666326, 2.800775, 7.032899]
  [0.567186, 0.305372, 0.013669]
  ```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_gegenbauer`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

- **Call:**

  ```rust
  pub fn gauss_gegenbauer<T: Float>(
      lambda: T,
      nodes: &mut [T],
      weights: &mut [T],
      work: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `lambda` (`T`, no unit): the shape parameter. Limits: It must be finite, greater than -1/2 and not 0.
  - `nodes` (`&mut [T]`, no unit): the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
  - `weights` (`&mut [T]`, no unit): the list that receives the weights. Limits: It must have the same length as `nodes`.
  - `work` (`&mut [T], ) -> Result<(`, no unit): scratch space that the function overwrites. Limits: It must have the same length as `nodes`.

- **Result:** `Result<(), Error>`. Nothing. On success, `nodes` and `weights` hold the rule.

- **Errors:**

  - `Error::EmptySlice`: `nodes` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::LengthMismatch`: `weights` or `work` has a different length than `nodes`. To correct it, give slices with the lengths that the table states.
  - `Error::InvalidInput`: `lambda` is NaN, infinite or outside its allowed range. To correct it, give finite values that are inside the limits in the table.
  - `Error::NoConvergence`: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. To correct it, use other inputs, because the method did not reach a result.

- **Example:**

  ```rust
  use ricemath_orthopoly::gauss_gegenbauer;
  let mut nodes = [0.0_f64; 3];
  let mut weights = [0.0_f64; 3];
  let mut work = [0.0_f64; 3];
  gauss_gegenbauer(1.5_f64, &mut nodes, &mut weights, &mut work)?;
  println!("{nodes:.6?}");
  println!("{weights:.6?}");
  ```

  Printed result:

  ```text
  [-0.654654, 0.000000, 0.654654]
  [0.311111, 0.711111, 0.311111]
  ```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_jacobi`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

- **Call:**

  ```rust
  pub fn gauss_jacobi<T: Float>(
      alpha: T,
      beta: T,
      nodes: &mut [T],
      weights: &mut [T],
      work: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `alpha` (`T`, no unit): the first shape parameter. Limits: It must be finite and greater than -1.
  - `beta` (`T`, no unit): the second shape parameter. Limits: It must be finite and greater than -1.
  - `nodes` (`&mut [T]`, no unit): the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
  - `weights` (`&mut [T]`, no unit): the list that receives the weights. Limits: It must have the same length as `nodes`.
  - `work` (`&mut [T], ) -> Result<(`, no unit): scratch space that the function overwrites. Limits: It must have the same length as `nodes`.

- **Result:** `Result<(), Error>`. Nothing. On success, `nodes` and `weights` hold the rule.

- **Errors:**

  - `Error::EmptySlice`: `nodes` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::LengthMismatch`: `weights` or `work` has a different length than `nodes`. To correct it, give slices with the lengths that the table states.
  - `Error::InvalidInput`: `alpha` or `beta` is NaN, infinite or outside its allowed range. To correct it, give finite values that are inside the limits in the table.
  - `Error::NoConvergence`: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. To correct it, use other inputs, because the method did not reach a result.

- **Example:**

  ```rust
  use ricemath_orthopoly::gauss_jacobi;
  let mut nodes = [0.0_f64; 3];
  let mut weights = [0.0_f64; 3];
  let mut work = [0.0_f64; 3];
  gauss_jacobi(0.5_f64, 1.0_f64, &mut nodes, &mut weights, &mut work)?;
  println!("{nodes:.6?}");
  println!("{weights:.6?}");
  ```

  Printed result:

  ```text
  [-0.619129, 0.082837, 0.736291]
  [0.288662, 0.771184, 0.448648]
  ```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_from_recurrence`

- **In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

- **Call:**

  ```rust
  pub fn gauss_from_recurrence<T: Float>(
      alpha: &[T],
      beta: &[T],
      nodes: &mut [T],
      weights: &mut [T],
      work: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `alpha` (`&[T]`, unit node units): the first number of each recurrence pair. Limits: It has the unit of your variable. Each entry must be finite.
  - `beta` (`&[T]`, unit squared node units (`beta[0]`: measure units)): the second number of each recurrence pair. Limits: Entry 0 is the total mass; it sets the unit of the weights. Each entry must be finite and greater than 0. Give the monic form, not the orthonormal form.

- **Result:** `Result<(), Error>`. Nothing. On success, `nodes` and `weights` hold the rule.

- **Errors:**

  - `Error::EmptySlice`: `alpha` (the first list) is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: The length is above 1,048,576. To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::LengthMismatch`: The five lists have different lengths. To correct it, give slices with the lengths that the table states.
  - `Error::InvalidInput`: An entry of `alpha` is NaN or infinite, or an entry of `beta` is NaN, infinite or not above 0. To correct it, give finite values that are inside the limits in the table.
  - `Error::LengthMismatch`: The method uses more than 30 times the length of QL sweeps, a value overflows, or a node or weight cannot be stored. To correct it, give slices with the lengths that the table states.

- **Example:**

  ```rust
  use ricemath_orthopoly::{
      Family, gauss_from_recurrence, recurrence_table,
  };
  let mut alpha = [0.0_f64; 3];
  let mut beta = [0.0_f64; 3];
  recurrence_table(Family::<f64>::Legendre, &mut alpha, &mut beta)?;
  let mut nodes = [0.0_f64; 3];
  let mut weights = [0.0_f64; 3];
  let mut work = [0.0_f64; 3];
  gauss_from_recurrence(
      &alpha,
      &beta,
      &mut nodes,
      &mut weights,
      &mut work,
  )?;
  println!("{nodes:.6?}");
  println!("{weights:.6?}");
  ```

  Printed result:

  ```text
  [-0.774597, 0.000000, 0.774597]
  [0.555556, 0.888889, 0.555556]
  ```

- **Method:** It finds the nodes as the eigenvalues of a small matrix that the coefficients make (Golub–Welsch method).

### `chebyshev_series`

- **In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

- **Call:**

  ```rust
  pub fn chebyshev_series<T: Float>(
      coeffs: &[T],
      x: T,
  ) -> Result<T, Error>;
  ```

- **Inputs:**

  - `coeffs` (`&[T]`, unit result units): the factor of each polynomial; entry `k` goes with order `k`. Limits: They have the unit of the curve. It must have 1 or more entries. Each entry must be finite.
  - `x` (`T`, no unit): the point. Limits: It must be finite. The accuracy limits hold for `x` from -1 to 1.

- **Result:** `Result<T, Error>`. The value of the sum, as a number of the same type as `x`.

- **Errors:**

  - `Error::EmptySlice`: `coeffs` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `coeffs` has more than 1,048,577 entries. To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: An entry of `coeffs` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::chebyshev_series;
  let coeffs = [1.0_f64, 2.0, 3.0];
  let value = chebyshev_series(&coeffs, 0.5_f64)?;
  println!("{value:.6}");
  ```

  Printed result:

  ```text
  0.500000
  ```

- **Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### `legendre_series`

- **In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

- **Call:**

  ```rust
  pub fn legendre_series<T: Float>(
      coeffs: &[T],
      x: T,
  ) -> Result<T, Error>;
  ```

- **Inputs:**

  - `coeffs` (`&[T]`, unit result units): the factor of each polynomial; entry `k` goes with order `k`. Limits: They have the unit of the curve. It must have 1 or more entries. Each entry must be finite.
  - `x` (`T`, no unit): the point. Limits: It must be finite. The accuracy limits hold for `x` from -1 to 1.

- **Result:** `Result<T, Error>`. The value of the sum, as a number of the same type as `x`.

- **Errors:**

  - `Error::EmptySlice`: `coeffs` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `coeffs` has more than 1,048,577 entries. To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::InvalidInput`: An entry of `coeffs` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.
  - `Error::InvalidInput`: `x` is NaN or infinite. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::legendre_series;
  let coeffs = [1.0_f64, 2.0, 3.0];
  let value = legendre_series(&coeffs, 0.5_f64)?;
  println!("{value:.6}");
  ```

  Printed result:

  ```text
  1.625000
  ```

- **Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### `stieltjes`

- **In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

- **Call:**

  ```rust
  pub fn stieltjes<T: Float>(
      nodes: &[T],
      weights: &[T],
      alpha: &mut [T],
      beta: &mut [T],
      work: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `nodes` (`&[T]`, unit node units (your variable)): the points, `N` of them, in the unit of your variable. Limits: Each must be finite. `N` is from 1 to 1,048,576.
  - `weights` (`&[T]`, unit measure units (mass)): the mass of each point, `N` of them. Limits: Each must be finite and greater than 0.
  - `alpha` (`&mut [T]`, unit recurrence units): lists that receive the coefficients. Limits: They must have the same length, from 1 up to `N`.
  - `beta` (`&mut [T]`, unit recurrence units): lists that receive the coefficients. Limits: They must have the same length, from 1 up to `N`.
  - `work` (`&mut [T], ) -> Result<(`, no unit): scratch space of exactly 2 times `N` entries. Limits: none.

- **Result:** `Result<(), Error>`. Nothing. On success, `alpha` and `beta` hold the coefficients. `beta[0]` is the total mass.

- **Errors:**

  - `Error::EmptySlice`: `nodes` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::LengthMismatch`: `weights`, `alpha`, `beta` or `work` has a wrong length. To correct it, give slices with the lengths that the table states.
  - `Error::InvalidInput`: A node is NaN or infinite, or a weight is NaN, infinite or not above 0. To correct it, give finite values that are inside the limits in the table.
  - `Error::NoConvergence`: A residual norm is not above 0 or is not finite. This happens when there are too few different points. To correct it, use other inputs, because the method did not reach a result.

- **Example:**

  ```rust
  use ricemath_orthopoly::stieltjes;
  let nodes = [0.0_f64, 1.0, 2.0, 3.0];
  let weights = [1.0_f64; 4];
  let mut alpha = [0.0_f64; 3];
  let mut beta = [0.0_f64; 3];
  let mut work = [0.0_f64; 8];
  stieltjes(&nodes, &weights, &mut alpha, &mut beta, &mut work)?;
  println!("{alpha:.6?}");
  println!("{beta:.6?}");
  ```

  Printed result:

  ```text
  [1.500000, 1.500000, 1.500000]
  [4.000000, 1.250000, 0.800000]
  ```

- **Method:** It builds each polynomial from the two before it and measures its size with the weights (the discrete Stieltjes procedure).

### `lanczos`

- **In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

- **Call:**

  ```rust
  pub fn lanczos<T: Float>(
      nodes: &[T],
      weights: &[T],
      alpha: &mut [T],
      beta: &mut [T],
      work: &mut [T],
  ) -> Result<(), Error>;
  ```

- **Inputs:**

  - `nodes` (`&[T]`, unit node units (your variable)): the points, `N` of them, in the unit of your variable. Limits: Each must be finite. `N` is from 1 to 1,048,576.
  - `weights` (`&[T]`, unit measure units (mass)): the mass of each point, `N` of them. Limits: Each must be finite and greater than 0.
  - `alpha` (`&mut [T]`, unit recurrence units): lists that receive the coefficients. Limits: They must have the same length, from 1 up to `N`.
  - `beta` (`&mut [T]`, unit recurrence units): lists that receive the coefficients. Limits: They must have the same length, from 1 up to `N`.
  - `work` (`&mut [T], ) -> Result<(`, no unit): scratch space of exactly 2 times `N` entries. Limits: none.

- **Result:** `Result<(), Error>`. Nothing. On success, `alpha` and `beta` hold the coefficients. `beta[0]` is the total mass.

- **Errors:**

  - `Error::EmptySlice`: `nodes` is empty. To correct it, give a slice with at least one entry.
  - `Error::OrderTooLarge`: `nodes` has more than 1,048,576 entries. To correct it, use an order or length of at most `MAX_ORDER`.
  - `Error::LengthMismatch`: `weights`, `alpha`, `beta` or `work` has a wrong length. To correct it, give slices with the lengths that the table states.
  - `Error::InvalidInput`: A node is NaN or infinite, or a weight is NaN, infinite or not above 0. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::lanczos;
  let nodes = [0.0_f64, 1.0, 2.0, 3.0];
  let weights = [1.0_f64; 4];
  let mut alpha = [0.0_f64; 3];
  let mut beta = [0.0_f64; 3];
  let mut work = [0.0_f64; 8];
  lanczos(&nodes, &weights, &mut alpha, &mut beta, &mut work)?;
  println!("{alpha:.6?}");
  println!("{beta:.6?}");
  ```

  Printed result:

  ```text
  [1.500000, 1.500000, 1.500000]
  [4.000000, 1.250000, 0.800000]
  ```

- **Method:** It turns the problem into a matrix and reduces it with plane rotations (the Lanczos method).

### `Family::check`

- **In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

- **Call:**

  ```rust
  impl<T: Float> Family<T> {
      pub fn check(&self) -> Result<(), Error>;
  }
  ```

- **Inputs:**

  - `self` (`&self`, no unit): the family. Limits: Laguerre and Jacobi need `alpha` greater than -1, and Jacobi needs `beta` greater than -1. Gegenbauer needs `lambda` greater than -1/2 and not 0. All must be finite.

- **Result:** `Result<(), Error>`. Nothing on success.

- **Errors:**

  - `Error::InvalidInput`: A shape parameter is NaN, infinite or outside its allowed range. To correct it, give finite values that are inside the limits in the table.

- **Example:**

  ```rust
  use ricemath_orthopoly::Family;
  let family = Family::Jacobi { alpha: 0.5_f64, beta: 1.0 };
  family.check()?;
  println!("the family is allowed");
  ```

  Printed result:

  ```text
  the family is allowed
  ```

- **Method:** It compares each parameter with its bound.

### `Family::support`

- **In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

- **Call:**

  ```rust
  impl<T: Float> Family<T> {
      pub fn support(&self) -> (T, T);
  }
  ```

- **Inputs:**

  - `self` (`&self`, no unit): the family. Limits: none.

- **Result:** `(T, T)`. A pair with the low end and the high end of the range. An end can be infinite.

- **Errors:**

  - None. This function gives no error.

- **Example:**

  ```rust
  use ricemath_orthopoly::Family;
  let (low, high) = Family::<f64>::Laguerre { alpha: 0.5 }.support();
  println!("{low} {high}");
  ```

  Printed result:

  ```text
  0 inf
  ```

- **Method:** It reads the range from a table of families.

### `Family::is_symmetric`

- **In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

- **Call:**

  ```rust
  impl<T: Float> Family<T> {
      pub fn is_symmetric(&self) -> bool;
  }
  ```

- **Inputs:**

  - `self` (`&self`, no unit): the family. Limits: none.

- **Result:** `bool`. `true` or `false`.

- **Errors:**

  - None. This function gives no error.

- **Example:**

  ```rust
  use ricemath_orthopoly::Family;
  println!("{}", Family::<f64>::HermiteH.is_symmetric());
  println!("{}", Family::<f64>::Laguerre { alpha: 0.5 }.is_symmetric());
  ```

  Printed result:

  ```text
  true
  false
  ```

- **Method:** It reads the answer from a table of families.

## Uncertain numbers

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/guide/numbers-with-an-uncertainty.md) for a plain and an uncertain call side by side. Each function of this part takes numbers with an uncertainty: one `Measured` value (a number and its standard deviation) for each real input, in the order of the plain call. The plain call is not changed. The standard deviation of the result follows from the exact partial derivatives; a standard deviation of 0 marks an exact input. A `near_limit` warning never stops the result, and an output that cannot be given is marked unavailable with a reason. No polynomial here has a jump: each one is smooth in every input, so the only unavailable output is an overflow of the recurrence. The `Measured` type is the one that all ricemath libraries share (`ricemath_core::measured`), so a measured value from one library goes into another with no conversion.
### chebyshev_t_u

**In plain words:** Tells you the value of `chebyshev_t` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`chebyshev_t`](#chebyshev_t) when the inputs are exact. Use [`chebyshev_t_propagate`](#chebyshev_t_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value with its standard deviation and an optional warning.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### chebyshev_t_propagate

**In plain words:** Tells you the value of `chebyshev_t` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`chebyshev_t`](#chebyshev_t) when the inputs are exact. Use [`chebyshev_t_u`](#chebyshev_t_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### chebyshev_t_with_derivative_u

**In plain words:** Tells you the value and the slope of `chebyshev_t_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`chebyshev_t_with_derivative`](#chebyshev_t_with_derivative) when the inputs are exact. Use [`chebyshev_t_with_derivative_propagate`](#chebyshev_t_with_derivative_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### chebyshev_t_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `chebyshev_t_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`chebyshev_t_with_derivative`](#chebyshev_t_with_derivative) when the inputs are exact. Use [`chebyshev_t_with_derivative_u`](#chebyshev_t_with_derivative_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### chebyshev_u_with_derivative_u

**In plain words:** Tells you the value and the slope of `chebyshev_u_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`chebyshev_u_with_derivative`](#chebyshev_u_with_derivative) when the inputs are exact. Use [`chebyshev_u_with_derivative_propagate`](#chebyshev_u_with_derivative_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### chebyshev_u_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `chebyshev_u_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`chebyshev_u_with_derivative`](#chebyshev_u_with_derivative) when the inputs are exact. Use [`chebyshev_u_with_derivative_u`](#chebyshev_u_with_derivative_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### gegenbauer_c_u

**In plain words:** Tells you the value of `gegenbauer_c` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The input `lambda` gives the `near_limit` warning when `lambda` minus two standard deviations reaches -0.5, or when `lambda` is within two standard deviations of 0 (a corner: the polynomial is smooth there, so the step is 0 and the standard deviation is the one of the smooth continuation).

**How it fits:** Choose [`gegenbauer_c`](#gegenbauer_c) when the inputs are exact. Use [`gegenbauer_c_propagate`](#gegenbauer_c_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`lambda`**: the parameter of the Gegenbauer family. It must be above -0.5 and not 0; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value with its standard deviation and an optional warning.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### gegenbauer_c_propagate

**In plain words:** Tells you the value of `gegenbauer_c` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The input `lambda` gives the `near_limit` warning when `lambda` minus two standard deviations reaches -0.5, or when `lambda` is within two standard deviations of 0 (a corner: the polynomial is smooth there, so the step is 0 and the standard deviation is the one of the smooth continuation).

**How it fits:** Choose [`gegenbauer_c`](#gegenbauer_c) when the inputs are exact. Use [`gegenbauer_c_u`](#gegenbauer_c_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`lambda`**: the parameter of the Gegenbauer family. It must be above -0.5 and not 0; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### gegenbauer_c_with_derivative_u

**In plain words:** Tells you the value and the slope of `gegenbauer_c_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The input `lambda` gives the `near_limit` warning when `lambda` minus two standard deviations reaches -0.5, or when `lambda` is within two standard deviations of 0 (a corner: the polynomial is smooth there, so the step is 0 and the standard deviation is the one of the smooth continuation).

**How it fits:** Choose [`gegenbauer_c_with_derivative`](#gegenbauer_c_with_derivative) when the inputs are exact. Use [`gegenbauer_c_with_derivative_propagate`](#gegenbauer_c_with_derivative_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`lambda`**: the parameter of the Gegenbauer family. It must be above -0.5 and not 0; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### gegenbauer_c_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `gegenbauer_c_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The input `lambda` gives the `near_limit` warning when `lambda` minus two standard deviations reaches -0.5, or when `lambda` is within two standard deviations of 0 (a corner: the polynomial is smooth there, so the step is 0 and the standard deviation is the one of the smooth continuation).

**How it fits:** Choose [`gegenbauer_c_with_derivative`](#gegenbauer_c_with_derivative) when the inputs are exact. Use [`gegenbauer_c_with_derivative_u`](#gegenbauer_c_with_derivative_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`lambda`**: the parameter of the Gegenbauer family. It must be above -0.5 and not 0; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### hermite_h_u

**In plain words:** Tells you the value of `hermite_h` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`hermite_h`](#hermite_h) when the inputs are exact. Use [`hermite_h_propagate`](#hermite_h_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value with its standard deviation and an optional warning.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### hermite_h_propagate

**In plain words:** Tells you the value of `hermite_h` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`hermite_h`](#hermite_h) when the inputs are exact. Use [`hermite_h_u`](#hermite_h_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### hermite_h_with_derivative_u

**In plain words:** Tells you the value and the slope of `hermite_h_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`hermite_h_with_derivative`](#hermite_h_with_derivative) when the inputs are exact. Use [`hermite_h_with_derivative_propagate`](#hermite_h_with_derivative_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### hermite_h_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `hermite_h_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`hermite_h_with_derivative`](#hermite_h_with_derivative) when the inputs are exact. Use [`hermite_h_with_derivative_u`](#hermite_h_with_derivative_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### hermite_he_u

**In plain words:** Tells you the value of `hermite_he` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`hermite_he`](#hermite_he) when the inputs are exact. Use [`hermite_he_propagate`](#hermite_he_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value with its standard deviation and an optional warning.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### hermite_he_propagate

**In plain words:** Tells you the value of `hermite_he` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`hermite_he`](#hermite_he) when the inputs are exact. Use [`hermite_he_u`](#hermite_he_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### hermite_he_with_derivative_u

**In plain words:** Tells you the value and the slope of `hermite_he_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`hermite_he_with_derivative`](#hermite_he_with_derivative) when the inputs are exact. Use [`hermite_he_with_derivative_propagate`](#hermite_he_with_derivative_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### hermite_he_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `hermite_he_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`hermite_he_with_derivative`](#hermite_he_with_derivative) when the inputs are exact. Use [`hermite_he_with_derivative_u`](#hermite_he_with_derivative_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### jacobi_p_u

**In plain words:** Tells you the value of `jacobi_p` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The inputs `alpha` and `beta` give the `near_limit` warning, naming the input, when its value minus two standard deviations reaches -1.

**How it fits:** Choose [`jacobi_p`](#jacobi_p) when the inputs are exact. Use [`jacobi_p_propagate`](#jacobi_p_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`alpha`**: the parameter of the family. It must be above -1; give its standard deviation too.
- **`beta`**: the second parameter of the Jacobi family. It must be above -1; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value with its standard deviation and an optional warning.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### jacobi_p_propagate

**In plain words:** Tells you the value of `jacobi_p` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The inputs `alpha` and `beta` give the `near_limit` warning, naming the input, when its value minus two standard deviations reaches -1.

**How it fits:** Choose [`jacobi_p`](#jacobi_p) when the inputs are exact. Use [`jacobi_p_u`](#jacobi_p_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`alpha`**: the parameter of the family. It must be above -1; give its standard deviation too.
- **`beta`**: the second parameter of the Jacobi family. It must be above -1; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### recurrence_coefficients_u

**In plain words:** Tells you the two recurrence numbers `alpha_k` and `beta_k` of `recurrence_coefficients` for family parameters with an uncertainty, together with the uncertainty of each result. Use it when a parameter of the family is a measured number.

**More detail:** Give the family with each parameter as one `Measured` pair; the index `k` and the kind of family stay exact. Each value has the same bits as the plain result. The standard deviation comes from the exact first derivatives of the closed formulas, including the weight integral at `beta_0`. For the Jacobi family with `alpha` equal to `beta`, the plain call gives exactly 0 for `alpha_k`; the uncertainty keeps the slope of the smooth formula on both sides. A parameter within two standard deviations of its limit gives the `near_limit` warning.

**How it fits:** Choose [`recurrence_coefficients`](#recurrence_coefficients) when the parameters are exact. Use [`recurrence_coefficients_propagate`](#recurrence_coefficients_propagate) for the gradient and correlations.

**Inputs:**

- **`family`**: the family, with a `Measured` value for each parameter it has.
- **`k`**: the index of the step, a whole number from 0 to `MAX_ORDER`. It stays exact.

**Result:** The result holds `alpha` and `beta`, each with its value, its standard deviation and an optional warning.

**It fails when:**

- The plain call refuses its input, for example when `lambda` is 0.
- A standard deviation is negative, infinite or NaN.
- Both outputs are unavailable because the result is not finite.

**Method:** It differentiates the closed formulas once and combines the partial derivatives.
### recurrence_coefficients_propagate

**In plain words:** Tells you `alpha_k` and `beta_k` with their uncertainty and the full gradient. Use it when the two family parameters are correlated or when you need the partial derivatives.

**More detail:** It takes the two parameters of the family, `a` and `b`, as plain family values, one standard deviation for each, and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. A parameter that the family does not use has gradient 0 and adds nothing. The value has the same bits as the plain result.

**How it fits:** Choose [`recurrence_coefficients`](#recurrence_coefficients) when the parameters are exact. Use [`recurrence_coefficients_u`](#recurrence_coefficients_u) for the call without a matrix.

**Inputs:**

- **`family`**: the family with the values of its parameters.
- **`k`**: the index of the step, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`std_devs`**: the standard deviation of each of the two parameters, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds `alpha` and `beta`, each with its value, its standard deviation, an optional warning and a gradient with one partial derivative for each of the two parameters.

**It fails when:**

- The plain call refuses its input, for example when `lambda` is 0.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Both outputs are unavailable because the result is not finite.

**Method:** It differentiates the closed formulas once and combines the partial derivatives.
### jacobi_p_with_derivative_u

**In plain words:** Tells you the value and the slope of `jacobi_p_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The inputs `alpha` and `beta` give the `near_limit` warning, naming the input, when its value minus two standard deviations reaches -1.

**How it fits:** Choose [`jacobi_p_with_derivative`](#jacobi_p_with_derivative) when the inputs are exact. Use [`jacobi_p_with_derivative_propagate`](#jacobi_p_with_derivative_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`alpha`**: the parameter of the family. It must be above -1; give its standard deviation too.
- **`beta`**: the second parameter of the Jacobi family. It must be above -1; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### jacobi_p_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `jacobi_p_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The inputs `alpha` and `beta` give the `near_limit` warning, naming the input, when its value minus two standard deviations reaches -1.

**How it fits:** Choose [`jacobi_p_with_derivative`](#jacobi_p_with_derivative) when the inputs are exact. Use [`jacobi_p_with_derivative_u`](#jacobi_p_with_derivative_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`alpha`**: the parameter of the family. It must be above -1; give its standard deviation too.
- **`beta`**: the second parameter of the Jacobi family. It must be above -1; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### laguerre_l_u

**In plain words:** Tells you the value of `laguerre_l` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`laguerre_l`](#laguerre_l) when the inputs are exact. Use [`laguerre_l_propagate`](#laguerre_l_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value with its standard deviation and an optional warning.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### laguerre_l_propagate

**In plain words:** Tells you the value of `laguerre_l` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`laguerre_l`](#laguerre_l) when the inputs are exact. Use [`laguerre_l_u`](#laguerre_l_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### laguerre_l_with_derivative_u

**In plain words:** Tells you the value and the slope of `laguerre_l_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`laguerre_l_with_derivative`](#laguerre_l_with_derivative) when the inputs are exact. Use [`laguerre_l_with_derivative_propagate`](#laguerre_l_with_derivative_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### laguerre_l_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `laguerre_l_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`laguerre_l_with_derivative`](#laguerre_l_with_derivative) when the inputs are exact. Use [`laguerre_l_with_derivative_u`](#laguerre_l_with_derivative_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### gen_laguerre_l_u

**In plain words:** Tells you the value of `gen_laguerre_l` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The input `alpha` gives the `near_limit` warning when `alpha` minus two standard deviations reaches -1.

**How it fits:** Choose [`gen_laguerre_l`](#gen_laguerre_l) when the inputs are exact. Use [`gen_laguerre_l_propagate`](#gen_laguerre_l_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`alpha`**: the parameter of the family. It must be above -1; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value with its standard deviation and an optional warning.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### gen_laguerre_l_propagate

**In plain words:** Tells you the value of `gen_laguerre_l` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The input `alpha` gives the `near_limit` warning when `alpha` minus two standard deviations reaches -1.

**How it fits:** Choose [`gen_laguerre_l`](#gen_laguerre_l) when the inputs are exact. Use [`gen_laguerre_l_u`](#gen_laguerre_l_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`alpha`**: the parameter of the family. It must be above -1; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### gen_laguerre_l_with_derivative_u

**In plain words:** Tells you the value and the slope of `gen_laguerre_l_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The input `alpha` gives the `near_limit` warning when `alpha` minus two standard deviations reaches -1.

**How it fits:** Choose [`gen_laguerre_l_with_derivative`](#gen_laguerre_l_with_derivative) when the inputs are exact. Use [`gen_laguerre_l_with_derivative_propagate`](#gen_laguerre_l_with_derivative_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`alpha`**: the parameter of the family. It must be above -1; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### gen_laguerre_l_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `gen_laguerre_l_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. The input `alpha` gives the `near_limit` warning when `alpha` minus two standard deviations reaches -1.

**How it fits:** Choose [`gen_laguerre_l_with_derivative`](#gen_laguerre_l_with_derivative) when the inputs are exact. Use [`gen_laguerre_l_with_derivative_u`](#gen_laguerre_l_with_derivative_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`alpha`**: the parameter of the family. It must be above -1; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### legendre_p_u

**In plain words:** Tells you the value of `legendre_p` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`legendre_p`](#legendre_p) when the inputs are exact. Use [`legendre_p_propagate`](#legendre_p_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value with its standard deviation and an optional warning.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### legendre_p_propagate

**In plain words:** Tells you the value of `legendre_p` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`legendre_p`](#legendre_p) when the inputs are exact. Use [`legendre_p_u`](#legendre_p_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### legendre_p_with_derivative_u

**In plain words:** Tells you the value and the slope of `legendre_p_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

**More detail:** Each real input is one `Measured` pair, and the order `n` stays a whole number. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`legendre_p_with_derivative`](#legendre_p_with_derivative) when the inputs are exact. Use [`legendre_p_with_derivative_propagate`](#legendre_p_with_derivative_propagate) for the gradient and correlations.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.
### legendre_p_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `legendre_p_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

**More detail:** It takes arrays of values and standard deviations and an optional correlation matrix; the matrix must be symmetric, have a unit diagonal and be positive semidefinite. The value has the same bits as the plain result. The standard deviation comes from the exact derivatives of the [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation), taken to second order. This function has no limit on its inputs, so it gives no `near_limit` warning.

**How it fits:** Choose [`legendre_p_with_derivative`](#legendre_p_with_derivative) when the inputs are exact. Use [`legendre_p_with_derivative_u`](#legendre_p_with_derivative_u) for the call without a matrix.

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

**Method:** It differentiates the recurrence twice and combines the partial derivatives.

## Numbers with an uncertainty

Use this section when your inputs are measured and each has a standard deviation. The plain call above does not change. For an uncertain call, give one `Measured` number (value and standard deviation) for each real input, in the order of the plain call:

```rust
let plain = legendre_p(2, 0.5_f64)?;
let measured = legendre_p_u(2, Measured::new(0.5_f64, 0.1)?)?;
```

The value of `measured` has the same bits as `plain`. It also has a `std_dev`. See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Errors

`Error` is a non-exhaustive enum. It implements `Display` and `core::error::Error`.
Each variant tells you which input to correct.

- `InvalidInput { name, reason }`: nonfinite inputs, invalid family parameters, nonpositive measure weights or recurrence beta, or a one-node Lobatto rule. `name` is the input and `reason` says what is wrong.
- `OrderTooLarge { name, value }`: a polynomial order, coefficient index or rule length is more than `MAX_ORDER` (`2^20`). Fill and series lengths allow degree `MAX_ORDER`.
- `LengthMismatch`: paired output slices or workspace lengths do not have the necessary lengths.
- `EmptySlice`: a necessary output, coefficient or measure slice is empty.
- `NoConvergence`: Newton or QL iteration fails, discrete recurrence breaks down, or a necessary numerical result has no representation.

Input rules:

- Evaluation and series accept each finite `x`. The tests cover a narrower range than this input domain.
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
- The caller supplies arrays and workspace. The crate allocates nothing.
- Batch SIMD kernels are optional: `cargo add ricemath-orthopoly --features simd`.
- This feature compiles the unsafe code in `src/simd/`.
- The default batch kernels are scalar and give the same result bits.

`Family<T>` is a non-exhaustive enum. It names one family of polynomials. `T` is `f32` or `f64`. Its methods have their own sections above.

- `Legendre`, `ChebyshevT`, `ChebyshevU`, `HermiteH`, `HermiteHe`: field none; type none; a family with no shape parameter; limits none.
- `Laguerre { alpha }`: field `alpha`; type `T`; shape parameter, dimensionless; limits finite and greater than -1.
- `Gegenbauer { lambda }`: field `lambda`; type `T`; shape parameter, dimensionless; limits finite, greater than -1/2 and not 0.
- `Jacobi { alpha, beta }`: field `alpha`, `beta`; type `T`; shape parameters, dimensionless; limits each finite and greater than -1.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/validation-report.json) lists each routine that has reference rows, for `f64` and for `f32`.
The counts include repeated test replays across routines.

What was compared:

- Each result was compared with a value that mpmath calculated with 60 digits.
- Each result was also compared with scipy in float64, or with a second formula where scipy has no routine.
- Each result was checked for mathematical properties, for example that the nodes of a rule increase.

How much was compared:

- `f64`: 17,735 value and coefficient rows, 461 rules, 6,341 nodes and 2,135 moments.
- `f32`: 17,627 rows, 377 rules, 2,897 nodes and 1,715 moments.
- Each type also records 135 expected-error rows.
- Infinity checks total 12 for `f64` and 288 for `f32`.

The largest error against the 60-digit values:

- `f64`: 3.58 for values (`gen_laguerre_l`) and 5.317 for derivatives (`gen_laguerre_l_with_derivative`).
- `f32`: 2.878 for values (`gen_laguerre_l`) and 2.218 for derivatives (`gen_laguerre_l_with_derivative`).

These are scaled errors, so you cannot compare them as absolute errors.
Evaluation uses epsilon times a magnitude as the scale.
Gauss uses node scale or weight.
Other groups use the full test bound.

The [specs](https://github.com/ricemath/ricemath-orthopoly/blob/main/spec/) and [validation pages](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/validation/) give ranges, tolerance factors and properties.
Measured coverage is not a promise for each accepted input.

## Sources

The formulas come from the NIST Digital Library of Mathematical Functions (DLMF): chapter 18 for the polynomials and their recurrences, and section 3.5 for Gaussian quadrature. The text of these pages was read.
The methods are Golub–Welsch (nodes and weights from a matrix), implicit QL iteration, Clenshaw summation, and the discrete Stieltjes and Lanczos methods. These methods come from papers and books that were not read for this crate. The code is written new from the formulas. No code from other libraries is used.
The reference values come from mpmath, scipy and numpy. They are test tools only. Their code is not part of the crate.
[PROVENANCE.md](https://github.com/ricemath/ricemath-orthopoly/blob/main/PROVENANCE.md) lists every source in detail, with its licence and with a "Read" column that says what was read.

## Release notes

The newest release is first. This list shows what a user of the Rust crate can see. The [full change log](https://github.com/ricemath/ricemath-orthopoly/blob/main/CHANGELOG.md) has every release of every language.

### Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### Rust 0.1.1 (2026-12-08)

- The version number of the crate is now 0.1.1, the same as in the Python and JavaScript packages. The functions do not change.

### Rust 0.1.0 (2026-12-08)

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

The [full change log](https://github.com/ricemath/ricemath-orthopoly/blob/main/CHANGELOG.md) lists every release.

## Help

Ask a question or report a fault on [the issues page](https://github.com/ricemath/ricemath-orthopoly/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The [bibliography](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/bibliography.md) names the source of each function.
