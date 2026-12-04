# Changelog

## Unreleased

- SIMD batch kernels now require the opt-in `simd` feature; default builds use scalar kernels and forbid unsafe code.

- C library `capi/` (static and shared library, header `capi/include/ricemath_orthopoly.h`, a C function for every public routine in f64 and f32, not published).
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (`@ricemath/orthopoly`, private, not published); the fixture inputs replay under Node with the bits of the Rust core.

## 0.1.0 (not yet published)

- Classical polynomial evaluation for `f32` and `f64`: `legendre_p`, `chebyshev_t`, `chebyshev_u`,
  `hermite_h`, `hermite_he`, `laguerre_l`, `gen_laguerre_l`, `gegenbauer_c` and `jacobi_p`, each with
  `_with_derivative` and `_all` forms (27 routines).
- Monic recurrence coefficients: `recurrence_coefficients` and `recurrence_table`.
- Quadrature: `gauss_legendre`, `gauss_chebyshev_t`, `gauss_chebyshev_u`, `gauss_lobatto_legendre`,
  `gauss_radau_legendre`, `gauss_from_recurrence`, `gauss_hermite`, `gauss_hermite_e`, `gauss_laguerre`,
  `gauss_gen_laguerre`, `gauss_gegenbauer` and `gauss_jacobi`.
- Clenshaw summation: `chebyshev_series` and `legendre_series`.
- Discrete measure recurrence coefficients: `stieltjes` and `lanczos`.
- All 45 routines are available at the crate root and through their public modules. The shared API
  includes the sealed `Float` trait, `Family`, `Error` and `MAX_ORDER`.
- Validation against route O (mpmath at 60 digits), route X (scipy or a second oracle formula) and
  route P (properties). The gate checks [the measured report](docs/validation-report.json) against
  the output of `examples/validation_report.rs` for both precisions.
- `no_std` without the default `std` feature, no allocation, no unsafe code and `libm` as the only
  dependency. Publication remains disabled until the owner follows the release checklist.
