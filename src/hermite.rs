//! Hermite polynomials `H_n` (physicists) and `He_n` (probabilists).
//!
//! Forward recurrences and derivatives from the formulas in `spec/hermite_h.yaml`
//! and `spec/hermite_he.yaml`: DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29).

use crate::error::{Error, check_finite, check_order, check_slice};
use crate::float::Float;
use crate::recur;

/// The Hermite polynomial `H_n(x)`.
///
/// `H_0 = 1`, `H_1 = 2x`, `H_{k+1} = 2 x H_k - 2 k H_{k-1}`.
///
/// Every finite `x` is accepted. On overflow, the recurrence returns an infinity whose
/// sign follows the last finite term and the remaining recurrence factors (design point O5).
/// Beyond the zeros this is the sign of the true value; inside the zeros a value above
/// the type maximum is not promised.
///
/// Source: DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29; see the spec).
///
/// # Usage
///
/// Use the physicists' normalization, with weight `exp(-x^2)` on the real line.
/// Use [`hermite_h_with_derivative`] for the value and first derivative together.
/// `n` is a nonnegative integer order, at most [`crate::MAX_ORDER`].
/// `x` is dimensionless; every finite `x` is accepted.
/// Do not interchange `H_n` and `He_n`; their argument scales differ.
/// Prefer `f64` when `f32` overflows; overflow is a result, not an error.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"n"`): `n > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::hermite_h;
/// assert_eq!(hermite_h(2, 1.0_f64).unwrap(), 2.0);
/// ```
///
/// # See also
///
/// - [`hermite_h_with_derivative`] for value and first derivative.
/// - [`hermite_h_all`] for all orders in a caller slice.
/// - [`hermite_he`](crate::hermite_he) for probabilists' normalization.
pub fn hermite_h<T: Float>(n: usize, x: T) -> Result<T, Error> {
    check_order("n", n)?;
    check_finite("x", x)?;
    Ok(recur::value(n, x, |k| {
        (T::from_usize(2), T::ZERO, T::from_usize(2 * k))
    }))
}

/// `(H_n(x), H_n'(x))`, using the recurrence and its derivative.
///
/// `H_0 = 1`, `H_1 = 2x`, `H_{k+1} = 2 x H_k - 2 k H_{k-1}`.
/// The derivative follows by differentiating each recurrence step.
///
/// Every finite `x` is accepted. On overflow, the recurrence returns an infinity whose
/// sign follows the last finite term and the remaining recurrence factors (design point O5).
/// Beyond the zeros this is the sign of the true value; inside the zeros a value above
/// the type maximum is not promised.
///
/// Source: DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29; see the spec).
///
/// # Usage
///
/// Use the physicists' normalization, with weight `exp(-x^2)` on the real line.
/// Use [`hermite_h`] for only the value.
/// `n` is a nonnegative integer order, at most [`crate::MAX_ORDER`].
/// `x` is dimensionless; every finite `x` is accepted.
/// Do not interchange `H_n` and `He_n`; their argument scales differ.
/// The returned derivative is with respect to `x`.
/// Prefer `f64` when `f32` overflows; overflow is a result, not an error.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"n"`): `n > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::hermite_h_with_derivative;
/// assert_eq!(hermite_h_with_derivative(2, 1.0_f64).unwrap(), (2.0, 8.0));
/// ```
///
/// # See also
///
/// - [`hermite_h`] for one polynomial value.
/// - [`hermite_h_all`] for all orders in a caller slice.
/// - [`hermite_he`](crate::hermite_he) for probabilists' normalization.
pub fn hermite_h_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error> {
    check_order("n", n)?;
    check_finite("x", x)?;
    Ok(recur::value_and_derivative(n, x, |k| {
        (T::from_usize(2), T::ZERO, T::from_usize(2 * k))
    }))
}

/// Writes `H_k(x)` into `out[k]` for every `k < out.len()`.
///
/// `H_0 = 1`, `H_1 = 2x`, `H_{k+1} = 2 x H_k - 2 k H_{k-1}`.
///
/// Every finite `x` is accepted. On overflow, the recurrence returns an infinity whose
/// sign follows the last finite term and the remaining recurrence factors (design point O5).
/// Beyond the zeros this is the sign of the true value; inside the zeros a value above
/// the type maximum is not promised.
///
/// Source: DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29; see the spec).
///
/// # Usage
///
/// Use the physicists' normalization, with weight `exp(-x^2)` on the real line.
/// Use [`hermite_h`] for just one order.
/// `out` is caller-provided storage: lengths `1..=crate::MAX_ORDER + 1`
/// give orders `0..out.len()`; include a slot for order zero.
/// `x` is dimensionless; every finite `x` is accepted.
/// Do not interchange `H_n` and `He_n`; their argument scales differ.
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
/// # Examples
///
/// ```
/// use ricemath_orthopoly::hermite_h_all;
/// let mut out = [0.0_f64; 3];
/// hermite_h_all(1.0, &mut out).unwrap();
/// assert_eq!(out, [1.0, 2.0, 2.0]);
/// ```
///
/// # See also
///
/// - [`hermite_h`] for one polynomial value.
/// - [`hermite_h_with_derivative`] for value and first derivative.
/// - [`hermite_he`](crate::hermite_he) for probabilists' normalization.
pub fn hermite_h_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error> {
    check_slice("out", out.len(), 1)?;
    check_finite("x", x)?;
    recur::fill(x, out, |k| {
        (T::from_usize(2), T::ZERO, T::from_usize(2 * k))
    });
    Ok(())
}

