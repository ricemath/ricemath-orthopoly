# ricemath-orthopoly

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-07 06:50:07 UTC
Development branch: `dev-002`
Commits main..dev-002: 93
Commits to the 500 close: 407

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 120 | 4 | 0 | 2 |

Last 10 merged tasks:
- None recorded.

In work now:
- `ORTHOPOLY-EXCEL-5-EXCEL-DOCUMENT-EXAMPLE-AND-README`
- `ORTHOPOLY-XLL-3-XLL-DOCUMENT-UNBLOCK-AND-README`

Last cycle close: none recorded.
<!-- factory-progress:end -->

Compute classical orthogonal polynomials and Gaussian quadrature in Rust for engineers and scientists, using three-term recurrences, Golub–Welsch, Clenshaw summation, Stieltjes and Lanczos methods.

## What you can compute

- [Evaluate Legendre, Chebyshev, Hermite, Laguerre, Gegenbauer (ultraspherical) and Jacobi polynomials and derivatives](docs/guide/evaluate-orthogonal-polynomials.md).
- [Compute monic recurrence coefficients for classical families](docs/guide/compute-monic-recurrence-coefficients.md).
- [Compute Gaussian quadrature nodes and weights, including Radau and Lobatto rules](docs/guide/compute-gaussian-quadrature.md).
- [Sum Chebyshev and Legendre series with Clenshaw summation](docs/guide/sum-chebyshev-and-legendre-series.md).
- [Recover recurrence coefficients from a discrete measure with Stieltjes or Lanczos](docs/guide/compute-discrete-measure-recurrence.md).

See the [guide index](docs/guide/index.md) for a "Which function do I need?" map.
Use the function index below and [source rustdoc](src/lib.rs) for the current API.

## Install and compute a Gauss-Legendre integral

Version 0.1.0 is ready for owner publication, according to [the release plan](PLAN.md).
It is not published on crates.io; `publish = false` remains set. For a local checkout, use:

```toml
[dependencies]
ricemath-orthopoly = { path = "../ricemath-orthopoly" }
```

Adjust the path to your checkout. After publication, the version dependency is `ricemath-orthopoly = "0.1.0"`.
This example evaluates a Legendre polynomial and integrates `x²` over `[-1, 1]` with a Gauss-Legendre rule.
All inputs and outputs here are dimensionless. Its body runs in [the example tests](tests/doc_examples.rs).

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

Run this body in a function returning `Result<(), ricemath_orthopoly::Error>`.

## Find a public function

Every free function re-exported by [the crate root](src/lib.rs) appears below.
`x`, family parameters, polynomial values, derivatives with respect to `x`, nodes and classical weights are dimensionless.
Orders, indices and slice lengths are counts. Series coefficients set the units of the series result.
For an application measure, recurrence `alpha` has node units, positive-index `beta` has squared node units,
and `beta[0]` and quadrature weights have measure units; classical normalized coordinates are dimensionless.
Every function returns `Result<…, Error>`; fill forms return `()` and write caller slices.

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

## Check errors and input rules

`Error` is a non-exhaustive enum implementing `Display` and `core::error::Error`.

- `InvalidInput`: nonfinite inputs, invalid family parameters, nonpositive measure weights or recurrence beta, or a one-node Lobatto rule.
- `OrderTooLarge`: a polynomial order, coefficient index or rule length exceeds `MAX_ORDER` (`2^20`). Fill and series lengths allow degree `MAX_ORDER`.
- `LengthMismatch`: paired output slices or workspace lengths disagree with the routine's required lengths.
- `EmptySlice`: a required output, coefficient or measure slice is empty.
- `NoConvergence`: Newton or QL iteration fails, discrete recurrence breaks down, or the routine cannot represent a required numerical result.

Evaluation and series accept every finite `x`; fixture coverage is narrower than this input domain.
Family parameters must be finite: Laguerre and Jacobi require `alpha > -1` (Jacobi also `beta > -1`);
Gegenbauer requires `lambda > -1/2` and `lambda != 0`.
Polynomial evaluation may return signed infinity on overflow. Inside the Hermite zeros, overflowing values have no accuracy promise.
Gauss output nodes are increasing. Classical rules need equal node and weight lengths; Golub–Welsch rules also need workspace of that length.
Discrete routines require `N` finite nodes, positive finite weights, `1 ≤ m ≤ N`, equal alpha/beta output lengths `m`, and workspace length `2N`.
See [the routine specs](spec/) for check order and output behavior on errors.

