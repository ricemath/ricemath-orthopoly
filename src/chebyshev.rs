//! Chebyshev polynomials of the first kind `T_n(x)` and of the second kind `U_n(x)`: value,
//! value with first derivative, and all orders at once.
//!
//! Source: the recurrence of DLMF 18.9.1 with the rows of Table 18.9.1 (read 2026-11-29):
//! `T_n`: `A_0 = 1`, `A_k = 2` (k >= 1), `B_k = 0`, `C_k = 1`; `U_n`: `A_k = 2`, `B_k = 0`,
//! `C_k = 1`. Written in the seed of the crate from these formulas. Spec:
//! `spec/chebyshev_t.yaml`, `spec/chebyshev_u.yaml`.

use crate::error::{Error, check_finite, check_order, check_slice};
use crate::float::Float;
use crate::recur;

pub(crate) fn coef_t<T: Float>(k: usize) -> (T, T, T) {
    (if k == 0 { T::ONE } else { T::TWO }, T::ZERO, T::ONE)
}

pub(crate) fn coef_u<T: Float>(_k: usize) -> (T, T, T) {
    (T::TWO, T::ZERO, T::ONE)
}

/// Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.
///
/// The Chebyshev polynomial of the first kind `T_n(x)`.
///
/// # Usage
///
/// Use for one value; use [`chebyshev_t_with_derivative`] for its slope, or
/// [`chebyshev_t_all`] for all orders. `n` is a nonnegative degree up to
/// [`crate::MAX_ORDER`]; `x` is a finite, dimensionless coordinate, not an angle.
/// On `[-1, 1]`, `|T_n(x)| <= 1`; outside it values can overflow to signed infinity.
///
/// For `T = f32`, `x`, the arithmetic and the results are `f32`; this routine
/// does not compute in `f64` and round. Expect `f32` rounding and earlier overflow.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`]: `n > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`]: `x` is NaN or infinite.
///
/// # How it fits
///
/// Chebyshev polynomials of the first kind use the weight `1 / sqrt(1 - x^2)` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. Only the two preceding values are kept as the order advances. Every finite `x` is accepted, and large results can overflow to infinity.
///
/// Choose [`chebyshev_t_with_derivative`] for the value and slope together. Choose [`chebyshev_t_all`] for many orders at the same point.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::chebyshev_t;
/// assert_eq!(chebyshev_t(3, 0.5_f64).unwrap(), -1.0);
/// ```
///
/// # See also
///
/// [`chebyshev_t_with_derivative`] also returns the slope. [`chebyshev_t_all`] fills consecutive degrees. [`crate::chebyshev_u`] uses the second kind.
///
/// # References
///
/// - Method: docs/methods/chebyshev.md#chebyshev_t
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eq. 18.9.1, Table 18.9.1; read 2026-11-29 (formula; read directly)
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, Table 18.3.1; read 2026-11-29 (range; read directly)
/// - Status: complete
pub fn chebyshev_t<T: Float>(n: usize, x: T) -> Result<T, Error> {
    check_order("n", n)?;
    check_finite("x", x)?;
    Ok(recur::value(n, x, coef_t))
}

/// Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.
///
/// `(T_n(x), T_n'(x))`, both by the recurrence (`T_n'(1) = n^2`).
///
/// # Usage
///
/// Use when both the value and derivative with respect to `x` are needed;
/// [`chebyshev_t`] computes only the value. `n` is a nonnegative degree up to
/// [`crate::MAX_ORDER`]; `x` is any finite, dimensionless coordinate, not an angle.
/// Endpoints `x = -1` and `x = 1` are accepted; outside `[-1, 1]` overflow is possible.
///
/// For `T = f32`, `x`, the arithmetic and the results are `f32`; this routine
/// does not compute in `f64` and round. Expect `f32` rounding and earlier overflow.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`]: `n > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`]: `x` is NaN or infinite.
///
/// # How it fits
///
/// Chebyshev polynomials of the first kind use the weight `1 / sqrt(1 - x^2)` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. The slope comes from differentiating the same recurrence without dividing by an endpoint factor. Every finite `x` is accepted, and large results can overflow to infinity.
///
/// Choose [`chebyshev_t`] when you only need the value. Use [`gauss_chebyshev_t`](crate::gauss_chebyshev_t) to get integration nodes and weights for this family.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::chebyshev_t_with_derivative;
/// assert_eq!(chebyshev_t_with_derivative(3, 1.0_f64).unwrap(), (1.0, 9.0));
/// ```
///
/// # See also
///
/// [`chebyshev_t`] evaluates one degree. [`chebyshev_t_all`] fills consecutive degrees. [`crate::chebyshev_u`] uses the second kind.
///
/// # References
///
/// - Method: docs/methods/chebyshev.md#chebyshev_t_with_derivative
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eq. 18.9.21; read 2026-11-29 (see-also; read directly)
/// - Status: complete
pub fn chebyshev_t_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error> {
    check_order("n", n)?;
    check_finite("x", x)?;
    Ok(recur::value_and_derivative(n, x, coef_t))
}

/// Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.
///
/// Writes `T_k(x)` into `out[k]` for every `k < out.len()`.
///
/// # Usage
///
/// Use for consecutive degrees at one finite, dimensionless coordinate `x`;
/// [`chebyshev_t`] computes just one degree. `out` must have between 1 and
/// `crate::MAX_ORDER + 1` entries: degree `n` needs `n + 1` slots.
/// `x` is a coordinate, not an angle; outside `[-1, 1]` values can overflow.
///
/// # Errors
///
/// - [`Error::EmptySlice`]: `out` is empty.
/// - [`Error::OrderTooLarge`]: `out.len() - 1 > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`]: `x` is NaN or infinite.
///
/// # How it fits
///
/// Chebyshev polynomials of the first kind use the weight `1 / sqrt(1 - x^2)` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. One forward pass writes each order into the matching output entry. Every finite `x` is accepted, and large results can overflow to infinity.
///
/// Choose [`chebyshev_t`] for one order. Choose [`chebyshev_t_with_derivative`] when you also need the slope.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::chebyshev_t_all;
/// let mut out = [0.0_f32; 4];
/// chebyshev_t_all(0.5, &mut out).unwrap();
/// assert_eq!(out, [1.0, 0.5, -0.5, -1.0]);
/// ```
///
/// # See also
///
/// [`chebyshev_t`] evaluates one degree. [`chebyshev_t_with_derivative`] also returns the slope. [`crate::chebyshev_u`] uses the second kind.
///
/// # References
///
/// - Same method as chebyshev_t; see its sources.
/// - Status: complete
pub fn chebyshev_t_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error> {
    check_slice("out", out.len(), 1)?;
    check_finite("x", x)?;
    recur::fill(x, out, coef_t);
    Ok(())
}

/// Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.
///
/// The Chebyshev polynomial of the second kind `U_n(x)`.
///
/// # Usage
///
/// Use for one value; use [`chebyshev_u_with_derivative`] for its slope, or
/// [`chebyshev_u_all`] for all orders. `n` is a nonnegative degree up to
/// [`crate::MAX_ORDER`]; `x` is a finite, dimensionless coordinate, not an angle.
/// On `[-1, 1]`, `|U_n(x)| <= n + 1`; outside it values can overflow to signed infinity.
///
/// For `T = f32`, `x`, the arithmetic and the results are `f32`; this routine
/// does not compute in `f64` and round. Expect `f32` rounding and earlier overflow.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`]: `n > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`]: `x` is NaN or infinite.
///
/// # How it fits
///
/// Chebyshev polynomials of the second kind use the weight `sqrt(1 - x^2)` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. Only the two preceding values are kept as the order advances. Every finite `x` is accepted, and large results can overflow to infinity.
///
/// Choose [`chebyshev_u_with_derivative`] for the value and slope together. Choose [`chebyshev_u_all`] for many orders at the same point.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::chebyshev_u;
/// assert_eq!(chebyshev_u(2, 0.5_f64).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// [`chebyshev_u_with_derivative`] also returns the slope. [`chebyshev_u_all`] fills consecutive degrees. [`crate::chebyshev_t`] uses the first kind.
///
/// # References
///
/// - Method: docs/methods/chebyshev.md#chebyshev_u
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eq. 18.9.1, Table 18.9.1; read 2026-11-29 (formula; read directly)
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, Table 18.3.1; read 2026-11-29 (range; read directly)
/// - Status: complete
pub fn chebyshev_u<T: Float>(n: usize, x: T) -> Result<T, Error> {
    check_order("n", n)?;
    check_finite("x", x)?;
    Ok(recur::value(n, x, coef_u))
}

/// Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.
///
/// `(U_n(x), U_n'(x))`, both by the recurrence.
///
/// # Usage
///
/// Use when both the value and derivative with respect to `x` are needed;
/// [`chebyshev_u`] computes only the value. `n` is a nonnegative degree up to
/// [`crate::MAX_ORDER`]; `x` is any finite, dimensionless coordinate, not an angle.
/// Endpoints `x = -1` and `x = 1` are accepted; outside `[-1, 1]` overflow is possible.
///
/// For `T = f32`, `x`, the arithmetic and the results are `f32`; this routine
/// does not compute in `f64` and round. Expect `f32` rounding and earlier overflow.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`]: `n > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`]: `x` is NaN or infinite.
///
/// # How it fits
///
/// Chebyshev polynomials of the second kind use the weight `sqrt(1 - x^2)` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. The slope comes from differentiating the same recurrence without dividing by an endpoint factor. Every finite `x` is accepted, and large results can overflow to infinity.
///
/// Choose [`chebyshev_u`] when you only need the value. Use [`gauss_chebyshev_u`](crate::gauss_chebyshev_u) to get integration nodes and weights for this family.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::chebyshev_u_with_derivative;
/// assert_eq!(chebyshev_u_with_derivative(2, 1.0_f64).unwrap(), (3.0, 8.0));
/// ```
///
/// # See also
///
/// [`chebyshev_u`] evaluates one degree. [`chebyshev_u_all`] fills consecutive degrees. [`crate::chebyshev_t`] uses the first kind.
///
/// # References
///
/// - Method: docs/methods/chebyshev.md#chebyshev_u_with_derivative
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eq. 18.9.19 with lambda = 1; read 2026-11-29 (see-also; read directly)
/// - Status: complete
pub fn chebyshev_u_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error> {
    check_order("n", n)?;
    check_finite("x", x)?;
    Ok(recur::value_and_derivative(n, x, coef_u))
}

/// Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.
///
/// Writes `U_k(x)` into `out[k]` for every `k < out.len()`.
///
/// # Usage
///
/// Use for consecutive degrees at one finite, dimensionless coordinate `x`;
/// [`chebyshev_u`] computes just one degree. `out` must have between 1 and
/// `crate::MAX_ORDER + 1` entries: degree `n` needs `n + 1` slots.
/// `x` is a coordinate, not an angle; outside `[-1, 1]` values can overflow.
///
/// For `T = f32`, `x`, the arithmetic and the results are `f32`; this routine
/// does not compute in `f64` and round. Expect `f32` rounding and earlier overflow.
///
/// # Errors
///
/// - [`Error::EmptySlice`]: `out` is empty.
/// - [`Error::OrderTooLarge`]: `out.len() - 1 > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`]: `x` is NaN or infinite.
///
/// # How it fits
///
/// Chebyshev polynomials of the second kind use the weight `sqrt(1 - x^2)` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. One forward pass writes each order into the matching output entry. Every finite `x` is accepted, and large results can overflow to infinity.
///
/// Choose [`chebyshev_u`] for one order. Choose [`chebyshev_u_with_derivative`] when you also need the slope.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::chebyshev_u_all;
/// let mut out = [0.0_f64; 3];
/// chebyshev_u_all(0.5, &mut out).unwrap();
/// assert_eq!(out, [1.0, 1.0, 0.0]);
/// ```
///
/// # See also
///
/// [`chebyshev_u`] evaluates one degree. [`chebyshev_u_with_derivative`] also returns the slope. [`crate::chebyshev_t`] uses the first kind.
///
/// # References
///
/// - Same method as chebyshev_u; see its sources.
/// - Status: complete
pub fn chebyshev_u_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error> {
    check_slice("out", out.len(), 1)?;
    check_finite("x", x)?;
    recur::fill(x, out, coef_u);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{chebyshev_t, chebyshev_u, chebyshev_u_all};
    use crate::error::{Error, MAX_ORDER};

    #[test]
    fn values_and_errors() {
        assert_eq!(chebyshev_t(0, 3.0_f32), Ok(1.0));
        assert_eq!(chebyshev_u(1, 3.0_f32), Ok(6.0));
        assert!(matches!(
            chebyshev_u(MAX_ORDER + 1, 0.0_f64),
            Err(Error::OrderTooLarge { name: "n", .. })
        ));
        assert!(matches!(
            chebyshev_t(1, f64::NEG_INFINITY),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert_eq!(
            chebyshev_u_all(0.5_f64, &mut []),
            Err(Error::EmptySlice { name: "out" })
        );
    }
}