/// The Hermite polynomial `He_n(x)`.
///
/// `He_0 = 1`, `He_1 = x`, `He_{k+1} = x He_k - k He_{k-1}`.
///
/// Every finite `x` is accepted. On overflow, the recurrence returns an infinity whose
/// sign follows the last finite term and the remaining recurrence factors (design point O5).
/// Beyond the zeros this is the sign of the true value; inside the zeros a value above
/// the type maximum is not promised.
///
/// Source: DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29; see the spec).
///
/// # Usage
///
/// Use the probabilists' normalization, with weight `exp(-x^2 / 2)` on the real line.
/// Use [`hermite_he_with_derivative`] for the value and first derivative together.
/// `n` is a nonnegative integer order, at most [`crate::MAX_ORDER`].
/// `x` is dimensionless; every finite `x` is accepted.
/// Do not interchange `He_n` and `H_n`; their argument scales differ.
/// Prefer `f64` when `f32` overflows; overflow is a result, not an error.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"n"`): `n > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::hermite_he;
/// assert_eq!(hermite_he(2, 1.0_f64).unwrap(), 0.0);
/// ```
///
/// # See also
///
/// - [`hermite_he_with_derivative`] for value and first derivative.
/// - [`hermite_he_all`] for all orders in a caller slice.
/// - [`hermite_h`](crate::hermite_h) for physicists' normalization.
pub fn hermite_he<T: Float>(n: usize, x: T) -> Result<T, Error> {
    check_order("n", n)?;
    check_finite("x", x)?;
    Ok(recur::value(n, x, |k| (T::ONE, T::ZERO, T::from_usize(k))))
}

/// `(He_n(x), He_n'(x))`, using the recurrence and its derivative.
///
/// `He_0 = 1`, `He_1 = x`, `He_{k+1} = x He_k - k He_{k-1}`.
/// The derivative follows by differentiating each recurrence step.
///
/// Every finite `x` is accepted. On overflow, the recurrence returns an infinity whose
/// sign follows the last finite term and the remaining recurrence factors (design point O5).
/// Beyond the zeros this is the sign of the true value; inside the zeros a value above
/// the type maximum is not promised.
///
/// Source: DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29; see the spec).
///
/// # Usage
///
/// Use the probabilists' normalization, with weight `exp(-x^2 / 2)` on the real line.
/// Use [`hermite_he`] for only the value.
/// `n` is a nonnegative integer order, at most [`crate::MAX_ORDER`].
/// `x` is dimensionless; every finite `x` is accepted.
/// Do not interchange `He_n` and `H_n`; their argument scales differ.
/// The returned derivative is with respect to `x`.
/// Prefer `f64` when `f32` overflows; overflow is a result, not an error.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"n"`): `n > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::hermite_he_with_derivative;
/// assert_eq!(hermite_he_with_derivative(2, 1.0_f64).unwrap(), (0.0, 2.0));
/// ```
///
/// # See also
///
/// - [`hermite_he`] for one polynomial value.
/// - [`hermite_he_all`] for all orders in a caller slice.
/// - [`hermite_h`](crate::hermite_h) for physicists' normalization.
pub fn hermite_he_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error> {
    check_order("n", n)?;
    check_finite("x", x)?;
    Ok(recur::value_and_derivative(n, x, |k| {
        (T::ONE, T::ZERO, T::from_usize(k))
    }))
}

/// Writes `He_k(x)` into `out[k]` for every `k < out.len()`.
///
/// `He_0 = 1`, `He_1 = x`, `He_{k+1} = x He_k - k He_{k-1}`.
///
/// Every finite `x` is accepted. On overflow, the recurrence returns an infinity whose
/// sign follows the last finite term and the remaining recurrence factors (design point O5).
/// Beyond the zeros this is the sign of the true value; inside the zeros a value above
/// the type maximum is not promised.
///
/// Source: DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29; see the spec).
///
/// # Usage
///
/// Use the probabilists' normalization, with weight `exp(-x^2 / 2)` on the real line.
/// Use [`hermite_he`] for just one order.
/// `out` is caller-provided storage: lengths `1..=crate::MAX_ORDER + 1`
/// give orders `0..out.len()`; include a slot for order zero.
/// `x` is dimensionless; every finite `x` is accepted.
/// Do not interchange `He_n` and `H_n`; their argument scales differ.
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
/// # Examples
///
/// ```
/// use ricemath_orthopoly::hermite_he_all;
/// let mut out = [0.0_f64; 3];
/// hermite_he_all(1.0, &mut out).unwrap();
/// assert_eq!(out, [1.0, 1.0, 0.0]);
/// ```
///
/// # See also
///
/// - [`hermite_he`] for one polynomial value.
/// - [`hermite_he_with_derivative`] for value and first derivative.
/// - [`hermite_h`](crate::hermite_h) for physicists' normalization.
pub fn hermite_he_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error> {
    check_slice("out", out.len(), 1)?;
    check_finite("x", x)?;
    recur::fill(x, out, |k| (T::ONE, T::ZERO, T::from_usize(k)));
    Ok(())
}
