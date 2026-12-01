//! Allocation-free evaluation at many points, preserving scalar result bits.
pub(crate) mod kernel;
use crate::error::{check_finite, check_order, check_slice};
use crate::{
    Error, Family, Float, chebyshev, gegenbauer, hermite, jacobi, laguerre, legendre, recur,
};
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
            Self::LengthMismatch { xs, out } => {
                write!(f, "batch lengths differ: xs={xs}, out={out}")
            }
            Self::Input { lane, error } => write!(f, "batch input {lane:?}: {error}"),
        }
    }
}
impl core::error::Error for BatchError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Input { error, .. } => Some(error),
            Self::LengthMismatch { .. } => None,
        }
    }
}
fn shared(error: Error) -> BatchError {
    BatchError::Input { lane: None, error }
}
fn lengths<T>(xs: &[T], out: &[T]) -> Result<(), BatchError> {
    if xs.len() == out.len() {
        Ok(())
    } else {
        Err(BatchError::LengthMismatch {
            xs: xs.len(),
            out: out.len(),
        })
    }
}
fn points<T: Float>(xs: &[T]) -> Result<(), BatchError> {
    for (k, &x) in xs.iter().enumerate() {
        check_finite("x", x).map_err(|error| BatchError::Input {
            lane: Some(k),
            error,
        })?;
    }
    Ok(())
}
pub(crate) fn coef_of<T: Float>(family: &Family<T>, k: usize) -> (T, T, T) {
    match *family {
        Family::Legendre => legendre::coef(k),
        Family::ChebyshevT => chebyshev::coef_t(k),
        Family::ChebyshevU => chebyshev::coef_u(k),
        Family::HermiteH => hermite::coef_h(k),
        Family::HermiteHe => hermite::coef_he(k),
        Family::Laguerre { alpha } => laguerre::coef(k, alpha),
        Family::Gegenbauer { lambda } => gegenbauer::coef(k, lambda),
        Family::Jacobi { alpha, beta } => jacobi::coef(k, alpha, beta),
    }
}
/// Evaluates one family and order at every point; overflow follows the scalar sign rule.
///
/// ```
/// use ricemath_orthopoly::{batch::eval_batch, Family};
/// let mut out = [0.0; 2];
/// eval_batch(Family::Legendre, 1, &[0.0, 0.5], &mut out).unwrap();
/// assert_eq!(out, [0.0, 0.5]);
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
    lengths(xs, out)?;
    check_order("n", n).map_err(shared)?;
    family.check().map_err(shared)?;
    points(xs)?;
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
/// use ricemath_orthopoly::batch::chebyshev_series_batch;
/// let mut out = [0.0];
/// chebyshev_series_batch(&[1.0, 2.0], &[0.5], &mut out).unwrap();
/// assert_eq!(out, [2.0]);
/// ```
/// # Errors
/// Checks lengths, nonempty coefficients of degree at most [`crate::MAX_ORDER`],
/// finite coefficients, then finite points. Errors leave `out` unchanged.
pub fn chebyshev_series_batch<T: Float>(
    coeffs: &[T],
    xs: &[T],
    out: &mut [T],
) -> Result<(), BatchError> {
    series_batch(coeffs, xs, out, true)
}
/// Sums a Legendre series at every point with scalar Clenshaw arithmetic.
/// ```
/// use ricemath_orthopoly::batch::legendre_series_batch;
/// let mut out = [0.0];
/// legendre_series_batch(&[1.0, 2.0], &[0.5], &mut out).unwrap();
/// assert_eq!(out, [2.0]);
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
    lengths(xs, out)?;
    check_slice("coeffs", coeffs.len(), 1).map_err(shared)?;
    for &c in coeffs {
        check_finite("coeffs", c).map_err(shared)?;
    }
    points(xs)?;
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