The sealed `Float` trait supports only `f32` and `f64`; choose the type with a literal suffix or type parameter.
The Rust core allocates nothing and forbids unsafe code in the default build. Arrays and workspace belong to the caller.
Disable default features for `no_std`: `ricemath-orthopoly = { path = "../ricemath-orthopoly", default-features = false }`.
Batch SIMD kernels are opt-in: `cargo add ricemath-orthopoly --features simd`; unsafe code is compiled only in `src/simd/` with this feature.
The default batch kernels are scalar and preserve the same result bits.
All transcendental math uses `libm`. See [platform checks and limitations](docs/platforms.md).

## Understand accuracy and validation

[The validation report](docs/validation-report.json) records 45 routines for each of `f64` and `f32`; counts include repeated fixture replays across routines.
For `f64`: 17,735 value/coefficient rows, 461 rules, 6,341 nodes and 2,135 moments; for `f32`: 17,627 rows, 377 rules, 2,897 nodes and 1,715 moments.
Separately, each type records 135 expected-error rows; infinity checks total 12 for `f64` and 288 for `f32`.
Route O uses mpmath at 60 digits; route X uses scipy float64 or a second oracle formula where no scipy routine exists; route P checks mathematical properties.
Report maxima are scaled errors: evaluation uses epsilon times a magnitude, Gauss uses node scale or weight, and other groups use the full fixture bound; these are not comparable absolute errors.
[Specs](spec/) and [validation pages](docs/validation/) give ranges, tolerance factors and properties; measured coverage is not a promise for every accepted input.

## Use other languages

- [C library](docs/c-api.md): static and shared libraries in [capi/](capi/), with a C99 header.
- [JavaScript and TypeScript through WebAssembly](docs/wasm.md): module and wrapper in [wasm/](wasm/).
- [Excel add-in](docs/excel.md): Office.js custom functions `ORTHOPOLY.*` in [excel/](excel/), over the WebAssembly module.
- [Go](go/): Go implementation using the standard library, with module path in [go.mod](go/go.mod).
- [Python](docs/python.md): ctypes package `pyrmorthopoly` in [python/](python/), standard library only.
- PyPI package `pyrmorthopoly`: platform wheels of the Python package with the C library inside (`pip install pyrmorthopoly`).
- [MATLAB and Octave](docs/matlab.md): `ricemath.orthopoly` functions in [matlab/](matlab/) through one MEX gateway; see [docs/matlab.md](docs/matlab.md).
- [Perl](docs/perl.md): FFI::Platypus module `Math::RiceMath::Orthopoly` in [perl/](perl/); see [docs/perl.md](docs/perl.md).
- [Excel XLL](docs/excel-xll.md): native add-in for 64-bit Excel for Windows in [excel-xll/](excel-xll/) with `ORTHOPOLY.<ID>` worksheet functions; not signed.

### Go

A pure Go port of every routine is in `go/` (package `orthopoly`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).
The Go module is not published.

### Python

The `pyrmorthopoly` package in `python/` binds the C library with ctypes
(standard library only), with every routine in f64 and f32, replayed bit for bit
against the fixture transcript. It is not published. See [the Python guide](docs/python.md).

## Check citations and licence

Read states below are the repository's recorded states, not new source readings.
[PROVENANCE.md](PROVENANCE.md) lists permitted sources; [specs](spec/) retain individual locators and dates.

- NIST DLMF [classical families](https://dlmf.nist.gov/18.3), [recurrences and derivatives](https://dlmf.nist.gov/18.9), and [Gaussian quadrature](https://dlmf.nist.gov/3.5): `read: direct`, recorded 2026-11-29.
- Golub and Welsch (1969), *Calculation of Gauss quadrature rules*: `read: none`, locator `missing`; Golub–Welsch method.
- Golub and Van Loan, *Matrix Computations*: `read: none`, locator `missing`; implicit QL/QR iteration with Wilkinson shift.
- Clenshaw (1955), *A note on the summation of Chebyshev series*: `read: none`, locator `missing`.
- Gautschi (2004), *Orthogonal Polynomials: Computation and Approximation*: `read: none`, locator `missing`; discrete Stieltjes and Lanczos methods.
- Gragg and Harrod (1984), *The numerically stable reconstruction of Jacobi matrices from spectral data*: `read: none`, locator `missing`.
- Oracle packages: mpmath 1.3.0, scipy 1.16.3 and numpy 2.3.5 (BSD-3-Clause). Provenance permits documentation; scipy and numpy spec entries record `read: none`. Their code is not ported.
- Lobatto and Radau formulas: no source text read (`read: none`, locator `missing`); closed-form moments provide independent validation.

Licence: `MIT OR Apache-2.0`, as declared in [Cargo.toml](Cargo.toml). Copyright Kevin J. Rice.
