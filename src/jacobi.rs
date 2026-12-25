//! Jacobi polynomials: values, first derivatives and all orders.
//! Spec: `spec/jacobi_p.yaml`.

use crate::error::{Error, check_finite, check_order, check_slice};
use crate::float::Float;
use crate::{Family, recur};

pub(crate) fn coef<T: Float>(k: usize, alpha: T, beta: T) -> (T, T, T) {
    let two = T::from_usize(2);
    let sum = alpha + beta;
    if k == 0 {
        return ((sum + two) / two, (alpha - beta) / two, T::ZERO);
    }
    let j = T::from_usize(k);
    let s = two * j + sum;
    let den = two * T::from_usize(k + 1) * (j + sum + T::ONE);
    (
        (s + T::ONE) * (s + two) / den,
        (s + T::ONE) * (alpha * alpha - beta * beta) / (den * s),
        two * (j + alpha) * (j + beta) * (s + two) / (den * s),
    )
}

/// Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.
///
/// The polynomial of order `n`.
///
/// `p_{k+1} = (A_k x + B_k) p_k - C_k p_{k-1}` with the Jacobi coefficients
/// of DLMF 18.9.2; `p_0 = 1`, `p_1 = ((alpha+beta+2)x + alpha-beta)/2`.
/// `alpha` and `beta` must be finite and greater than -1. Every finite `x` is accepted.
/// On overflow, the recurrence stops and returns infinity with the sign propagated
/// from the last finite term through the remaining `A_k x + B_k` factors (O5).
/// Source: DLMF 18.9.1 and Table 18.9.1 (spec read 2026-11-29).
///
/// # Usage
///
/// Use for the weight `(1-x)^alpha (1+x)^beta` on `[-1, 1]`.
/// Use [`jacobi_p_with_derivative`] for the value and first derivative together.
/// `n` is a nonnegative integer order, at most [`crate::MAX_ORDER`].
/// `x`, `alpha` and `beta` are dimensionless; every finite `x` is accepted.
/// `alpha` and `beta` must each be finite and greater than `-1`, excluding `-1`.
///
/// For `T = f32`, `x`, `alpha`, `beta`, the arithmetic and the results are `f32`; this routine
/// does not compute in `f64` and round. Expect `f32` rounding and earlier overflow.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"n"`): `n > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"alpha"` or `"beta"`): that parameter is
///   NaN, infinite or at most `-1`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// # How it fits
///
/// Jacobi polynomials use the weight `(1 - x)^alpha (1 + x)^beta` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. Only the two preceding values are kept as the order advances. Every finite `x` is accepted, and large results can overflow to infinity.
///
/// Choose [`jacobi_p_with_derivative`] for the value and slope together. Choose [`jacobi_p_all`] for many orders at the same point.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::jacobi_p;
/// assert_eq!(jacobi_p(1, 0.0, 0.0, 1.0_f64).unwrap(), 1.0);
/// ```
///
/// # See also
///
/// - [`jacobi_p_with_derivative`] for value and first derivative.
/// - [`jacobi_p_all`] for all orders in a caller slice.
/// - [`legendre_p`](crate::legendre_p) for `alpha = beta = 0` specialization.
///
/// # References
///
/// - Method: docs/methods/jacobi.md#jacobi_p
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eq. 18.9.1, Table 18.9.1; read 2026-11-29 (formula; read directly)
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eq. 18.9.2; read 2026-11-29 (formula; read directly)
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, Table 18.3.1; read 2026-11-29 (range; read directly)
/// - Status: complete
pub fn jacobi_p<T: Float>(n: usize, alpha: T, beta: T, x: T) -> Result<T, Error> {
    check_order("n", n)?;
    Family::Jacobi { alpha, beta }.check()?;
    check_finite("x", x)?;
    Ok(recur::value(n, x, |k| coef(k, alpha, beta)))
}

/// Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.
///
/// The polynomial of order `n` and its first derivative, by differentiating the recurrence.
///
/// `p_{k+1} = (A_k x + B_k) p_k - C_k p_{k-1}` with the Jacobi coefficients
/// of DLMF 18.9.2; `p_0 = 1`, `p_1 = ((alpha+beta+2)x + alpha-beta)/2`.
/// `alpha` and `beta` must be finite and greater than -1. Every finite `x` is accepted.
/// On overflow, the recurrence stops and returns infinity with the sign propagated
/// from the last finite term through the remaining `A_k x + B_k` factors (O5).
/// Source: DLMF 18.9.1 and Table 18.9.1 (spec read 2026-11-29).
///
/// # Usage
///
/// Use for the weight `(1-x)^alpha (1+x)^beta` on `[-1, 1]`.
/// Use [`jacobi_p`] for only the value.
/// `n` is a nonnegative integer order, at most [`crate::MAX_ORDER`].
/// `x`, `alpha` and `beta` are dimensionless; every finite `x` is accepted.
/// `alpha` and `beta` must each be finite and greater than `-1`, excluding `-1`.
/// The returned derivative is with respect to `x`.
///
/// For `T = f32`, `x`, `alpha`, `beta`, the arithmetic and the results are `f32`; this routine
/// does not compute in `f64` and round. Expect `f32` rounding and earlier overflow.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"n"`): `n > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"alpha"` or `"beta"`): that parameter is
///   NaN, infinite or at most `-1`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// # How it fits
///
/// Jacobi polynomials use the weight `(1 - x)^alpha (1 + x)^beta` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. The slope comes from differentiating the same recurrence without dividing by an endpoint factor. Every finite `x` is accepted, and large results can overflow to infinity.
///
/// Choose [`jacobi_p`] when you only need the value. Use [`gauss_jacobi`](crate::gauss_jacobi) to get integration nodes and weights for this family.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::jacobi_p_with_derivative;
/// assert_eq!(jacobi_p_with_derivative(1, 0.0, 0.0, 1.0_f64).unwrap(), (1.0, 1.0));
/// ```
///
/// # See also
///
/// - [`jacobi_p`] for one polynomial value.
/// - [`jacobi_p_all`] for all orders in a caller slice.
/// - [`legendre_p`](crate::legendre_p) for `alpha = beta = 0` specialization.
///
/// # References
///
/// - Method: docs/methods/jacobi.md#jacobi_p_with_derivative
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eq. 18.9.15; read 2026-11-29 (see-also; read directly)
/// - Status: complete
pub fn jacobi_p_with_derivative<T: Float>(
    n: usize,
    alpha: T,
    beta: T,
    x: T,
) -> Result<(T, T), Error> {
    check_order("n", n)?;
    Family::Jacobi { alpha, beta }.check()?;
    check_finite("x", x)?;
    Ok(recur::value_and_derivative(n, x, |k| coef(k, alpha, beta)))
}

/// Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.
///
/// Writes the polynomial of order `k` to `out[k]` for every `k < out.len()`.
///
/// `p_{k+1} = (A_k x + B_k) p_k - C_k p_{k-1}` with the Jacobi coefficients
/// of DLMF 18.9.2; `p_0 = 1`, `p_1 = ((alpha+beta+2)x + alpha-beta)/2`.
/// `alpha` and `beta` must be finite and greater than -1. Every finite `x` is accepted.
/// On overflow, the recurrence stops and returns infinity with the sign propagated
/// from the last finite term through the remaining `A_k x + B_k` factors (O5).
/// Source: DLMF 18.9.1 and Table 18.9.1 (spec read 2026-11-29).
///
/// # Usage
///
/// Use for the weight `(1-x)^alpha (1+x)^beta` on `[-1, 1]`.
/// Use [`jacobi_p`] for just one order.
/// `out` is caller-provided storage: lengths `1..=crate::MAX_ORDER + 1`
/// give orders `0..out.len()`; include a slot for order zero.
/// `x`, `alpha` and `beta` are dimensionless; every finite `x` is accepted.
/// `alpha` and `beta` must each be finite and greater than `-1`, excluding `-1`.
///
/// For `T = f32`, `x`, `alpha`, `beta`, the arithmetic and the results are `f32`; this routine
/// does not compute in `f64` and round. Expect `f32` rounding and earlier overflow.
///
/// # Errors
///
/// - [`Error::EmptySlice`] (name `"out"`): `out` is empty.
/// - [`Error::OrderTooLarge`] (name `"out"`): `out.len() - 1 > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"alpha"` or `"beta"`): that parameter is
///   NaN, infinite or at most `-1`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// Checks the slice before parameters and `x`; errors leave `out` unchanged.
///
/// # How it fits
///
/// Jacobi polynomials use the weight `(1 - x)^alpha (1 + x)^beta` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. One forward pass writes each order into the matching output entry. Every finite `x` is accepted, and large results can overflow to infinity.
///
/// Choose [`jacobi_p`] for one order. Choose [`jacobi_p_with_derivative`] when you also need the slope.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::jacobi_p_all;
/// let mut out = [0.0_f64; 2];
/// jacobi_p_all(0.0, 0.0, 1.0, &mut out).unwrap();
/// assert_eq!(out, [1.0, 1.0]);
/// ```
///
/// # See also
///
/// - [`jacobi_p`] for one polynomial value.
/// - [`jacobi_p_with_derivative`] for value and first derivative.
/// - [`legendre_p`](crate::legendre_p) for `alpha = beta = 0` specialization.
///
/// # References
///
/// - Same method as jacobi_p; see its sources.
/// - Status: complete
pub fn jacobi_p_all<T: Float>(alpha: T, beta: T, x: T, out: &mut [T]) -> Result<(), Error> {
    check_slice("out", out.len(), 1)?;
    Family::Jacobi { alpha, beta }.check()?;
    check_finite("x", x)?;
    recur::fill(x, out, |k| coef(k, alpha, beta));
    Ok(())
}
