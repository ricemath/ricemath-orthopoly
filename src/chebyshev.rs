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

/// The Chebyshev polynomial of the first kind `T_n(x)`.
///
/// Every finite `x` is accepted. On `[-1, 1]`, `|T_n(x)| <= 1`; outside it the value grows
/// like `(2|x|)^n` and is an infinity of the right sign above the largest finite value.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"n"`): `n > MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::chebyshev::chebyshev_t;
/// assert_eq!(chebyshev_t(3, 0.5_f64), Ok(-1.0));
/// ```
pub fn chebyshev_t<T: Float>(n: usize, x: T) -> Result<T, Error> {
    check_order("n", n)?;
    check_finite("x", x)?;
    Ok(recur::value(n, x, coef_t))
}

/// `(T_n(x), T_n'(x))`, both by the recurrence (`T_n'(1) = n^2`).
///
/// # Errors
///
/// As [`chebyshev_t`].
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::chebyshev::chebyshev_t_with_derivative;
/// assert_eq!(chebyshev_t_with_derivative(3, 1.0_f64), Ok((1.0, 9.0)));
/// ```
pub fn chebyshev_t_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error> {
    check_order("n", n)?;
    check_finite("x", x)?;
    Ok(recur::value_and_derivative(n, x, coef_t))
}

/// Writes `T_k(x)` into `out[k]` for every `k < out.len()`.
///
/// # Errors
///
/// - [`Error::EmptySlice`] (name `"out"`): `out` is empty.
/// - [`Error::OrderTooLarge`] (name `"out"`): `out.len() - 1 > MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::chebyshev::chebyshev_t_all;
/// let mut out = [0.0_f32; 4];
/// chebyshev_t_all(0.5, &mut out).unwrap();
/// assert_eq!(out, [1.0, 0.5, -0.5, -1.0]);
/// ```
pub fn chebyshev_t_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error> {
    check_slice("out", out.len(), 1)?;
    check_finite("x", x)?;
    recur::fill(x, out, coef_t);
    Ok(())
}

/// The Chebyshev polynomial of the second kind `U_n(x)`.
///
/// Every finite `x` is accepted. On `[-1, 1]`, `|U_n(x)| <= n + 1`.
///
/// # Errors
///
/// As [`chebyshev_t`].
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::chebyshev::chebyshev_u;
/// assert_eq!(chebyshev_u(2, 0.5_f64), Ok(0.0));
/// ```
pub fn chebyshev_u<T: Float>(n: usize, x: T) -> Result<T, Error> {
    check_order("n", n)?;
    check_finite("x", x)?;
    Ok(recur::value(n, x, coef_u))
}

/// `(U_n(x), U_n'(x))`, both by the recurrence.
///
/// # Errors
///
/// As [`chebyshev_t`].
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::chebyshev::chebyshev_u_with_derivative;
/// assert_eq!(chebyshev_u_with_derivative(2, 1.0_f64), Ok((3.0, 8.0)));
/// ```
pub fn chebyshev_u_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error> {
    check_order("n", n)?;
    check_finite("x", x)?;
    Ok(recur::value_and_derivative(n, x, coef_u))
}

/// Writes `U_k(x)` into `out[k]` for every `k < out.len()`.
///
/// # Errors
///
/// As [`chebyshev_t_all`].
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::chebyshev::chebyshev_u_all;
/// let mut out = [0.0_f64; 3];
/// chebyshev_u_all(0.5, &mut out).unwrap();
/// assert_eq!(out, [1.0, 1.0, 0.0]);
/// ```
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
