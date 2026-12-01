//! Allocation-free evaluation at many points, preserving scalar result bits.
pub(crate) mod kernel;
use crate::error::{check_finite, check_order, check_slice};
use crate::{Error, Family, Float, recur};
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
    xs.iter().enumerate().try_for_each(|(k, &x)| {
        check_finite("x", x).map_err(|error| BatchError::Input {
            lane: Some(k),
            error,
        })
    })
}
fn coef_of<T: Float>(family: &Family<T>, k: usize) -> (T, T, T) {
    let j = T::from_usize(k);
    let next = T::from_usize(k + 1);
    let two = T::from_usize(2);
    match *family {
        Family::Legendre => (T::from_usize(2 * k + 1) / next, T::ZERO, j / next),
        Family::ChebyshevT => (if k == 0 { T::ONE } else { T::TWO }, T::ZERO, T::ONE),
        Family::ChebyshevU => (T::TWO, T::ZERO, T::ONE),
        Family::HermiteH => (two, T::ZERO, T::from_usize(2 * k)),
        Family::HermiteHe => (T::ONE, T::ZERO, j),
        Family::Laguerre { alpha } => (
            -T::ONE / next,
            (T::from_usize(2 * k + 1) + alpha) / next,
            (j + alpha) / next,
        ),
        Family::Gegenbauer { lambda } => (
            two * (j + lambda) / next,
            T::ZERO,
            (j + two * lambda - T::ONE) / next,
        ),
        Family::Jacobi { alpha, beta } => {
            let sum = alpha + beta;
            if k == 0 {
                return ((sum + two) / two, (alpha - beta) / two, T::ZERO);
            }
            let s = two * j + sum;
            let den = two * next * (j + sum + T::ONE);
            (
                (s + T::ONE) * (s + two) / den,
                (s + T::ONE) * (alpha * alpha - beta * beta) / (den * s),
                two * (j + alpha) * (j + beta) * (s + two) / (den * s),
            )
        }
    }
}
/// Evaluates one family and order at every point; overflow follows the scalar sign rule.
///
/// # Usage
///
/// Use for one degree at many dimensionless coordinates; [`crate::chebyshev_t_all`]
/// instead fills many degrees at one point. `n <= crate::MAX_ORDER`, `family`
/// must pass [`Family::check`], and every `xs` entry must be finite.
/// `out.len()` must equal `xs.len()`; empty point slices are accepted.
/// Coordinates are not angles; finite points outside the support can overflow.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] means unequal point/output lengths.
/// [`BatchError::Input`] wraps [`Error::OrderTooLarge`] for excessive `n`, or
/// [`Error::InvalidInput`] for invalid family parameters (`lane: None`) or the
/// first nonfinite point (`lane: Some(index)`). All checks precede writes.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{batch::eval_batch, Family};
/// let mut out = [0.0; 2];
/// eval_batch(Family::Legendre, 1, &[-0.5_f64, 0.5], &mut out).unwrap();
/// assert_eq!(out, [-0.5, 0.5]);
/// ```
///
/// # See also
///
/// [`chebyshev_series_batch`] and [`legendre_series_batch`] sum several degrees.
/// [`batch_kernel`] reports the active implementation.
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
            T::recurrence_step([a, b, c], xs, (&mut p0, &mut p1), &mut done);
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
///
/// # Usage
///
/// Use for `sum c_k T_k(x)` at many dimensionless coordinates;
/// [`crate::chebyshev_series`] handles one point. Supply finite coefficients in
/// ascending degree, with `1 <= coeffs.len() <= crate::MAX_ORDER + 1`.
/// All `xs` must be finite and `out.len() == xs.len()`; empty point slices work.
/// The constant coefficient is used in full; accuracy is validated on `[-1, 1]`.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] means unequal point/output lengths.
/// [`BatchError::Input`] wraps [`Error::EmptySlice`] for no coefficients,
/// [`Error::OrderTooLarge`] for excessive degree, or [`Error::InvalidInput`] for
/// nonfinite coefficients (`lane: None`) or the first nonfinite point
/// (`lane: Some(index)`). Errors leave `out` unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::batch::chebyshev_series_batch;
/// let mut out = [0.0; 2];
/// chebyshev_series_batch(&[1.0_f64, 2.0], &[-0.5, 0.5], &mut out).unwrap();
/// assert_eq!(out, [0.0, 2.0]);
/// ```
///
/// # See also
///
/// [`crate::chebyshev_series`] sums at one point; [`legendre_series_batch`]
/// uses the other basis; [`eval_batch`] evaluates a single degree.
pub fn chebyshev_series_batch<T: Float>(
    coeffs: &[T],
    xs: &[T],
    out: &mut [T],
) -> Result<(), BatchError> {
    series(coeffs, xs, out, true)
}
/// Sums a Legendre series at every point with scalar Clenshaw arithmetic.
///
/// # Usage
///
/// Use for `sum c_k P_k(x)` at many dimensionless coordinates;
/// [`crate::legendre_series`] handles one point. Supply finite coefficients in
/// ascending degree, with `1 <= coeffs.len() <= crate::MAX_ORDER + 1`.
/// All `xs` must be finite and `out.len() == xs.len()`; empty point slices work.
/// The constant coefficient is used in full; accuracy is validated on `[-1, 1]`.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] means unequal point/output lengths.
/// [`BatchError::Input`] wraps [`Error::EmptySlice`] for no coefficients,
/// [`Error::OrderTooLarge`] for excessive degree, or [`Error::InvalidInput`] for
/// nonfinite coefficients (`lane: None`) or the first nonfinite point
/// (`lane: Some(index)`). Errors leave `out` unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::batch::legendre_series_batch;
/// let mut out = [0.0; 2];
/// legendre_series_batch(&[1.0_f64, 2.0], &[-0.5, 0.5], &mut out).unwrap();
/// assert_eq!(out, [0.0, 2.0]);
/// ```
///
/// # See also
///
/// [`crate::legendre_series`] sums at one point; [`chebyshev_series_batch`]
/// uses the other basis; [`eval_batch`] evaluates a single degree.
pub fn legendre_series_batch<T: Float>(
    coeffs: &[T],
    xs: &[T],
    out: &mut [T],
) -> Result<(), BatchError> {
    series(coeffs, xs, out, false)
}
fn series<T: Float>(coeffs: &[T], xs: &[T], out: &mut [T], cheb: bool) -> Result<(), BatchError> {
    validate(xs, out, || {
        check_slice("coeffs", coeffs.len(), 1)?;
        coeffs.iter().try_for_each(|&c| check_finite("coeffs", c))
    })?;
    for (xs, out) in xs.chunks(BATCH_CHUNK).zip(out.chunks_mut(BATCH_CHUNK)) {
        let (mut b1, mut b2) = ([T::ZERO; BATCH_CHUNK], [T::ZERO; BATCH_CHUNK]);
        for (k, &c) in coeffs.iter().enumerate().rev() {
            if cheb {
                if k != 0 {
                    T::chebyshev_step(c, xs, &mut b1, &mut b2);
                }
            } else {
                let k1 = T::from_usize(k + 1);
                let a = T::from_usize(2 * k + 1) / k1;
                let c_next = k1 / T::from_usize(k + 2);
                T::legendre_step([c, a, c_next], xs, &mut b1, &mut b2);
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
///
/// # Usage
///
/// Use to identify the implementation used by the batch routines. It takes no
/// inputs and returns `"scalar"` or `"x86-64-v3 avx2"`, depending on the target
/// and available CPU features; call [`eval_batch`] to evaluate points.
/// The name describes the kernel, not a polynomial family or a precision setting.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::batch::batch_kernel;
/// assert!(matches!(batch_kernel(), "scalar" | "x86-64-v3 avx2"));
/// ```
///
/// # See also
///
/// [`eval_batch`] evaluates a family; [`chebyshev_series_batch`] and
/// [`legendre_series_batch`] sum series with this kernel.
#[must_use]
pub fn batch_kernel() -> &'static str {
    crate::simd::kernel_name()
}
