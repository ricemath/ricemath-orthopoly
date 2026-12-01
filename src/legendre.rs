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

/// The Legendre polynomial `P_n(x)`.
///
/// Every finite `x` is accepted. On `[-1, 1]`, `|P_n(x)| <= 1`; outside it the value grows
/// like `|x|^n` and is an infinity of the right sign when it is above the largest finite
/// value of the type.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"n"`): `n > MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::legendre::legendre_p;
/// assert_eq!(legendre_p(2, 0.5_f64), Ok(-0.125));
/// ```
pub fn legendre_p<T: Float>(n: usize, x: T) -> Result<T, Error> {
    check_order("n", n)?;
    check_finite("x", x)?;
    Ok(recur::value(n, x, coef))
}

/// `(P_n(x), P_n'(x))`, both by the recurrence (no division by `1 - x^2`, so `x = +-1` needs
/// no special case: `P_n'(1) = n (n + 1) / 2`).
///
/// # Errors
///
/// As [`legendre_p`].
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::legendre::legendre_p_with_derivative;
/// assert_eq!(legendre_p_with_derivative(2, 1.0_f64), Ok((1.0, 3.0)));
/// ```
pub fn legendre_p_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error> {
    check_order("n", n)?;
    check_finite("x", x)?;
    Ok(recur::value_and_derivative(n, x, coef))
}

/// Writes `P_k(x)` into `out[k]` for every `k < out.len()` (the order is `out.len() - 1`).
///
/// # Errors
///
/// - [`Error::EmptySlice`] (name `"out"`): `out` is empty.
/// - [`Error::OrderTooLarge`] (name `"out"`): `out.len() - 1 > MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN or infinite.
///
/// `out` is not changed when an error is returned.
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::legendre::legendre_p_all;
/// let mut out = [0.0_f64; 3];
/// legendre_p_all(0.5, &mut out).unwrap();
/// assert_eq!(out, [1.0, 0.5, -0.125]);
/// ```
pub fn legendre_p_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error> {
    check_slice("out", out.len(), 1)?;
    check_finite("x", x)?;
    recur::fill(x, out, coef);
    Ok(())
}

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
