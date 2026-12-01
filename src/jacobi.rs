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

/// The polynomial of order `n`.
///
/// `p_{k+1} = (A_k x + B_k) p_k - C_k p_{k-1}` with the Jacobi coefficients
/// of DLMF 18.9.2; `p_0 = 1`, `p_1 = ((alpha+beta+2)x + alpha-beta)/2`.
/// `alpha` and `beta` must be finite and greater than -1. Every finite `x` is accepted.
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
/// use ricemath_orthopoly::jacobi::jacobi_p;
/// assert_eq!(jacobi_p(1, 0.0, 0.0, 1.0_f64), Ok(1.0));
/// ```
pub fn jacobi_p<T: Float>(n: usize, alpha: T, beta: T, x: T) -> Result<T, Error> {
    check_order("n", n)?;
    Family::Jacobi { alpha, beta }.check()?;
    check_finite("x", x)?;
    Ok(recur::value(n, x, |k| coef(k, alpha, beta)))
}

/// The polynomial of order `n` and its first derivative, by differentiating the recurrence.
///
/// `p_{k+1} = (A_k x + B_k) p_k - C_k p_{k-1}` with the Jacobi coefficients
/// of DLMF 18.9.2; `p_0 = 1`, `p_1 = ((alpha+beta+2)x + alpha-beta)/2`.
/// `alpha` and `beta` must be finite and greater than -1. Every finite `x` is accepted.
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
/// use ricemath_orthopoly::jacobi::jacobi_p_with_derivative;
/// assert_eq!(jacobi_p_with_derivative(1, 0.0, 0.0, 1.0_f64), Ok((1.0, 1.0)));
/// ```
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

/// Writes the polynomial of order `k` to `out[k]` for every `k < out.len()`.
///
/// `p_{k+1} = (A_k x + B_k) p_k - C_k p_{k-1}` with the Jacobi coefficients
/// of DLMF 18.9.2; `p_0 = 1`, `p_1 = ((alpha+beta+2)x + alpha-beta)/2`.
/// `alpha` and `beta` must be finite and greater than -1. Every finite `x` is accepted.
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
/// use ricemath_orthopoly::jacobi::jacobi_p_all;
/// let mut out = [0.0_f64; 2];
/// jacobi_p_all(0.0, 0.0, 1.0, &mut out).unwrap();
/// assert_eq!(out, [1.0, 1.0]);
/// ```
pub fn jacobi_p_all<T: Float>(alpha: T, beta: T, x: T, out: &mut [T]) -> Result<(), Error> {
    check_slice("out", out.len(), 1)?;
    Family::Jacobi { alpha, beta }.check()?;
    check_finite("x", x)?;
    recur::fill(x, out, |k| coef(k, alpha, beta));
    Ok(())
}
