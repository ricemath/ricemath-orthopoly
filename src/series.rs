//! Clenshaw summation of Chebyshev and Legendre series without allocation.
//!
//! Specs: `spec/chebyshev_series.yaml` and `spec/legendre_series.yaml`.
#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]

use crate::error::{Error, check_finite, check_slice};
use crate::float::Float;

fn check_inputs<T: Float>(coeffs: &[T], x: T) -> Result<(), Error> {
    check_slice("coeffs", coeffs.len(), 1)?;
    for &c in coeffs {
        check_finite("coeffs", c)?;
    }
    check_finite("x", x)
}

/// Computes `sum_{k=0}^{N-1} coeffs[k] T_k(x)`, with `N = coeffs.len()`.
///
/// Clenshaw starts with `b_N = b_{N+1} = 0` and works backwards:
/// `b_k = c_k + 2 x b_{k+1} - b_{k+2}` for `k >= 1`, then returns
/// `c_0 + x b_1 - b_2`. It uses two accumulators and no allocation.
/// Every finite `x` is accepted; the fixture accuracy bound applies on `[-1, 1]`.
///
/// Sources: Clenshaw (1955), *A note on the summation of Chebyshev series*
/// (`read: none`); DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29),
/// with `A_0 = 1`, `A_k = 2` for `k >= 1`, and `C_k = 1`.
///
/// # Errors
///
/// - [`Error::EmptySlice`] (name `"coeffs"`): no coefficients.
/// - [`Error::OrderTooLarge`] (name `"coeffs"`): degree exceeds [`crate::MAX_ORDER`].
/// - [`Error::InvalidInput`] (name `"coeffs"` or `"x"`): a coefficient or `x` is not finite.
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::series::chebyshev_series;
/// // 1 + 2 T_1(1/2) + 3 T_2(1/2) = 1 + 1 - 3/2.
/// assert_eq!(chebyshev_series(&[1.0, 2.0, 3.0], 0.5_f64), Ok(0.5));
/// ```
pub fn chebyshev_series<T: Float>(coeffs: &[T], x: T) -> Result<T, Error> {
    check_inputs(coeffs, x)?;
    let mut b1 = T::ZERO;
    let mut b2 = T::ZERO;
    for &c in coeffs[1..].iter().rev() {
        let b = c + T::TWO * (x * b1) - b2;
        b2 = b1;
        b1 = b;
    }
    Ok(coeffs[0] + x * b1 - b2)
}

/// Computes `sum_{k=0}^{N-1} coeffs[k] P_k(x)`, with `N = coeffs.len()`.
///
/// Clenshaw starts with `b_N = b_{N+1} = 0` and works backwards:
/// `b_k = c_k + A_k x b_{k+1} - C_{k+1} b_{k+2}`, returning `b_0`, where
/// `A_k = (2k + 1)/(k + 1)` and `C_k = k/(k + 1)`.
/// It uses two accumulators and no allocation. Every finite `x` is accepted;
/// the fixture accuracy bound applies on `[-1, 1]`.
///
/// Sources: Clenshaw (1955), *A note on the summation of Chebyshev series*
/// (`read: none`); DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29).
///
/// # Errors
///
/// As [`chebyshev_series`]: `coeffs` must be nonempty with degree at most
/// [`crate::MAX_ORDER`], and every coefficient and `x` must be finite.
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::series::legendre_series;
/// // 1 + 2 P_1(1/2) + 3 P_2(1/2) = 1 + 1 - 3/8.
/// assert_eq!(legendre_series(&[1.0, 2.0, 3.0], 0.5_f64), Ok(1.625));
/// ```
pub fn legendre_series<T: Float>(coeffs: &[T], x: T) -> Result<T, Error> {
    check_inputs(coeffs, x)?;
    let mut b1 = T::ZERO;
    let mut b2 = T::ZERO;
    for (k, &c) in coeffs.iter().enumerate().rev() {
        let k1 = T::from_usize(k + 1);
        let a = T::from_usize(2 * k + 1) / k1;
        let c_next = k1 / T::from_usize(k + 2);
        let b = c + a * (x * b1) - c_next * b2;
        b2 = b1;
        b1 = b;
    }
    Ok(b1)
}
