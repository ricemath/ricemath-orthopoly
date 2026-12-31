//! Legendre polynomials `P_n(x)`: value, value with first derivative, and all orders at once.
//!
//! Source: the recurrence of DLMF 18.9.1 with the Legendre row of Table 18.9.1,
//! `A_k = (2k + 1) / (k + 1)`, `B_k = 0`, `C_k = k / (k + 1)` (read 2026-11-29). Written in the
//! seed of the crate from that formula. Spec: `spec/legendre_p.yaml`.

use crate::error::{Error, check_finite, check_order, check_slice};
use crate::float::Float;
use crate::recur;

pub(crate) fn coef<T: Float>(k: usize) -> (T, T, T) {
    let k1 = T::from_usize(k + 1);
    (
        T::from_usize(2 * k + 1) / k1,
        T::ZERO,
        T::from_usize(k) / k1,
    )
}

/// Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.
///
/// The Legendre polynomial `P_n(x)`.
///
/// Every finite `x` is accepted. On `[-1, 1]`, `|P_n(x)| <= 1`; outside it the value grows
/// like `|x|^n` and is an infinity of the right sign when it is above the largest finite
/// value of the type.
///
/// # Usage
///
/// Use for the Legendre basis with unit weight on `[-1, 1]`.
/// Use [`legendre_p_with_derivative`] for the value and first derivative together.
/// `n` is a nonnegative integer order, at most [`crate::MAX_ORDER`].
/// `x` is dimensionless; every finite `x` is accepted.
/// `x = -1` and `x = 1` are valid; outside `[-1, 1]`, values can overflow.
/// Prefer `f64` when `f32` overflows; overflow is a result, not an error.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"n"`): `n > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// # How it fits
///
/// Legendre polynomials use the constant weight 1 on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. Only the two preceding values are kept as the order advances. Every finite `x` is accepted, and large results can overflow to infinity.
///
/// Choose [`legendre_p_with_derivative`] for the value and slope together. Choose [`legendre_p_all`] for many orders at the same point.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::legendre_p;
/// assert_eq!(legendre_p(2, 0.5_f64).unwrap(), -0.125);
/// ```
///
/// # See also
///
/// - [`legendre_p_with_derivative`] for value and first derivative.
/// - [`legendre_p_all`] for all orders in a caller slice.
/// - [`jacobi_p`](crate::jacobi_p) for nonzero Jacobi parameters.
///
/// # References
///
/// - Method: `docs/methods/legendre.md#legendre_p`
/// - NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.1, Table 18.9.1; read 2026-11-29` (formula; read directly)
/// - NIST Digital Library of Mathematical Functions (DLMF), `Table 18.3.1; read 2026-11-29` (range; read directly)
/// - Status: complete
pub fn legendre_p<T: Float>(n: usize, x: T) -> Result<T, Error> {
    check_order("n", n)?;
    check_finite("x", x)?;
    Ok(recur::value(n, x, coef))
}

/// Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.
///
/// `(P_n(x), P_n'(x))`, both by the recurrence (no division by `1 - x^2`, so `x = +-1` needs
/// no special case: `P_n'(1) = n (n + 1) / 2`).
///
/// # Usage
///
/// Use for the Legendre basis with unit weight on `[-1, 1]`.
/// Use [`legendre_p`] for only the value.
/// `n` is a nonnegative integer order, at most [`crate::MAX_ORDER`].
/// `x` is dimensionless; every finite `x` is accepted.
/// `x = -1` and `x = 1` are valid; outside `[-1, 1]`, values can overflow.
/// The returned derivative is with respect to `x`.
/// Prefer `f64` when `f32` overflows; overflow is a result, not an error.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"n"`): `n > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// # How it fits
///
/// Legendre polynomials use the constant weight 1 on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. The slope comes from differentiating the same recurrence without dividing by an endpoint factor. Every finite `x` is accepted, and large results can overflow to infinity.
///
/// Choose [`legendre_p`] when you only need the value. Use [`gauss_legendre`](crate::gauss_legendre()) to get integration nodes and weights for this family.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::legendre_p_with_derivative;
/// assert_eq!(legendre_p_with_derivative(2, 1.0_f64).unwrap(), (1.0, 3.0));
/// ```
///
/// # See also
///
/// - [`legendre_p`] for one polynomial value.
/// - [`legendre_p_all`] for all orders in a caller slice.
/// - [`jacobi_p`](crate::jacobi_p) for nonzero Jacobi parameters.
///
/// # References
///
/// - Method: `docs/methods/legendre.md#legendre_p_with_derivative`
/// - NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.15 (with alpha = beta = 0 through 18.9.19); read 2026-11-29` (see-also; read directly)
/// - Status: complete
pub fn legendre_p_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error> {
    check_order("n", n)?;
    check_finite("x", x)?;
    Ok(recur::value_and_derivative(n, x, coef))
}

/// Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.
///
/// Writes `P_k(x)` into `out[k]` for every `k < out.len()` (the order is `out.len() - 1`).
///
/// # Usage
///
/// Use for the Legendre basis with unit weight on `[-1, 1]`.
/// Use [`legendre_p`] for just one order.
/// `out` is caller-provided storage: lengths `1..=crate::MAX_ORDER + 1`
/// give orders `0..out.len()`; include a slot for order zero.
/// `x` is dimensionless; every finite `x` is accepted.
/// `x = -1` and `x = 1` are valid; outside `[-1, 1]`, values can overflow.
/// Prefer `f64` when `f32` overflows; overflow is a result, not an error.
///
/// # Errors
///
/// - [`Error::EmptySlice`] (name `"out"`): `out` is empty.
/// - [`Error::OrderTooLarge`] (name `"out"`): `out.len() - 1 > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// Checks the slice before parameters and `x`; errors leave `out` unchanged.
///
/// # How it fits
///
/// Legendre polynomials use the constant weight 1 on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. One forward pass writes each order into the matching output entry. Every finite `x` is accepted, and large results can overflow to infinity.
///
/// Choose [`legendre_p`] for one order. Choose [`legendre_p_with_derivative`] when you also need the slope.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::legendre_p_all;
/// let mut out = [0.0_f64; 3];
/// legendre_p_all(0.5, &mut out).unwrap();
/// assert_eq!(out, [1.0, 0.5, -0.125]);
/// ```
///
/// # See also
///
/// - [`legendre_p`] for one polynomial value.
/// - [`legendre_p_with_derivative`] for value and first derivative.
/// - [`jacobi_p`](crate::jacobi_p) for nonzero Jacobi parameters.
///
/// # References
///
/// - Same method as `legendre_p`; see its sources.
/// - Status: complete
pub fn legendre_p_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error> {
    check_slice("out", out.len(), 1)?;
    check_finite("x", x)?;
    recur::fill(x, out, coef);
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/legendre.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{legendre_p, legendre_p_all, legendre_p_with_derivative};
    use crate::error::{Error, MAX_ORDER};

    #[test]
    fn values_and_errors() {
        assert_eq!(legendre_p(0, 7.0_f32), Ok(1.0));
        assert_eq!(legendre_p(1, -0.25_f64), Ok(-0.25));
        assert_eq!(legendre_p_with_derivative(0, 0.5_f64), Ok((1.0, 0.0)));
        assert!(matches!(
            legendre_p(MAX_ORDER + 1, 0.5_f64),
            Err(Error::OrderTooLarge { name: "n", .. })
        ));
        assert!(matches!(
            legendre_p_with_derivative(2, f32::NAN),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        let mut out = [9.0_f64; 2];
        assert!(legendre_p_all(f64::INFINITY, &mut out).is_err());
        assert_eq!(out, [9.0, 9.0]);
        assert_eq!(
            legendre_p_all(0.5_f64, &mut []),
            Err(Error::EmptySlice { name: "out" })
        );
    }
}
