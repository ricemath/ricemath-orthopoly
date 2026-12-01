# ricemath-orthopoly

Classical orthogonal polynomials in Rust for `f32` and `f64`: Legendre, Chebyshev, Hermite, Laguerre,
Gegenbauer and Jacobi values with first derivatives, the recurrence coefficients of each family, Gauss rules
(Gauss-Legendre, Gauss-Chebyshev, Gauss-Radau, Gauss-Lobatto, Golub-Welsch, Gauss-Hermite, Gauss-Laguerre,
Gauss-Gegenbauer, Gauss-Jacobi), Clenshaw series and the Stieltjes and Lanczos methods for discrete measures.
`no_std`, no allocation (the caller gives the slices), no unsafe code in the Rust library; the C library in `capi/` uses `unsafe` only at the C boundary. Results are bit-identical on every
platform (all transcendental math through `libm`).

## Status: release 0.1 ready for the owner

All release 0.1 routines are implemented and validated. The owner handles the first publication;
nothing is on crates.io yet. The crate keeps `publish = false`.
See [the release checklist](docs/release-checklist-0.1.md).

Every routine is checked against an mpmath oracle at 60 digits, against scipy.special or a second oracle
formula, and by properties (the
parity of the polynomials, the exactness of each Gauss rule on the moments of its weight, positive weights in
rising order, the direct sum of a series).

## Routines

Ranges below summarize `range_note` in [the specs](spec/); fixture ranges describe measured coverage,
not an accuracy promise for every accepted input. Evaluation accepts finite x, with signed-infinity
overflow where specified; Hermite values above the type maximum inside the zeros have no accuracy promise.
Parameters α, β and λ must be finite wherever used. `MAX_ORDER` bounds polynomial orders and Gauss rules.

Errors come from [the validation report](docs/validation-report.json), route O (mpmath, 60 digits).
Evaluation entries show `max_o_err`; derivative routines show value / derivative (`max_d_err`).
Gauss entries show node / weight (`max_x_err` / `max_w_err`). Evaluation errors use ε × mag
(derivatives: ε × dmag), Gauss nodes use ε × node scale, and weights use ε × weight.
Recurrence, series and discrete entries use the complete fixture bound, including its tolerance factor.
These are scaled errors, not absolute errors; values from different groups are not directly comparable.

