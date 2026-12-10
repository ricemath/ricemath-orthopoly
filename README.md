# ricemath-orthopoly

This Rust crate calculates classical orthogonal polynomials and Gaussian quadrature for engineers and scientists.
It uses three-term recurrences, Golub–Welsch, Clenshaw summation, Stieltjes and Lanczos methods.

- It supports `no_std`.
- It does not allocate memory.
- The default build has no unsafe code.
- It supports `f32` and `f64`.
- All transcendental math uses `libm`. See [platform checks and limitations](docs/platforms.md).

## Install

```sh
cargo add ricemath-orthopoly
```

Or add this line below `[dependencies]` in `Cargo.toml`:

```toml
ricemath-orthopoly = "0.1"
```

For `no_std`, use `ricemath-orthopoly = { version = "0.1", default-features = false }`.

For JavaScript, use the npm package (see [docs/wasm.md](docs/wasm.md)):

```sh
npm install @ricemath/orthopoly
```

## Example

This example evaluates a Legendre polynomial.
Then it integrates `x²` over `[-1, 1]` with a Gauss-Legendre rule.
All inputs and outputs are dimensionless.
Put these lines in a function that returns `Result<(), ricemath_orthopoly::Error>`.

```rust
    use ricemath_orthopoly::{gauss_legendre, legendre_p_with_derivative};
    let (value, derivative) = legendre_p_with_derivative(2, 1.0_f64)?;
    assert_eq!((value, derivative), (1.0, 3.0));
    let mut nodes = [0.0_f64; 4];
    let mut weights = [0.0_f64; 4];
    gauss_legendre(&mut nodes, &mut weights)?;
    let integral: f64 = nodes.iter().zip(weights).map(|(x, w)| w * x * x).sum();
    assert!((integral - 2.0 / 3.0).abs() < 16.0 * f64::EPSILON);
    assert!(nodes.windows(2).all(|pair| pair.first() < pair.get(1)));
    Ok(())
```

## What you can calculate

- [Evaluate Legendre, Chebyshev, Hermite, Laguerre, Gegenbauer (ultraspherical) and Jacobi polynomials and derivatives](docs/guide/evaluate-orthogonal-polynomials.md).
- [Calculate monic recurrence coefficients for classical families](docs/guide/compute-monic-recurrence-coefficients.md).
- [Calculate Gaussian quadrature nodes and weights, including Radau and Lobatto rules](docs/guide/compute-gaussian-quadrature.md).
- [Sum Chebyshev and Legendre series with Clenshaw summation](docs/guide/sum-chebyshev-and-legendre-series.md).
- [Recover recurrence coefficients from a discrete measure with Stieltjes or Lanczos](docs/guide/compute-discrete-measure-recurrence.md).

The [guide index](docs/guide/index.md) has a "Which function do I need?" map.

## Functions

