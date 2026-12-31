//! Gegenbauer polynomials: values, first derivatives and all orders.
//! Spec: `spec/gegenbauer_c.yaml`.

use crate::error::{Error, check_finite, check_order, check_slice};
use crate::float::Float;
use crate::{Family, recur};

pub(crate) fn coef<T: Float>(k: usize, lambda: T) -> (T, T, T) {
    let j = T::from_usize(k);
    let next = T::from_usize(k + 1);
    let two = T::from_usize(2);
    (
        two * (j + lambda) / next,
        T::ZERO,
        (j + two * lambda - T::ONE) / next,
    )
}

/// Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.
///
/// The polynomial of order `n`.
///
/// `(k+1) p_{k+1} = 2(k+lambda) x p_k - (k+2lambda-1) p_{k-1}`.
/// `lambda` must be finite, greater than -1/2 and nonzero. Every finite `x` is accepted.
/// On overflow, the recurrence stops and returns infinity with the sign propagated
/// from the last finite term through the remaining `A_k x + B_k` factors (O5).
/// Source: DLMF 18.9.1 and Table 18.9.1 (spec read 2026-11-29).
///
/// # Usage
///
/// Evaluate one Gegenbauer polynomial at dimensionless `x` with dimensionless
/// `lambda`. Use [`gegenbauer_c_with_derivative`] for its slope or
/// [`gegenbauer_c_all`] for consecutive orders. Require `0 <= n <= MAX_ORDER`,
/// finite `x`, and finite `lambda > -1/2`, `lambda != 0`.
/// `x` may lie outside `[-1, 1]`; growth there can overflow to signed infinity.
/// Do not use `lambda = 0` for the Chebyshev limit; use [`crate::chebyshev_t`].
///
/// For `T = f32`, `x`, `lambda`, the arithmetic and the results are `f32`; this routine
/// does not compute in `f64` and round. Expect `f32` rounding and earlier overflow.
///
/// # Errors
///
/// `n > MAX_ORDER` gives [`Error::OrderTooLarge`] named `"n"`. Invalid
/// `lambda` (nonfinite, `<= -1/2`, or zero) or nonfinite `x` gives
/// [`Error::InvalidInput`] named for that input.
///
/// # How it fits
///
/// Gegenbauer polynomials use the weight `(1 - x^2)^(lambda - 1/2)` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. Only the two preceding values are kept as the order advances. Every finite `x` is accepted, and large results can overflow to infinity.
///
/// Choose [`gegenbauer_c_with_derivative`] for the value and slope together. Choose [`gegenbauer_c_all`] for many orders at the same point.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::gegenbauer_c;
/// assert_eq!(gegenbauer_c(1, 1.0, 1.0_f64), Ok(2.0));
/// ```
///
/// # See also
///
/// [`gegenbauer_c_with_derivative`] also returns the slope;
/// [`gegenbauer_c_all`] fills all orders;
/// [`crate::gauss_gegenbauer`] constructs a quadrature rule.
///
/// # References
///
/// - Method: `docs/methods/gegenbauer.md#gegenbauer_c`
/// - NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.1, Table 18.9.1; read 2026-11-29` (formula; read directly)
/// - NIST Digital Library of Mathematical Functions (DLMF), `Table 18.3.1; read 2026-11-29` (range; read directly)
/// - Status: complete
pub fn gegenbauer_c<T: Float>(n: usize, lambda: T, x: T) -> Result<T, Error> {
    check_order("n", n)?;
    Family::Gegenbauer { lambda }.check()?;
    check_finite("x", x)?;
    Ok(recur::value(n, x, |k| coef(k, lambda)))
}

/// Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.
///
/// The polynomial of order `n` and its first derivative, by differentiating the recurrence.
///
/// `(k+1) p_{k+1} = 2(k+lambda) x p_k - (k+2lambda-1) p_{k-1}`.
/// `lambda` must be finite, greater than -1/2 and nonzero. Every finite `x` is accepted.
/// On overflow, the recurrence stops and returns infinity with the sign propagated
/// from the last finite term through the remaining `A_k x + B_k` factors (O5).
/// Source: DLMF 18.9.1 and Table 18.9.1 (spec read 2026-11-29).
///
/// # Usage
///
/// Evaluate a Gegenbauer polynomial and its derivative with respect to the
/// dimensionless coordinate `x`. Use [`gegenbauer_c`] when only the value is needed.
/// Require `0 <= n <= MAX_ORDER`, finite `x`, and dimensionless, finite
/// `lambda > -1/2`, `lambda != 0`. Endpoints `x = -1` and `x = 1` are valid.
/// Outside `[-1, 1]` growth can overflow; `lambda = 0` is not a supported limit.
///
/// For `T = f32`, `x`, `lambda`, the arithmetic and the results are `f32`; this routine
/// does not compute in `f64` and round. Expect `f32` rounding and earlier overflow.
///
/// # Errors
///
/// `n > MAX_ORDER` gives [`Error::OrderTooLarge`] named `"n"`. Invalid
/// `lambda` (nonfinite, `<= -1/2`, or zero) or nonfinite `x` gives
/// [`Error::InvalidInput`] named for that input.
///
/// # How it fits
///
/// Gegenbauer polynomials use the weight `(1 - x^2)^(lambda - 1/2)` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. The slope comes from differentiating the same recurrence without dividing by an endpoint factor. Every finite `x` is accepted, and large results can overflow to infinity.
///
/// Choose [`gegenbauer_c`] when you only need the value. Use [`gauss_gegenbauer`](crate::gauss_gegenbauer) to get integration nodes and weights for this family.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::gegenbauer_c_with_derivative;
/// assert_eq!(gegenbauer_c_with_derivative(1, 1.0, 1.0_f64), Ok((2.0, 2.0)));
/// ```
///
/// # See also
///
/// [`gegenbauer_c`] returns only the value;
/// [`gegenbauer_c_all`] fills values for consecutive orders.
///
/// # References
///
/// - Method: `docs/methods/gegenbauer.md#gegenbauer_c_with_derivative`
/// - NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.19; read 2026-11-29` (see-also; read directly)
/// - Status: complete
pub fn gegenbauer_c_with_derivative<T: Float>(n: usize, lambda: T, x: T) -> Result<(T, T), Error> {
    check_order("n", n)?;
    Family::Gegenbauer { lambda }.check()?;
    check_finite("x", x)?;
    Ok(recur::value_and_derivative(n, x, |k| coef(k, lambda)))
}

/// Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.
///
/// Writes the polynomial of order `k` to `out[k]` for every `k < out.len()`.
///
/// `(k+1) p_{k+1} = 2(k+lambda) x p_k - (k+2lambda-1) p_{k-1}`.
/// `lambda` must be finite, greater than -1/2 and nonzero. Every finite `x` is accepted.
/// On overflow, the recurrence stops and returns infinity with the sign propagated
/// from the last finite term through the remaining `A_k x + B_k` factors (O5).
/// Source: DLMF 18.9.1 and Table 18.9.1 (spec read 2026-11-29).
///
/// # Usage
///
/// Evaluate consecutive orders at one dimensionless `x`; use [`gegenbauer_c`]
/// for a single order or [`gegenbauer_c_with_derivative`] for a slope.
/// Supply `1 <= out.len() <= MAX_ORDER + 1`; the last order is `out.len() - 1`.
/// Require finite `x` and dimensionless, finite `lambda > -1/2`, `lambda != 0`.
/// An empty output is invalid. Outside `[-1, 1]`, later terms may overflow
/// and are filled with signed infinities.
///
/// For `T = f32`, `x`, `lambda`, the arithmetic and the results are `f32`; this routine
/// does not compute in `f64` and round. Expect `f32` rounding and earlier overflow.
///
/// # Errors
///
/// Empty `out` gives [`Error::EmptySlice`]; order `out.len() - 1 > MAX_ORDER`
/// gives [`Error::OrderTooLarge`], both named `"out"`. Nonfinite `x` or
/// invalid `lambda` (nonfinite, `<= -1/2`, or zero) gives [`Error::InvalidInput`]
/// named for that input. Checks precede all writes.
///
/// # How it fits
///
/// Gegenbauer polynomials use the weight `(1 - x^2)^(lambda - 1/2)` on -1 to 1. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. One forward pass writes each order into the matching output entry. Every finite `x` is accepted, and large results can overflow to infinity.
///
/// Choose [`gegenbauer_c`] for one order. Choose [`gegenbauer_c_with_derivative`] when you also need the slope.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::gegenbauer_c_all;
/// let mut out = [0.0_f64; 2];
/// gegenbauer_c_all(1.0, 1.0, &mut out).unwrap();
/// assert_eq!(out, [1.0, 2.0]);
/// ```
///
/// # See also
///
/// [`gegenbauer_c`] evaluates just one order;
/// [`gegenbauer_c_with_derivative`] returns a value and its slope.
///
/// # References
///
/// - Same method as `gegenbauer_c`; see its sources.
/// - Status: complete
pub fn gegenbauer_c_all<T: Float>(lambda: T, x: T, out: &mut [T]) -> Result<(), Error> {
    check_slice("out", out.len(), 1)?;
    Family::Gegenbauer { lambda }.check()?;
    check_finite("x", x)?;
    recur::fill(x, out, |k| coef(k, lambda));
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/gegenbauer.rs"]
mod forms;
pub use forms::*;
