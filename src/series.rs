//! Clenshaw summation of Chebyshev and Legendre series without allocation.
//!
//! Specs: `spec/chebyshev_series.yaml` and `spec/legendre_series.yaml`.

use crate::error::{Error, check_finite, check_slice};
use crate::float::Float;

fn check_inputs<T: Float>(coeffs: &[T], x: T) -> Result<(), Error> {
    check_slice("coeffs", coeffs.len(), 1)?;
    for &c in coeffs {
        check_finite("coeffs", c)?;
    }
    check_finite("x", x)
}

/// Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.
///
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
/// # Usage
/// Use to sum a Chebyshev series from its coefficients; for Legendre coefficients
/// use [`legendre_series`]. `coeffs[k]` multiplies `T_k`: 1 to `MAX_ORDER + 1` finite values.
/// `x` is dimensionless and finite; the accuracy bound holds on `[-1, 1]` only.
/// Outside `[-1, 1]` the sum is not checked for overflow: a large `|x|` can
/// return `Ok` with an infinite value. One coefficient returns `coeffs[0]` for every `x`.
/// That bound is `16 eps sum |c_k|` in the type used; choose `f64` for a smaller `eps`.
/// Common mistakes: not mapping your interval onto `[-1, 1]` first; supplying coefficients
/// for a halved-first-term convention (`coeffs[0]` is added in full).
///
/// For `T = f32`, `coeffs`, `x`, the Clenshaw sum and the result are `f32`; this
/// routine does not compute in `f64` and round. Expect `f32` rounding and overflow.
///
/// # Errors
/// - [`Error::EmptySlice`] (name `"coeffs"`): no coefficients.
/// - [`Error::OrderTooLarge`] (name `"coeffs"`): degree exceeds [`crate::MAX_ORDER`].
/// - [`Error::InvalidInput`] (name `"coeffs"`): a coefficient is NaN or infinite.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// # How it fits
///
/// The result is the sum of `coeffs[k] * T_k(x)` over the supplied entries. [Clenshaw summation](https://en.wikipedia.org/wiki/Clenshaw_algorithm) works backward through the coefficients with two running values. The first coefficient is added in full. Every finite `x` is accepted, but the accuracy bound applies only on -1 to 1. Large values can overflow without an error.
///
/// Use [`chebyshev_t_all`](crate::chebyshev_t_all) to inspect the individual polynomial values. Choose [`legendre_series`] when your coefficients belong to the Legendre family.
///
/// # Examples
/// ```
/// use ricemath_orthopoly::chebyshev_series;
///
/// fn main() -> Result<(), ricemath_orthopoly::Error> {
///     // 1 + 2 T_1(1/2) + 3 T_2(1/2) = 1 + 1 - 3/2.
///     assert_eq!(chebyshev_series(&[1.0, 2.0, 3.0], 0.5_f64)?, 0.5);
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`legendre_series`]: the same summation for Legendre coefficients.
/// - [`chebyshev_t`](crate::chebyshev_t): one Chebyshev polynomial value.
/// - [`chebyshev_t_all`](crate::chebyshev_t_all): all values up to a degree, into a slice.
///
/// # References
///
/// - Method: `docs/methods/series.md#chebyshev_series`
/// - NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.1, Table 18.9.1; read 2026-11-29` (formula; read directly)
/// - A note on the summation of Chebyshev series, `missing` (see-also; not read)
/// - Status: complete
pub fn chebyshev_series<T: Float>(coeffs: &[T], x: T) -> Result<T, Error> {
    check_inputs(coeffs, x)?;
    let mut b1 = T::ZERO;
    let mut b2 = T::ZERO;
    let (&first, rest) = coeffs
        .split_first()
        .ok_or(Error::EmptySlice { name: "coeffs" })?;
    for &c in rest.iter().rev() {
        let b = c + T::TWO * (x * b1) - b2;
        b2 = b1;
        b1 = b;
    }
    Ok(first + x * b1 - b2)
}

/// Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.
///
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
/// # Usage
/// Use to sum a Legendre series from its coefficients; for Chebyshev coefficients
/// use [`chebyshev_series`]. `coeffs[k]` multiplies `P_k`: 1 to `MAX_ORDER + 1` finite values.
/// `x` is dimensionless and finite; the accuracy bound holds on `[-1, 1]` only.
/// Outside `[-1, 1]` the sum is not checked for overflow: a large `|x|` can
/// return `Ok` with an infinite value. One coefficient returns `coeffs[0]` for every `x`.
/// That bound is `16 eps sum |c_k|` in the type used; choose `f64` for a smaller `eps`.
/// Common mistakes: not mapping your interval onto `[-1, 1]` first; supplying coefficients
/// for a halved-first-term convention (`coeffs[0]` is added in full).
///
/// For `T = f32`, `coeffs`, `x`, the Clenshaw sum and the result are `f32`; this
/// routine does not compute in `f64` and round. Expect `f32` rounding and overflow.
///
/// # Errors
/// - [`Error::EmptySlice`] (name `"coeffs"`): no coefficients.
/// - [`Error::OrderTooLarge`] (name `"coeffs"`): degree exceeds [`crate::MAX_ORDER`].
/// - [`Error::InvalidInput`] (name `"coeffs"`): a coefficient is NaN or infinite.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// # How it fits
///
/// The result is the sum of `coeffs[k] * P_k(x)` over the supplied entries. [Clenshaw summation](https://en.wikipedia.org/wiki/Clenshaw_algorithm) works backward with the Legendre recurrence and two running values. The first coefficient is added in full. Every finite `x` is accepted, but the accuracy bound applies only on -1 to 1. Large values can overflow without an error.
///
/// Use [`legendre_p_all`](crate::legendre_p_all) to inspect the individual polynomial values. Choose [`chebyshev_series`] when your coefficients belong to the Chebyshev family.
///
/// # Examples
/// ```
/// use ricemath_orthopoly::legendre_series;
///
/// fn main() -> Result<(), ricemath_orthopoly::Error> {
///     // 1 + 2 P_1(1/2) + 3 P_2(1/2) = 1 + 1 - 3/8.
///     assert_eq!(legendre_series(&[1.0, 2.0, 3.0], 0.5_f64)?, 1.625);
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`chebyshev_series`]: the same summation for Chebyshev coefficients.
/// - [`legendre_p`](crate::legendre_p): one Legendre polynomial value.
/// - [`legendre_p_all`](crate::legendre_p_all): all values up to a degree, into a slice.
///
/// # References
///
/// - Method: `docs/methods/series.md#legendre_series`
/// - NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.1, Table 18.9.1; read 2026-11-29` (formula; read directly)
/// - A note on the summation of Chebyshev series, `missing` (see-also; not read)
/// - Status: complete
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

#[rustfmt::skip]
#[path = "generated/series.rs"]
mod forms;
pub use forms::*;
