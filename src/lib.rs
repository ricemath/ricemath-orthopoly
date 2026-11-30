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
//! ```
//! use ricemath_orthopoly::{
//!     hermite_h, gen_laguerre_l, jacobi_p, recurrence_coefficients, gauss_legendre,
//!     gauss_lobatto_legendre, gauss_from_recurrence, gauss_jacobi, chebyshev_series, lanczos,
//!     Family,
//! };
//! assert_eq!(hermite_h(1, 0.5_f64), Ok(1.0));
//! assert_eq!(gen_laguerre_l(0, 0.0_f64, 0.5), Ok(1.0));
//! assert_eq!(jacobi_p(0, 0.0_f64, 0.0, 0.5), Ok(1.0));
//! assert_eq!(chebyshev_series(&[1.0_f64], 0.5), Ok(1.0));
//! assert!(recurrence_coefficients(Family::<f64>::Legendre, 0).is_ok());
//! let (mut x, mut w, mut work) = ([0.0_f64; 2], [0.0; 2], [0.0; 4]);
//! gauss_legendre(&mut x, &mut w).unwrap();
//! gauss_lobatto_legendre(&mut x, &mut w).unwrap();
//! gauss_from_recurrence(&[0.0; 2], &[2.0, 1.0 / 3.0], &mut x, &mut w, &mut work[..2]).unwrap();
//! gauss_jacobi(0.0, 0.0, &mut x, &mut w, &mut work[..2]).unwrap();
//! let (mut a, mut b) = ([0.0; 2], [0.0; 2]);
//! lanczos(&x, &w, &mut a, &mut b, &mut work).unwrap();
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
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod family;
mod float;
mod recur;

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

pub use error::{Error, MAX_ORDER};
pub use family::Family;
pub use float::Float;

// Root-level re-exports of the routines. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the routines that the other rows wrote.
pub use chebyshev::{
    chebyshev_t, chebyshev_t_all, chebyshev_t_with_derivative, chebyshev_u, chebyshev_u_all,
    chebyshev_u_with_derivative,
};
pub use legendre::{legendre_p, legendre_p_all, legendre_p_with_derivative};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(!super::VERSION.is_empty());
    }
}
