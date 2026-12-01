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

/// The polynomial of order `n`.
///
/// `(k+1) p_{k+1} = 2(k+lambda) x p_k - (k+2lambda-1) p_{k-1}`.
/// `lambda` must be finite, greater than -1/2 and nonzero. Every finite `x` is accepted.
/// On overflow, the recurrence stops and returns infinity with the sign propagated
/// from the last finite term through the remaining `A_k x + B_k` factors (O5).
/// Source: DLMF 18.9.1 and Table 18.9.1 (spec read 2026-11-29).
///
/// # Errors
///
/// `n > MAX_ORDER` gives [`Error::OrderTooLarge`] named `"n"`. Invalid
/// parameters or nonfinite `x` give [`Error::InvalidInput`] named for that input.
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::gegenbauer::gegenbauer_c;
/// assert_eq!(gegenbauer_c(1, 1.0, 1.0_f64), Ok(2.0));
/// ```
pub fn gegenbauer_c<T: Float>(n: usize, lambda: T, x: T) -> Result<T, Error> {
    check_order("n", n)?;
    Family::Gegenbauer { lambda }.check()?;
    check_finite("x", x)?;
    Ok(recur::value(n, x, |k| coef(k, lambda)))
}

/// The polynomial of order `n` and its first derivative, by differentiating the recurrence.
///
/// `(k+1) p_{k+1} = 2(k+lambda) x p_k - (k+2lambda-1) p_{k-1}`.
/// `lambda` must be finite, greater than -1/2 and nonzero. Every finite `x` is accepted.
/// On overflow, the recurrence stops and returns infinity with the sign propagated
/// from the last finite term through the remaining `A_k x + B_k` factors (O5).
/// Source: DLMF 18.9.1 and Table 18.9.1 (spec read 2026-11-29).
///
/// # Errors
///
/// `n > MAX_ORDER` gives [`Error::OrderTooLarge`] named `"n"`. Invalid
/// parameters or nonfinite `x` give [`Error::InvalidInput`] named for that input.
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::gegenbauer::gegenbauer_c_with_derivative;
/// assert_eq!(gegenbauer_c_with_derivative(1, 1.0, 1.0_f64), Ok((2.0, 2.0)));
/// ```
pub fn gegenbauer_c_with_derivative<T: Float>(n: usize, lambda: T, x: T) -> Result<(T, T), Error> {
    check_order("n", n)?;
    Family::Gegenbauer { lambda }.check()?;
    check_finite("x", x)?;
    Ok(recur::value_and_derivative(n, x, |k| coef(k, lambda)))
}

/// Writes the polynomial of order `k` to `out[k]` for every `k < out.len()`.
///
/// `(k+1) p_{k+1} = 2(k+lambda) x p_k - (k+2lambda-1) p_{k-1}`.
/// `lambda` must be finite, greater than -1/2 and nonzero. Every finite `x` is accepted.
/// On overflow, the recurrence stops and returns infinity with the sign propagated
/// from the last finite term through the remaining `A_k x + B_k` factors (O5).
/// Source: DLMF 18.9.1 and Table 18.9.1 (spec read 2026-11-29).
///
/// # Errors
///
/// Empty `out` gives [`Error::EmptySlice`]; order `out.len() - 1 > MAX_ORDER`
/// gives [`Error::OrderTooLarge`], both named `"out"`. Invalid parameters or `x`
/// give [`Error::InvalidInput`] named for that input. Checks precede all writes.
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::gegenbauer::gegenbauer_c_all;
/// let mut out = [0.0_f64; 2];
/// gegenbauer_c_all(1.0, 1.0, &mut out).unwrap();
/// assert_eq!(out, [1.0, 2.0]);
/// ```
pub fn gegenbauer_c_all<T: Float>(lambda: T, x: T, out: &mut [T]) -> Result<(), Error> {
    check_slice("out", out.len(), 1)?;
    Family::Gegenbauer { lambda }.check()?;
    check_finite("x", x)?;
    recur::fill(x, out, |k| coef(k, lambda));
    Ok(())
}
