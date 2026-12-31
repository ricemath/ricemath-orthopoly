//! Classical orthogonal polynomials and their Gauss rules, for `f32` and `f64`.
//!
//! The crate evaluates the Legendre, Chebyshev, Hermite, Laguerre, Gegenbauer and Jacobi
//! polynomials and their first derivatives, gives the recurrence coefficients of each family,
//! writes Gauss rules (nodes and weights) into slices that the caller gives, sums Chebyshev
//! and Legendre series, and finds the recurrence coefficients of a discrete measure. Every
//! routine is generic over the sealed trait [`Float`] and returns an [`Error`] for a bad
//! input.
//!
//! Routines are available at the crate root and through their public modules.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! ```
//! use ricemath_orthopoly::{
//!     hermite_h, gen_laguerre_l, jacobi_p, recurrence_coefficients, gauss_legendre,
//!     gauss_lobatto_legendre, gauss_from_recurrence, gauss_jacobi, chebyshev_series, lanczos,
//! };
//! assert_eq!(hermite_h(1, 0.5_f64), Ok(1.0));
//! let _ = (gen_laguerre_l::<f64>, jacobi_p::<f64>, recurrence_coefficients::<f64>,
//!     gauss_legendre::<f64>, gauss_lobatto_legendre::<f64>, gauss_from_recurrence::<f64>,
//!     gauss_jacobi::<f64>, chebyshev_series::<f64>, lanczos::<f64>);
//! ```
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing: a routine
//! that makes an array writes it into a slice of the caller, and the length of the slice is
//! the order. All transcendental math goes through `libm`, so results are the same bits on
//! every platform.
//!
//! ```
//! use ricemath_orthopoly::chebyshev::chebyshev_t;
//! use ricemath_orthopoly::legendre::legendre_p_all;
//! assert_eq!(chebyshev_t(3, 0.5_f64), Ok(-1.0));
//! let mut p = [0.0_f64; 3];
//! legendre_p_all(0.5, &mut p).unwrap();
//! assert_eq!(p, [1.0, 0.5, -0.125]);
//! ```
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod family;
mod float;
mod number;
mod recur;
#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

pub mod assoc_legendre;
pub mod batch;
pub mod chebyshev;
pub mod discrete;
pub mod gauss_chebyshev;
pub mod gauss_classical;
pub mod gauss_legendre;
pub mod gauss_lobatto;
pub mod gegenbauer;
pub mod golub_welsch;
pub mod hermite;
pub mod jacobi;
pub mod laguerre;
pub mod legendre;
pub mod recurrence;
pub mod series;
pub mod uncertain;
pub mod zernike;

pub use error::{Error, MAX_ORDER};
pub use family::Family;
pub use float::Float;
pub use number::ExactNumber;

// Root-level re-exports of the public routines.
pub use chebyshev::{
    chebyshev_t_ratio,
    chebyshev_t_with_derivative_ratio,
    chebyshev_t_all_ratio,
    chebyshev_u_ratio,
    chebyshev_u_with_derivative_ratio,
    chebyshev_u_all_ratio,
};
pub use discrete::{
    stieltjes_ratio,
    lanczos_ratio,
};
pub use gauss_classical::{
    gauss_gen_laguerre_ratio,
    gauss_gegenbauer_ratio,
    gauss_jacobi_ratio,
};
pub use gegenbauer::{
    gegenbauer_c_ratio,
    gegenbauer_c_with_derivative_ratio,
    gegenbauer_c_all_ratio,
};
pub use golub_welsch::{
    gauss_from_recurrence_ratio,
};
pub use hermite::{
    hermite_h_ratio,
    hermite_h_with_derivative_ratio,
    hermite_h_all_ratio,
    hermite_he_ratio,
    hermite_he_with_derivative_ratio,
    hermite_he_all_ratio,
};
pub use jacobi::{
    jacobi_p_ratio,
    jacobi_p_with_derivative_ratio,
    jacobi_p_all_ratio,
};
pub use laguerre::{
    laguerre_l_ratio,
    laguerre_l_with_derivative_ratio,
    laguerre_l_all_ratio,
    gen_laguerre_l_ratio,
    gen_laguerre_l_with_derivative_ratio,
    gen_laguerre_l_all_ratio,
};
pub use legendre::{
    legendre_p_ratio,
    legendre_p_with_derivative_ratio,
    legendre_p_all_ratio,
};
pub use series::{
    chebyshev_series_ratio,
    legendre_series_ratio,
};
pub use chebyshev::{
    chebyshev_t, chebyshev_t_all, chebyshev_t_with_derivative, chebyshev_u, chebyshev_u_all,
    chebyshev_u_with_derivative,
};
pub use legendre::{legendre_p, legendre_p_all, legendre_p_with_derivative};

pub use discrete::{lanczos, stieltjes};
pub use gauss_chebyshev::{gauss_chebyshev_t, gauss_chebyshev_u};
pub use gauss_classical::{
    gauss_gegenbauer, gauss_gen_laguerre, gauss_hermite, gauss_hermite_e, gauss_jacobi,
    gauss_laguerre,
};
pub use gauss_legendre::gauss_legendre;
pub use gauss_lobatto::{gauss_lobatto_legendre, gauss_radau_legendre};
pub use gegenbauer::{gegenbauer_c, gegenbauer_c_all, gegenbauer_c_with_derivative};
pub use golub_welsch::gauss_from_recurrence;
pub use hermite::{
    hermite_h, hermite_h_all, hermite_h_with_derivative, hermite_he, hermite_he_all,
    hermite_he_with_derivative,
};
pub use jacobi::{jacobi_p, jacobi_p_all, jacobi_p_with_derivative};
pub use laguerre::{
    gen_laguerre_l, gen_laguerre_l_all, gen_laguerre_l_with_derivative, laguerre_l, laguerre_l_all,
    laguerre_l_with_derivative,
};
pub use recurrence::{recurrence_coefficients, recurrence_table};
pub use series::{chebyshev_series, legendre_series};
pub use uncertain::{
    Coefficients, Field, Fraction, Measured, Propagated, PropagatedCoefficients, PropagatedPair,
    Unavailable, Uncertain, UncertainError, ValueDerivative, Warning, WarningKind,
    chebyshev_t_propagate, chebyshev_t_u, chebyshev_t_with_derivative_propagate,
    chebyshev_t_with_derivative_u, chebyshev_u_with_derivative_propagate,
    chebyshev_u_with_derivative_u, gegenbauer_c_propagate, gegenbauer_c_u,
    gegenbauer_c_with_derivative_propagate, gegenbauer_c_with_derivative_u,
    gen_laguerre_l_propagate, gen_laguerre_l_u, gen_laguerre_l_with_derivative_propagate,
    gen_laguerre_l_with_derivative_u, hermite_h_propagate, hermite_h_u,
    hermite_h_with_derivative_propagate, hermite_h_with_derivative_u, hermite_he_propagate,
    hermite_he_u, hermite_he_with_derivative_propagate, hermite_he_with_derivative_u,
    jacobi_p_propagate, jacobi_p_u, jacobi_p_with_derivative_propagate, jacobi_p_with_derivative_u,
    laguerre_l_propagate, laguerre_l_u, laguerre_l_with_derivative_propagate,
    laguerre_l_with_derivative_u, legendre_p_propagate, legendre_p_u,
    legendre_p_with_derivative_propagate, legendre_p_with_derivative_u,
    recurrence_coefficients_propagate, recurrence_coefficients_u,
};

/// The crate version, from `Cargo.toml`.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::VERSION;
/// assert_eq!(VERSION.split('.').count(), 3);
/// ```
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