The table shows each free function that [the crate root](src/lib.rs) exports.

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
| `chebyshev_t` | T_n (dimensionless) | n (count), x (dimensionless) | Chebyshev first kind; forward recurrence. |
| `chebyshev_t_all` | T_k in out (dimensionless) | x (dimensionless), out (slice) | Chebyshev first kind; orders 0 through out.len() − 1. |
| `chebyshev_t_with_derivative` | T_n and d/dx (dimensionless) | n (count), x (dimensionless) | Chebyshev first kind; differentiated recurrence. |
| `chebyshev_u` | U_n (dimensionless) | n (count), x (dimensionless) | Chebyshev second kind; forward recurrence. |
| `chebyshev_u_all` | U_k in out (dimensionless) | x (dimensionless), out (slice) | Chebyshev second kind; orders 0 through out.len() − 1. |
| `chebyshev_u_with_derivative` | U_n and d/dx (dimensionless) | n (count), x (dimensionless) | Chebyshev second kind; differentiated recurrence. |
| `legendre_p` | P_n (dimensionless) | n (count), x (dimensionless) | Legendre; forward recurrence. |
| `legendre_p_all` | P_k in out (dimensionless) | x (dimensionless), out (slice) | Legendre; orders 0 through out.len() − 1. |
| `legendre_p_with_derivative` | P_n and d/dx (dimensionless) | n (count), x (dimensionless) | Legendre; differentiated recurrence. |
| `lanczos` | alpha, beta (recurrence units above) | nodes (node units), weights (measure units), outputs, work | Lanczos; m output pairs, work length 2N. |
| `stieltjes` | alpha, beta (recurrence units above) | nodes (node units), weights (measure units), outputs, work | Discrete Stieltjes; m output pairs, work length 2N. |
| `gauss_chebyshev_t` | nodes, weights (dimensionless) | equal output slices; n = nodes.len() | Weight (1−x²)^(−1/2) on [−1, 1]; closed form. |
| `gauss_chebyshev_u` | nodes, weights (dimensionless) | equal output slices; n = nodes.len() | Weight (1−x²)^(1/2) on [−1, 1]; closed form. |
| `gauss_gegenbauer` | nodes, weights (dimensionless) | lambda (dimensionless), equal nodes/weights/work | Weight (1−x²)^(lambda−1/2) on [−1, 1]; Golub–Welsch. |
| `gauss_gen_laguerre` | nodes, weights (dimensionless) | alpha (dimensionless), equal nodes/weights/work | Weight x^alpha exp(−x) on [0, ∞); Golub–Welsch. |
| `gauss_hermite` | nodes, weights (dimensionless) | nodes, weights, work (equal slices) | Weight exp(−x²) on the real line; Golub–Welsch. |
| `gauss_hermite_e` | nodes, weights (dimensionless) | nodes, weights, work (equal slices) | Weight exp(−x²/2) on the real line; Golub–Welsch. |
| `gauss_jacobi` | nodes, weights (dimensionless) | alpha, beta (dimensionless), equal nodes/weights/work | Weight (1−x)^alpha (1+x)^beta on [−1, 1]; Golub–Welsch. |
| `gauss_laguerre` | nodes, weights (dimensionless) | nodes, weights, work (equal slices) | Weight exp(−x) on [0, ∞); Golub–Welsch. |
| `gauss_legendre` | nodes, weights (dimensionless) | equal output slices; n = nodes.len() | Weight 1 on [−1, 1]; Newton iteration. |
| `gauss_lobatto_legendre` | nodes, weights (dimensionless) | equal output slices; n ≥ 2 (count) | Weight 1 on [−1, 1]; includes both endpoints. |
| `gauss_radau_legendre` | nodes, weights (dimensionless) | equal output slices; n ≥ 1 (count) | Weight 1 on [−1, 1]; includes left endpoint −1. |
| `gegenbauer_c` | C_n^(lambda) (dimensionless) | n (count), lambda, x (dimensionless) | Gegenbauer / ultraspherical; forward recurrence. |
| `gegenbauer_c_all` | C_k^(lambda) in out (dimensionless) | lambda, x (dimensionless), out (slice) | Gegenbauer / ultraspherical; orders 0 through out.len() − 1. |
| `gegenbauer_c_with_derivative` | C_n^(lambda) and d/dx (dimensionless) | n (count), lambda, x (dimensionless) | Gegenbauer / ultraspherical; differentiated recurrence. |
| `gauss_from_recurrence` | nodes (node units), weights (measure units) | alpha, beta (recurrence units), equal nodes/weights/work | All slices length n; Golub–Welsch with implicit QL and refinement. |
| `hermite_h` | H_n (dimensionless) | n (count), x (dimensionless) | Physicists’ Hermite; forward recurrence. |
| `hermite_h_all` | H_k in out (dimensionless) | x (dimensionless), out (slice) | Physicists’ Hermite; orders 0 through out.len() − 1. |
| `hermite_h_with_derivative` | H_n and d/dx (dimensionless) | n (count), x (dimensionless) | Physicists’ Hermite; differentiated recurrence. |
| `hermite_he` | He_n (dimensionless) | n (count), x (dimensionless) | Probabilists’ Hermite; forward recurrence. |
| `hermite_he_all` | He_k in out (dimensionless) | x (dimensionless), out (slice) | Probabilists’ Hermite; orders 0 through out.len() − 1. |
| `hermite_he_with_derivative` | He_n and d/dx (dimensionless) | n (count), x (dimensionless) | Probabilists’ Hermite; differentiated recurrence. |
| `jacobi_p` | P_n^(alpha,beta) (dimensionless) | n (count), alpha, beta, x (dimensionless) | Jacobi; forward recurrence. |
| `jacobi_p_all` | P_k^(alpha,beta) in out (dimensionless) | alpha, beta, x (dimensionless), out (slice) | Jacobi; orders 0 through out.len() − 1. |
| `jacobi_p_with_derivative` | P_n^(alpha,beta) and d/dx (dimensionless) | n (count), alpha, beta, x (dimensionless) | Jacobi; differentiated recurrence. |
| `gen_laguerre_l` | L_n^(alpha) (dimensionless) | n (count), alpha, x (dimensionless) | Generalized Laguerre; forward recurrence. |
| `gen_laguerre_l_all` | L_k^(alpha) in out (dimensionless) | alpha, x (dimensionless), out (slice) | Generalized Laguerre; orders 0 through out.len() − 1. |
| `gen_laguerre_l_with_derivative` | L_n^(alpha) and d/dx (dimensionless) | n (count), alpha, x (dimensionless) | Generalized Laguerre; differentiated recurrence. |
| `laguerre_l` | L_n (dimensionless) | n (count), x (dimensionless) | Laguerre; forward recurrence. |
| `laguerre_l_all` | L_k in out (dimensionless) | x (dimensionless), out (slice) | Laguerre; orders 0 through out.len() − 1. |
| `laguerre_l_with_derivative` | L_n and d/dx (dimensionless) | n (count), x (dimensionless) | Laguerre; differentiated recurrence. |
| `recurrence_coefficients` | (alpha_k, beta_k) (recurrence units above) | Family, k (count) | Monic convention; beta_0 is weight integral. |
| `recurrence_table` | alpha, beta (recurrence units above) | Family, equal output slices | Indices 0 through len − 1. |
| `chebyshev_series` | sum c_k T_k(x) (coefficient units) | finite coeffs (result units), x (dimensionless) | Clenshaw summation; c_0 is not halved. |
| `legendre_series` | sum c_k P_k(x) (coefficient units) | finite coeffs (result units), x (dimensionless) | Clenshaw summation. |

