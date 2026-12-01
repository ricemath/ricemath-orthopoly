//! Allocation-free evaluation at many points, preserving scalar result bits.
pub(crate) mod kernel;
use crate::error::{check_finite, check_order, check_slice};
use crate::recur;
use crate::{Error, Family, Float};
use core::fmt;
/// Maximum number of stack lanes processed together.
pub const BATCH_CHUNK: usize = 64;
/// Invalid batch inputs; errors leave the output unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// Input and output lengths differ.
    LengthMismatch {
        /// Number of points.
        xs: usize,
        /// Number of output slots.
        out: usize,
    },
    /// A scalar input check failed.
    Input {
        /// Point index, or `None` for shared inputs.
        lane: Option<usize>,
        /// Scalar error.
        error: Error,
    },
}
impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { xs, out } => write!(f, "lengths: xs={xs}, out={out}"),
            Self::Input { lane, error } => write!(f, "batch input {lane:?}: {error}"),
        }
    }
}
impl core::error::Error for BatchError {}
fn validate<T: Float>(
    xs: &[T],
    out: &[T],
    shared: impl FnOnce() -> Result<(), Error>,
) -> Result<(), BatchError> {
    if xs.len() != out.len() {
        return Err(BatchError::LengthMismatch {
            xs: xs.len(),
            out: out.len(),
        });
    }
    shared().map_err(|error| BatchError::Input { lane: None, error })?;
    for (k, &x) in xs.iter().enumerate() {
        check_finite("x", x).map_err(|error| BatchError::Input {
            lane: Some(k),
            error,
        })?;
    }
    Ok(())
}
fn coef_of<T: Float>(family: &Family<T>, k: usize) -> (T, T, T) {
    match *family {
        Family::Legendre => {
            let k1 = T::from_usize(k + 1);
            (
                T::from_usize(2 * k + 1) / k1,
                T::ZERO,
                T::from_usize(k) / k1,
            )
        }
        Family::ChebyshevT => (if k == 0 { T::ONE } else { T::TWO }, T::ZERO, T::ONE),
        Family::ChebyshevU => (T::TWO, T::ZERO, T::ONE),
        Family::HermiteH => (T::from_usize(2), T::ZERO, T::from_usize(2 * k)),
        Family::HermiteHe => (T::ONE, T::ZERO, T::from_usize(k)),
        Family::Laguerre { alpha } => {
            let k1 = T::from_usize(k + 1);
            (
                -T::ONE / k1,
                (T::from_usize(2 * k + 1) + alpha) / k1,
                (T::from_usize(k) + alpha) / k1,
            )
        }
        Family::Gegenbauer { lambda } => {
            let j = T::from_usize(k);
            let next = T::from_usize(k + 1);
            let two = T::from_usize(2);
            (
                two * (j + lambda) / next,
                T::ZERO,
                (j + two * lambda - T::ONE) / next,
            )
        }
        Family::Jacobi { alpha, beta } => {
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
    }
}
/// Evaluates one family and order at every point; overflow follows the scalar sign rule.
/// ```
/// ricemath_orthopoly::batch::eval_batch(ricemath_orthopoly::Family::Legendre, 1, &[0.5_f64], &mut [0.0]).unwrap();
/// ```
/// # Errors
/// Checks lengths, order, family parameters, then finite points before writing.
/// Shared errors have no lane; point errors name the first invalid lane.
pub fn eval_batch<T: Float>(
    family: Family<T>,
    n: usize,
    xs: &[T],
    out: &mut [T],
) -> Result<(), BatchError> {
    validate(xs, out, || {
        check_order("n", n)?;
        family.check()
    })?;
    for (xs, out) in xs.chunks(BATCH_CHUNK).zip(out.chunks_mut(BATCH_CHUNK)) {
        let (mut p0, mut p1, mut done) = ([T::ZERO; BATCH_CHUNK], [T::ONE; BATCH_CHUNK], 0);
        for k in 0..n {
            let (a, b, c) = coef_of(&family, k);
            kernel::recurrence_step(a, b, c, xs, &mut p0, &mut p1, &mut done);
        }
        for (i, ((&x, slot), &p)) in xs.iter().zip(out).zip(&p1).enumerate() {
            *slot = if done & (1_u64 << i) == 0 {
                p
            } else {
                recur::value(n, x, |k| coef_of(&family, k))
            };
        }
    }
    Ok(())
}
/// Sums a Chebyshev series at every point with scalar Clenshaw arithmetic.
/// ```
/// ricemath_orthopoly::batch::chebyshev_series_batch(&[1.0_f64, 2.0], &[0.5], &mut [0.0]).unwrap();
/// ```
/// # Errors
/// Checks lengths, coefficient degree and finiteness, then finite points, before writing.
/// Coefficients must be nonempty with degree at most [`crate::MAX_ORDER`].
pub fn chebyshev_series_batch<T: Float>(
    coeffs: &[T],
    xs: &[T],
    out: &mut [T],
) -> Result<(), BatchError> {
    series_batch(coeffs, xs, out, true)
}
/// Sums a Legendre series at every point with scalar Clenshaw arithmetic.
/// ```
/// ricemath_orthopoly::batch::legendre_series_batch(&[1.0_f64, 2.0], &[0.5], &mut [0.0]).unwrap();
/// ```
/// # Errors
/// As [`chebyshev_series_batch`]; shared errors have no lane and point errors
/// name the first invalid lane. Validation precedes every write.
pub fn legendre_series_batch<T: Float>(
    coeffs: &[T],
    xs: &[T],
    out: &mut [T],
) -> Result<(), BatchError> {
    series_batch(coeffs, xs, out, false)
}
fn series_batch<T: Float>(
    coeffs: &[T],
    xs: &[T],
    out: &mut [T],
    cheb: bool,
) -> Result<(), BatchError> {
    validate(xs, out, || {
        check_slice("coeffs", coeffs.len(), 1)?;
        coeffs.iter().try_for_each(|&c| check_finite("coeffs", c))
    })?;
    for (xs, out) in xs.chunks(BATCH_CHUNK).zip(out.chunks_mut(BATCH_CHUNK)) {
        let (mut b1, mut b2) = ([T::ZERO; BATCH_CHUNK], [T::ZERO; BATCH_CHUNK]);
        for (k, &c) in coeffs.iter().enumerate().rev() {
            if cheb {
                if k != 0 {
                    kernel::chebyshev_step(c, xs, &mut b1, &mut b2);
                }
            } else {
                let k1 = T::from_usize(k + 1);
                let a = T::from_usize(2 * k + 1) / k1;
                let c_next = k1 / T::from_usize(k + 2);
                kernel::legendre_step(c, a, c_next, xs, &mut b1, &mut b2);
            }
        }
        if let Some(&c0) = coeffs.first() {
            for (((&x, slot), &b1), &b2) in xs.iter().zip(out).zip(&b1).zip(&b2) {
                *slot = if cheb { c0 + x * b1 - b2 } else { b1 };
            }
        }
    }
    Ok(())
}
/// Reports the active lane kernel.
/// ```
/// assert_eq!(ricemath_orthopoly::batch::batch_kernel(), "scalar");
/// ```
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}