| Routine | Family | Stated range (short form) | Largest O error, f64 | Largest O error, f32 |
|---|---|---|---|---|
| `legendre_p` | Legendre | Finite x; fixtures n ≤ 100, x ∈ [-3, 10] | 6.634e-01 | 1.689e+00 |
| `legendre_p_with_derivative` | Legendre | Finite x; fixtures n ≤ 100, x ∈ [-3, 10] | 6.634e-01 / 8.512e-01 | 1.689e+00 / 9.970e-01 |
| `legendre_p_all` | Legendre | Finite x; fixtures n ≤ 100, x ∈ [-3, 10] | 6.634e-01 | 1.689e+00 |
| `chebyshev_t` | Chebyshev T | Finite x; fixtures n ≤ 100, x ∈ [-3, 10] | 5.202e-01 | 9.806e-01 |
| `chebyshev_t_with_derivative` | Chebyshev T | Finite x; fixtures n ≤ 100, x ∈ [-3, 10] | 5.202e-01 / 5.943e-01 | 9.806e-01 / 8.488e-01 |
| `chebyshev_t_all` | Chebyshev T | Finite x; fixtures n ≤ 100, x ∈ [-3, 10] | 5.202e-01 | 9.806e-01 |
| `chebyshev_u` | Chebyshev U | Finite x; fixtures n ≤ 100, x ∈ [-3, 10] | 4.909e-01 | 1.345e+00 |
| `chebyshev_u_with_derivative` | Chebyshev U | Finite x; fixtures n ≤ 100, x ∈ [-3, 10] | 4.909e-01 / 1.250e+00 | 1.345e+00 / 8.996e-01 |
| `chebyshev_u_all` | Chebyshev U | Finite x; fixtures n ≤ 100, x ∈ [-3, 10] | 4.909e-01 | 1.345e+00 |
| `hermite_h` | Hermite H | Finite x; fixtures n ≤ 100, abs(x) ≤ 40; n = 300 at ±40 | 2.426e-01 | 4.060e-01 |
| `hermite_h_with_derivative` | Hermite H | Finite x; fixtures n ≤ 100, abs(x) ≤ 40; n = 300 at ±40 | 2.426e-01 / 2.664e-01 | 4.060e-01 / 2.253e-01 |
| `hermite_h_all` | Hermite H | Finite x; fixtures n ≤ 100, abs(x) ≤ 40; n = 300 at ±40 | 2.426e-01 | 4.060e-01 |
| `hermite_he` | Hermite He | Finite x; fixtures as Hermite H | 2.023e-01 | 1.480e-01 |
| `hermite_he_with_derivative` | Hermite He | Finite x; fixtures as Hermite H | 2.023e-01 / 2.835e-01 | 1.480e-01 / 6.974e-01 |
| `hermite_he_all` | Hermite He | Finite x; fixtures as Hermite H | 2.023e-01 | 1.480e-01 |
| `laguerre_l` | Laguerre | Finite x; fixtures n ≤ 100, x ∈ [-6, 300] | 6.634e-01 | 1.667e+00 |
| `laguerre_l_with_derivative` | Laguerre | Finite x; fixtures n ≤ 100, x ∈ [-6, 300] | 6.634e-01 / 1.093e+00 | 1.667e+00 / 7.238e-01 |
| `laguerre_l_all` | Laguerre | Finite x; fixtures n ≤ 100, x ∈ [-6, 300] | 6.634e-01 | 1.667e+00 |
| `gen_laguerre_l` | Generalized Laguerre | Finite α > -1; x as Laguerre; fixture α ∈ {-0.5, 0.75, 3, 12.5} | 3.580e+00 | 2.878e+00 |
| `gen_laguerre_l_with_derivative` | Generalized Laguerre | Finite α > -1; x as Laguerre; fixture α ∈ {-0.5, 0.75, 3, 12.5} | 3.580e+00 / 5.317e+00 | 2.878e+00 / 2.218e+00 |
| `gen_laguerre_l_all` | Generalized Laguerre | Finite α > -1; x as Laguerre; fixture α ∈ {-0.5, 0.75, 3, 12.5} | 3.580e+00 | 2.878e+00 |
| `gegenbauer_c` | Gegenbauer | Finite x, λ > -1/2, λ ≠ 0; fixtures n ≤ 100, x ∈ [-3, 10] | 1.505e+00 | 1.689e+00 |
| `gegenbauer_c_with_derivative` | Gegenbauer | Finite x, λ > -1/2, λ ≠ 0; fixtures n ≤ 100, x ∈ [-3, 10] | 1.505e+00 / 1.438e+00 | 1.689e+00 / 9.970e-01 |
| `gegenbauer_c_all` | Gegenbauer | Finite x, λ > -1/2, λ ≠ 0; fixtures n ≤ 100, x ∈ [-3, 10] | 1.505e+00 | 1.689e+00 |
| `jacobi_p` | Jacobi | Finite x, α, β > -1; fixtures n ≤ 100, six parameter pairs | 3.322e+00 | 1.689e+00 |
| `jacobi_p_with_derivative` | Jacobi | Finite x, α, β > -1; fixtures n ≤ 100, six parameter pairs | 3.322e+00 / 2.063e+00 | 1.689e+00 / 2.171e+00 |
| `jacobi_p_all` | Jacobi | Finite x, α, β > -1; fixtures n ≤ 100, six parameter pairs | 3.322e+00 | 1.689e+00 |
| `recurrence_coefficients` | All classical families | k ≤ MAX_ORDER; Family::check parameters; fixture k through 2^20 | 5.645e-01 | 5.957e-01 |
| `recurrence_table` | All classical families | k ≤ MAX_ORDER; Family::check parameters; replayed table k ≤ 64 | 5.645e-01 | 5.957e-01 |
| `gauss_legendre` | Legendre | 1 ≤ n ≤ MAX_ORDER; fixtures n ≤ 50 (f32: ≤ 20) | 5.207e-01 / 3.929e+01 | 5.462e-01 / 3.415e+01 |
| `gauss_chebyshev_t` | Chebyshev T | 1 ≤ n ≤ MAX_ORDER; fixtures as Gauss-Legendre | 1.000e+00 / 9.549e-01 | 7.504e-01 / 2.334e-01 |
| `gauss_chebyshev_u` | Chebyshev U | 1 ≤ n ≤ MAX_ORDER; fixtures as Gauss-Legendre | 1.000e+00 / 2.865e+00 | 1.066e+00 / 2.182e+00 |
| `gauss_lobatto_legendre` | Legendre (Lobatto) | Lobatto: 2 ≤ n; Radau: 1 ≤ n; n ≤ MAX_ORDER; fixtures n ≤ 50 | 5.000e-01 / 1.953e+01 | 3.758e-01 / 1.150e+01 |
| `gauss_radau_legendre` | Legendre (Radau) | Lobatto: 2 ≤ n; Radau: 1 ≤ n; n ≤ MAX_ORDER; fixtures n ≤ 50 | 5.000e-01 / 9.831e+03 | 4.397e-01 / 8.830e+02 |
| `gauss_hermite` | Hermite H | 1 ≤ n ≤ MAX_ORDER; work length n; fixtures n ≤ 50 | 8.712e-01 / 7.128e+01 | 5.112e-01 / 1.550e+01 |
| `gauss_hermite_e` | Hermite He | 1 ≤ n ≤ MAX_ORDER; work length n; fixtures n ≤ 50 | 8.231e-01 / 5.657e+01 | 5.593e-01 / 3.258e+01 |
| `gauss_laguerre` | Laguerre | 1 ≤ n ≤ MAX_ORDER; α = 0 (ordinary Laguerre) | 6.189e-01 / 9.103e+01 | 4.283e-01 / 2.003e+01 |
| `gauss_gen_laguerre` | Generalized Laguerre | Generalized: finite α > -1; fixture α ∈ {-0.5, 0.75, 3, 12.5} | 7.532e-01 / 2.247e+02 | 4.236e-01 / 4.037e+01 |
| `gauss_gegenbauer` | Gegenbauer | Finite λ > -1/2, λ ≠ 0; fixture λ ∈ {-0.25, 0.5, 2.75, 10} | 7.353e-01 / 1.976e+02 | 5.588e-01 / 2.937e+01 |
| `gauss_jacobi` | Jacobi | Finite α, β > -1; fixtures as Jacobi evaluation | 6.455e-01 / 2.655e+02 | 4.881e-01 / 6.810e+01 |
| `gauss_from_recurrence` | Supplied recurrence | Equal slice lengths 1 ≤ n ≤ MAX_ORDER; finite α, positive finite β | 8.712e-01 / 2.666e+02 | 5.593e-01 / 7.783e+01 |
| `chebyshev_series` | Chebyshev T | Nonempty finite coefficients, finite x; fixtures N ≤ 50, x ∈ [-1, 1] | 7.857e-02 | 4.373e-02 |
| `legendre_series` | Legendre | Nonempty finite coefficients, finite x; fixtures N ≤ 50, x ∈ [-1, 1] | 1.882e-01 | 1.333e-01 |
| `stieltjes` | Discrete measure | N ≥ 1 finite nodes, positive finite weights; m ≤ N; work length 2N; fixtures N ≤ 20 | 2.194e-01 | 1.777e-01 |
| `lanczos` | Discrete measure | N ≥ 1 finite nodes, positive finite weights; m ≤ N; work length 2N; fixtures N ≤ 20 | 8.287e-01 | 6.275e-01 |

## C library

The C library in `capi/` provides static and shared libraries with functions for every public routine
in both precisions. See [docs/c-api.md](docs/c-api.md) for build instructions and an example; it is not published.

## JavaScript and WebAssembly

The WebAssembly module in `wasm/` provides a JavaScript wrapper for every public routine
in both precisions. See [docs/wasm.md](docs/wasm.md) for build instructions, the API and a Node example.
The JavaScript wrapper is private and not published.

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.

Development cycle 2 (dev-002) starts from the dev-001 close-out (b1ce9d6f767a).