## Errors and number types

`Error` is a non-exhaustive enum. It implements `Display` and `core::error::Error`.

- `InvalidInput`: nonfinite inputs, invalid family parameters, nonpositive measure weights or recurrence beta, or a one-node Lobatto rule.
- `OrderTooLarge`: a polynomial order, coefficient index or rule length is more than `MAX_ORDER` (`2^20`). Fill and series lengths allow degree `MAX_ORDER`.
- `LengthMismatch`: paired output slices or workspace lengths do not have the necessary lengths.
- `EmptySlice`: a necessary output, coefficient or measure slice is empty.
- `NoConvergence`: Newton or QL iteration fails, discrete recurrence breaks down, or a necessary numerical result has no representation.

Input rules:

- Evaluation and series accept each finite `x`. Fixture coverage is narrower than this input domain.
- Family parameters must be finite.
- Laguerre and Jacobi require `alpha > -1`. Jacobi also requires `beta > -1`.
- Gegenbauer requires `lambda > -1/2` and `lambda != 0`.
- Polynomial evaluation can return signed infinity on overflow.
- Inside the Hermite zeros, values that overflow have no accuracy promise.
- Gauss output nodes increase.
- Classical rules need equal node and weight lengths. Golub–Welsch rules also need workspace of that length.
- Discrete routines require `N` finite nodes and positive finite weights, with `1 ≤ m ≤ N`.
- Discrete routines require alpha and beta output lengths of `m`, and workspace length `2N`.
- The [routine specs](spec/) give the check order and the output behavior on errors.

Number types and memory:

- The sealed `Float` trait supports only `f32` and `f64`.
- Select the type with a literal suffix or a type parameter.
- The caller supplies arrays and workspace.
- Batch SIMD kernels are optional: `cargo add ricemath-orthopoly --features simd`.
- This feature compiles the unsafe code in `src/simd/`.
- The default batch kernels are scalar and give the same result bits.

## Accuracy and validation

The [validation report](docs/validation-report.json) records 45 routines for each of `f64` and `f32`.
The counts include repeated fixture replays across routines.

