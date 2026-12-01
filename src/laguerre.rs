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

/// The Laguerre polynomial `L_n(x)`.
///
/// Uses `(k+1) L_{k+1} = (2k+1-x) L_k - k L_{k-1}`; source via
/// `spec/laguerre_l.yaml`: DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29).
/// On overflow, returns infinity with the sign propagated from the last finite term
/// by the remaining recurrence factors (correct outside the interval of zeros).
///
/// # Errors
///
/// Checks `n <= MAX_ORDER`, then finite `x` (including negative `x`), returning
/// [`Error::OrderTooLarge`] for `"n"` or [`Error::InvalidInput`] for `"x"`.
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::laguerre::laguerre_l;
/// assert_eq!(laguerre_l(2, 1.0_f64), Ok(-0.5));
/// ```
pub fn laguerre_l<T: Float>(n: usize, x: T) -> Result<T, Error> {
    check_order("n", n)?;
    check_finite("x", x)?;
    Ok(recur::value(n, x, |k| coef(k, T::ZERO)))
}

/// `(L_n(x), L_n'(x))` from the recurrence and its derivative.
///
/// Uses `(k+1) L_{k+1} = (2k+1-x) L_k - k L_{k-1}`; source via
/// `spec/laguerre_l.yaml`: DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29).
/// Overflow returns infinities with signs propagated by the remaining recurrence
/// factors from the last finite terms (correct outside the interval of zeros).
///
/// # Errors
///
/// Checks `n <= MAX_ORDER`, then finite `x`; errors as in [`laguerre_l`].
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::laguerre::laguerre_l_with_derivative;
/// assert_eq!(laguerre_l_with_derivative(2, 1.0_f64), Ok((-0.5, -1.0)));
/// ```
pub fn laguerre_l_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error> {
    check_order("n", n)?;
    check_finite("x", x)?;
    Ok(recur::value_and_derivative(n, x, |k| coef(k, T::ZERO)))
}

/// Writes `L_k(x)` into `out[k]` for every `k < out.len()`.
///
/// Uses `(k+1) L_{k+1} = (2k+1-x) L_k - k L_{k-1}`; source via
/// `spec/laguerre_l.yaml`: DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29).
/// After overflow, fills with infinities whose signs follow the remaining recurrence
/// factors from the last finite term (correct outside the interval of zeros).
///
/// # Errors
///
/// Checks nonempty `out` ([`Error::EmptySlice`]), `out.len()-1 <= MAX_ORDER`
/// ([`Error::OrderTooLarge`], name `"out"`), then finite `x`
/// ([`Error::InvalidInput`], name `"x"`). An error leaves `out` unchanged.
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::laguerre::laguerre_l_all;
/// let mut out = [0.0_f64; 3];
/// laguerre_l_all(1.0, &mut out).unwrap();
/// assert_eq!(out, [1.0, 0.0, -0.5]);
/// ```
pub fn laguerre_l_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error> {
    check_slice("out", out.len(), 1)?;
    check_finite("x", x)?;
    recur::fill(x, out, |k| coef(k, T::ZERO));
    Ok(())
}

/// The generalized Laguerre polynomial `L_n^(alpha)(x)`.
///
/// Uses `(k+1) p_{k+1} = (2k+1+alpha-x) p_k - (k+alpha) p_{k-1}`; source via
/// `spec/gen_laguerre_l.yaml`: DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29).
/// On overflow, returns infinity with the sign propagated from the last finite term
/// by the remaining recurrence factors (correct outside the interval of zeros).
///
/// # Errors
///
/// Checks `n <= MAX_ORDER` ([`Error::OrderTooLarge`], name `"n"`), then finite
/// `alpha > -1`, then finite `x` ([`Error::InvalidInput`], name `"alpha"` or `"x"`).
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::laguerre::gen_laguerre_l;
/// assert_eq!(gen_laguerre_l(2, 1.0_f64, 1.0), Ok(0.5));
/// ```
pub fn gen_laguerre_l<T: Float>(n: usize, alpha: T, x: T) -> Result<T, Error> {
    check_order("n", n)?;
    Family::Laguerre { alpha }.check()?;
    check_finite("x", x)?;
    Ok(recur::value(n, x, |k| coef(k, alpha)))
}

/// `(L_n^(alpha)(x), (L_n^(alpha))'(x))` from the recurrence and its derivative.
///
/// Uses `(k+1) p_{k+1} = (2k+1+alpha-x) p_k - (k+alpha) p_{k-1}`; source via
/// `spec/gen_laguerre_l.yaml`: DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29).
/// Overflow returns infinities with signs propagated by the remaining recurrence
/// factors from the last finite terms (correct outside the interval of zeros).
///
/// # Errors
///
/// Checks `n <= MAX_ORDER`, finite `alpha > -1`, then finite `x`;
/// errors as in [`gen_laguerre_l`].
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::laguerre::gen_laguerre_l_with_derivative;
/// assert_eq!(gen_laguerre_l_with_derivative(2, 1.0_f64, 1.0), Ok((0.5, -2.0)));
/// ```
pub fn gen_laguerre_l_with_derivative<T: Float>(n: usize, alpha: T, x: T) -> Result<(T, T), Error> {
    check_order("n", n)?;
    Family::Laguerre { alpha }.check()?;
    check_finite("x", x)?;
    Ok(recur::value_and_derivative(n, x, |k| coef(k, alpha)))
}

/// Writes `L_k^(alpha)(x)` into `out[k]` for every `k < out.len()`.
///
/// Uses `(k+1) p_{k+1} = (2k+1+alpha-x) p_k - (k+alpha) p_{k-1}`; source via
/// `spec/gen_laguerre_l.yaml`: DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29).
/// After overflow, fills with infinities whose signs follow the remaining recurrence
/// factors from the last finite term (correct outside the interval of zeros).
///
/// # Errors
///
/// Checks nonempty `out` ([`Error::EmptySlice`]), `out.len()-1 <= MAX_ORDER`
/// ([`Error::OrderTooLarge`], name `"out"`), finite `alpha > -1`, then finite `x`
/// ([`Error::InvalidInput`], name `"alpha"` or `"x"`). An error leaves `out` unchanged.
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::laguerre::gen_laguerre_l_all;
/// let mut out = [0.0_f64; 3];
/// gen_laguerre_l_all(1.0, 1.0, &mut out).unwrap();
/// assert_eq!(out, [1.0, 1.0, 0.5]);
/// ```
pub fn gen_laguerre_l_all<T: Float>(alpha: T, x: T, out: &mut [T]) -> Result<(), Error> {
    check_slice("out", out.len(), 1)?;
    Family::Laguerre { alpha }.check()?;
    check_finite("x", x)?;
    recur::fill(x, out, |k| coef(k, alpha));
    Ok(())
}
