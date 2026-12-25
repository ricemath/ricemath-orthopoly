//! Laguerre polynomials `L_n(x)` and generalized Laguerre polynomials `L_n^(alpha)(x)`.
//!
//! Sources via `spec/laguerre_l.yaml` and `spec/gen_laguerre_l.yaml`: DLMF 18.9.1 and
//! Table 18.9.1 (read by the spec author 2026-11-29). Values and derivatives use the
//! shared forward recurrence, starting with `p_0 = 1` and `p_0' = 0`.

use crate::Family;
use crate::error::{Error, check_finite, check_order, check_slice};
use crate::float::Float;
use crate::recur;

pub(crate) fn coef<T: Float>(k: usize, alpha: T) -> (T, T, T) {
    let k1 = T::from_usize(k + 1);
    (
        -T::ONE / k1,
        (T::from_usize(2 * k + 1) + alpha) / k1,
        (T::from_usize(k) + alpha) / k1,
    )
}

/// Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.
///
/// The Laguerre polynomial `L_n(x)`.
///
/// Uses `(k+1) L_{k+1} = (2k+1-x) L_k - k L_{k-1}`; source via
/// `spec/laguerre_l.yaml`: DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29).
/// On overflow, returns infinity with the sign propagated from the last finite term
/// by the remaining recurrence factors (correct outside the interval of zeros).
///
/// # Usage
///
/// Use for the weight `exp(-x)` on `[0, infinity)` (generalized `alpha = 0`).
/// Use [`laguerre_l_with_derivative`] for the value and first derivative together.
/// `n` is a nonnegative integer order, at most [`crate::MAX_ORDER`].
/// `x` is dimensionless; every finite `x` is accepted.
/// Negative `x` is accepted even though it is outside the weight's support.
/// Prefer `f64` when `f32` overflows; overflow is a result, not an error.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"n"`): `n > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// # How it fits
///
/// Laguerre polynomials use the weight `exp(-x)` from 0 to infinity. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. Only the two preceding values are kept as the order advances. Every finite `x` is accepted, and large results can overflow to infinity.
///
/// Choose [`laguerre_l_with_derivative`] for the value and slope together. Choose [`laguerre_l_all`] for many orders at the same point.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::laguerre_l;
/// assert_eq!(laguerre_l(2, 1.0_f64).unwrap(), -0.5);
/// ```
///
/// # See also
///
/// - [`laguerre_l_with_derivative`] for value and first derivative.
/// - [`laguerre_l_all`] for all orders in a caller slice.
/// - [`gen_laguerre_l`] for nonzero `alpha`.
///
/// # References
///
/// - Method: docs/methods/laguerre.md#laguerre_l
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eq. 18.9.1, Table 18.9.1; read 2026-11-29 (formula; read directly)
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, Table 18.3.1; read 2026-11-29 (range; read directly)
/// - Status: complete
pub fn laguerre_l<T: Float>(n: usize, x: T) -> Result<T, Error> {
    check_order("n", n)?;
    check_finite("x", x)?;
    Ok(recur::value(n, x, |k| coef(k, T::ZERO)))
}

/// Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.
///
/// `(L_n(x), L_n'(x))` from the recurrence and its derivative.
///
/// Uses `(k+1) L_{k+1} = (2k+1-x) L_k - k L_{k-1}`; source via
/// `spec/laguerre_l.yaml`: DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29).
/// Overflow returns infinities with signs propagated by the remaining recurrence
/// factors from the last finite terms (correct outside the interval of zeros).
///
/// # Usage
///
/// Use for the weight `exp(-x)` on `[0, infinity)` (generalized `alpha = 0`).
/// Use [`laguerre_l`] for only the value.
/// `n` is a nonnegative integer order, at most [`crate::MAX_ORDER`].
/// `x` is dimensionless; every finite `x` is accepted.
/// Negative `x` is accepted even though it is outside the weight's support.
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
/// Laguerre polynomials use the weight `exp(-x)` from 0 to infinity. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. The slope comes from differentiating the same recurrence without dividing by an endpoint factor. Every finite `x` is accepted, and large results can overflow to infinity.
///
/// Choose [`laguerre_l`] when you only need the value. Use [`gauss_laguerre`](crate::gauss_laguerre) to get integration nodes and weights for this family.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::laguerre_l_with_derivative;
/// assert_eq!(laguerre_l_with_derivative(2, 1.0_f64).unwrap(), (-0.5, -1.0));
/// ```
///
/// # See also
///
/// - [`laguerre_l`] for one polynomial value.
/// - [`laguerre_l_all`] for all orders in a caller slice.
/// - [`gen_laguerre_l`] for nonzero `alpha`.
///
/// # References
///
/// - Method: docs/methods/laguerre.md#laguerre_l_with_derivative
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eq. 18.9.23; read 2026-11-29 (see-also; read directly)
/// - Status: complete
pub fn laguerre_l_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error> {
    check_order("n", n)?;
    check_finite("x", x)?;
    Ok(recur::value_and_derivative(n, x, |k| coef(k, T::ZERO)))
}

/// Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.
///
/// Writes `L_k(x)` into `out[k]` for every `k < out.len()`.
///
/// Uses `(k+1) L_{k+1} = (2k+1-x) L_k - k L_{k-1}`; source via
/// `spec/laguerre_l.yaml`: DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29).
/// After overflow, fills with infinities whose signs follow the remaining recurrence
/// factors from the last finite term (correct outside the interval of zeros).
///
/// # Usage
///
/// Use for the weight `exp(-x)` on `[0, infinity)` (generalized `alpha = 0`).
/// Use [`laguerre_l`] for just one order.
/// `out` is caller-provided storage: lengths `1..=crate::MAX_ORDER + 1`
/// give orders `0..out.len()`; include a slot for order zero.
/// `x` is dimensionless; every finite `x` is accepted.
/// Negative `x` is accepted even though it is outside the weight's support.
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
/// Laguerre polynomials use the weight `exp(-x)` from 0 to infinity. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. One forward pass writes each order into the matching output entry. Every finite `x` is accepted, and large results can overflow to infinity.
///
/// Choose [`laguerre_l`] for one order. Choose [`laguerre_l_with_derivative`] when you also need the slope.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::laguerre_l_all;
/// let mut out = [0.0_f64; 3];
/// laguerre_l_all(1.0, &mut out).unwrap();
/// assert_eq!(out, [1.0, 0.0, -0.5]);
/// ```
///
/// # See also
///
/// - [`laguerre_l`] for one polynomial value.
/// - [`laguerre_l_with_derivative`] for value and first derivative.
/// - [`gen_laguerre_l`] for nonzero `alpha`.
///
/// # References
///
/// - Same method as laguerre_l; see its sources.
/// - Status: complete
pub fn laguerre_l_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error> {
    check_slice("out", out.len(), 1)?;
    check_finite("x", x)?;
    recur::fill(x, out, |k| coef(k, T::ZERO));
    Ok(())
}

/// Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.
///
/// The generalized Laguerre polynomial `L_n^(alpha)(x)`.
///
/// Uses `(k+1) p_{k+1} = (2k+1+alpha-x) p_k - (k+alpha) p_{k-1}`; source via
/// `spec/gen_laguerre_l.yaml`: DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29).
/// On overflow, returns infinity with the sign propagated from the last finite term
/// by the remaining recurrence factors (correct outside the interval of zeros).
///
/// # Usage
///
/// Use for the weight `x^alpha exp(-x)` on `[0, infinity)`.
/// Use [`gen_laguerre_l_with_derivative`] for the value and first derivative together.
/// `n` is a nonnegative integer order, at most [`crate::MAX_ORDER`].
/// `x` and `alpha` are dimensionless; every finite `x` is accepted.
/// `alpha` must be finite and greater than `-1`; negative `x` is accepted.
/// Prefer `f64` when `f32` overflows; overflow is a result, not an error.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"n"`): `n > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"alpha"`): `alpha` is NaN, infinite or at most `-1`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// # How it fits
///
/// Generalized Laguerre polynomials use the weight `x^alpha exp(-x)` from 0 to infinity. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. Only the two preceding values are kept as the order advances. Every finite `x` is accepted, and large results can overflow to infinity.
///
/// Choose [`gen_laguerre_l_with_derivative`] for the value and slope together. Choose [`gen_laguerre_l_all`] for many orders at the same point.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::gen_laguerre_l;
/// assert_eq!(gen_laguerre_l(2, 1.0_f64, 1.0).unwrap(), 0.5);
/// ```
///
/// # See also
///
/// - [`gen_laguerre_l_with_derivative`] for value and first derivative.
/// - [`gen_laguerre_l_all`] for all orders in a caller slice.
/// - [`laguerre_l`] for `alpha = 0` specialization.
///
/// # References
///
/// - Method: docs/methods/laguerre.md#gen_laguerre_l
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eq. 18.9.1, Table 18.9.1; read 2026-11-29 (formula; read directly)
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, Table 18.3.1; read 2026-11-29 (range; read directly)
/// - Status: complete
pub fn gen_laguerre_l<T: Float>(n: usize, alpha: T, x: T) -> Result<T, Error> {
    check_order("n", n)?;
    Family::Laguerre { alpha }.check()?;
    check_finite("x", x)?;
    Ok(recur::value(n, x, |k| coef(k, alpha)))
}

/// Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.
///
/// `(L_n^(alpha)(x), (L_n^(alpha))'(x))` from the recurrence and its derivative.
///
/// Uses `(k+1) p_{k+1} = (2k+1+alpha-x) p_k - (k+alpha) p_{k-1}`; source via
/// `spec/gen_laguerre_l.yaml`: DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29).
/// Overflow returns infinities with signs propagated by the remaining recurrence
/// factors from the last finite terms (correct outside the interval of zeros).
///
/// # Usage
///
/// Use for the weight `x^alpha exp(-x)` on `[0, infinity)`.
/// Use [`gen_laguerre_l`] for only the value.
/// `n` is a nonnegative integer order, at most [`crate::MAX_ORDER`].
/// `x` and `alpha` are dimensionless; every finite `x` is accepted.
/// `alpha` must be finite and greater than `-1`; negative `x` is accepted.
/// The returned derivative is with respect to `x`.
/// Prefer `f64` when `f32` overflows; overflow is a result, not an error.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"n"`): `n > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"alpha"`): `alpha` is NaN, infinite or at most `-1`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// # How it fits
///
/// Generalized Laguerre polynomials use the weight `x^alpha exp(-x)` from 0 to infinity. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. The slope comes from differentiating the same recurrence without dividing by an endpoint factor. Every finite `x` is accepted, and large results can overflow to infinity.
///
/// Choose [`gen_laguerre_l`] when you only need the value. Use [`gauss_gen_laguerre`](crate::gauss_gen_laguerre) to get integration nodes and weights for this family.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::gen_laguerre_l_with_derivative;
/// assert_eq!(gen_laguerre_l_with_derivative(2, 1.0_f64, 1.0).unwrap(), (0.5, -2.0));
/// ```
///
/// # See also
///
/// - [`gen_laguerre_l`] for one polynomial value.
/// - [`gen_laguerre_l_all`] for all orders in a caller slice.
/// - [`laguerre_l`] for `alpha = 0` specialization.
///
/// # References
///
/// - Method: docs/methods/laguerre.md#gen_laguerre_l_with_derivative
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eq. 18.9.23; read 2026-11-29 (see-also; read directly)
/// - Status: complete
pub fn gen_laguerre_l_with_derivative<T: Float>(n: usize, alpha: T, x: T) -> Result<(T, T), Error> {
    check_order("n", n)?;
    Family::Laguerre { alpha }.check()?;
    check_finite("x", x)?;
    Ok(recur::value_and_derivative(n, x, |k| coef(k, alpha)))
}

/// Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.
///
/// Writes `L_k^(alpha)(x)` into `out[k]` for every `k < out.len()`.
///
/// Uses `(k+1) p_{k+1} = (2k+1+alpha-x) p_k - (k+alpha) p_{k-1}`; source via
/// `spec/gen_laguerre_l.yaml`: DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29).
/// After overflow, fills with infinities whose signs follow the remaining recurrence
/// factors from the last finite term (correct outside the interval of zeros).
///
/// # Usage
///
/// Use for the weight `x^alpha exp(-x)` on `[0, infinity)`.
/// Use [`gen_laguerre_l`] for just one order.
/// `out` is caller-provided storage: lengths `1..=crate::MAX_ORDER + 1`
/// give orders `0..out.len()`; include a slot for order zero.
/// `x` and `alpha` are dimensionless; every finite `x` is accepted.
/// `alpha` must be finite and greater than `-1`; negative `x` is accepted.
/// Prefer `f64` when `f32` overflows; overflow is a result, not an error.
///
/// # Errors
///
/// - [`Error::EmptySlice`] (name `"out"`): `out` is empty.
/// - [`Error::OrderTooLarge`] (name `"out"`): `out.len() - 1 > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"alpha"`): `alpha` is NaN, infinite or at most `-1`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// Checks the slice before parameters and `x`; errors leave `out` unchanged.
///
/// # How it fits
///
/// Generalized Laguerre polynomials use the weight `x^alpha exp(-x)` from 0 to infinity. The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) builds each order from the two before it. One forward pass writes each order into the matching output entry. Every finite `x` is accepted, and large results can overflow to infinity.
///
/// Choose [`gen_laguerre_l`] for one order. Choose [`gen_laguerre_l_with_derivative`] when you also need the slope.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::gen_laguerre_l_all;
/// let mut out = [0.0_f64; 3];
/// gen_laguerre_l_all(1.0, 1.0, &mut out).unwrap();
/// assert_eq!(out, [1.0, 1.0, 0.5]);
/// ```
///
/// # See also
///
/// - [`gen_laguerre_l`] for one polynomial value.
/// - [`gen_laguerre_l_with_derivative`] for value and first derivative.
/// - [`laguerre_l`] for `alpha = 0` specialization.
///
/// # References
///
/// - Same method as gen_laguerre_l; see its sources.
/// - Status: complete
pub fn gen_laguerre_l_all<T: Float>(alpha: T, x: T, out: &mut [T]) -> Result<(), Error> {
    check_slice("out", out.len(), 1)?;
    Family::Laguerre { alpha }.check()?;
    check_finite("x", x)?;
    recur::fill(x, out, |k| coef(k, alpha));
    Ok(())
}