- [C library](docs/c-api.md): static and shared libraries in [capi/](capi/), with a C99 header.
- [JavaScript and TypeScript through WebAssembly](docs/wasm.md): module and wrapper in [wasm/](wasm/).
- [Excel add-in](docs/excel.md): Office.js custom functions `ORTHOPOLY.*` in [excel/](excel/), over the WebAssembly module.
- [Go](go/): Go implementation using the standard library, with module path in [go.mod](go/go.mod).
- [Python](docs/python.md): ctypes package `pyrmathorthopoly` in [python/](python/), standard library only.
- PyPI package `pyrmathorthopoly`: platform wheels of the Python package with the C library inside (`pip install pyrmathorthopoly`).
- [MATLAB and Octave](docs/matlab.md): `ricemath.orthopoly` functions in [matlab/](matlab/) through one MEX gateway; see [docs/matlab.md](docs/matlab.md).
- [Perl](docs/perl.md): FFI::Platypus module `Math::RiceMath::Orthopoly` in [perl/](perl/); see [docs/perl.md](docs/perl.md).
- [Excel XLL](docs/excel-xll.md): native add-in for 64-bit Excel for Windows in [excel-xll/](excel-xll/) with `ORTHOPOLY.<ID>` worksheet functions; not signed.

- `f64`: 17,735 value/coefficient rows, 461 rules, 6,341 nodes and 2,135 moments.
- `f32`: 17,627 rows, 377 rules, 2,897 nodes and 1,715 moments.
- Each type also records 135 expected-error rows.
- Infinity checks total 12 for `f64` and 288 for `f32`.

Route O uses mpmath at 60 digits.
Route X uses scipy float64, or a second oracle formula where scipy has no routine.
Route P checks mathematical properties.

Report maxima are scaled errors, so you cannot compare them as absolute errors.
Evaluation uses epsilon times a magnitude.
Gauss uses node scale or weight.
Other groups use the full fixture bound.

The [specs](spec/) and [validation pages](docs/validation/) give ranges, tolerance factors and properties.
Measured coverage is not a promise for each accepted input.

## Other languages

### Python

The `pyrmathorthopoly` package in `python/` binds the C library with ctypes
(standard library only), with every routine in f64 and f32, replayed bit for bit
against the fixture transcript. It is not published. See [docs/python.md](docs/python.md).
The repository of this crate also contains a binding over the C library for Python; the compiled wheel uses pyo3.
Status: complete, not yet published.

### C

The repository of this crate also contains a binding over this crate for C (a C99 header, static and shared libraries).
Status: complete, not yet published.
See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the C library for JavaScript and TypeScript through WebAssembly.
Status: complete, not yet published.
See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (standard library only, `float32` and `float64`).
Status: complete, not yet published.
Install: `go get ricemath.com/orthopoly@latest`.
Package page: https://pkg.go.dev/ricemath.com/orthopoly.
See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`Math::RiceMath::Orthopoly`, FFI::Platypus).
Status: complete, not yet published.
See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the C library for Excel (`ORTHOPOLY.*` custom functions, `f64` only).
Status: complete, not yet published.
See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for 64-bit Excel for Windows (an unsigned XLL).
Status: complete, not yet published.
See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (`ricemath.orthopoly`, one MEX gateway).
Status: complete, not yet published.
See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The read states below are the states that the repository records. They are not new source readings.
[PROVENANCE.md](PROVENANCE.md) lists the permitted sources. The [specs](spec/) keep the locators and dates.

- NIST DLMF [classical families](https://dlmf.nist.gov/18.3), [recurrences and derivatives](https://dlmf.nist.gov/18.9), and [Gaussian quadrature](https://dlmf.nist.gov/3.5): `read: direct`, recorded 2026-11-29.
- Golub and Welsch (1969), *Calculation of Gauss quadrature rules*: `read: none`, locator `missing`; Golub–Welsch method.
- Golub and Van Loan, *Matrix Computations*: `read: none`, locator `missing`; implicit QL/QR iteration with Wilkinson shift.
- Clenshaw (1955), *A note on the summation of Chebyshev series*: `read: none`, locator `missing`.
- Gautschi (2004), *Orthogonal Polynomials: Computation and Approximation*: `read: none`, locator `missing`; discrete Stieltjes and Lanczos methods.
- Gragg and Harrod (1984), *The numerically stable reconstruction of Jacobi matrices from spectral data*: `read: none`, locator `missing`.
- Oracle packages: mpmath 1.3.0, scipy 1.16.3 and numpy 2.3.5 (BSD-3-Clause). Provenance permits documentation; scipy and numpy spec entries record `read: none`. Their code is not ported.
- Lobatto and Radau formulas: no source text read (`read: none`, locator `missing`); closed-form moments provide independent validation.

Licence: `MIT OR Apache-2.0`, as [Cargo.toml](Cargo.toml) declares. Copyright Kevin J. Rice.
