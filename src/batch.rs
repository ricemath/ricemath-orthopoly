//! Allocation-free evaluation at many points, preserving scalar result bits.
pub(crate) mod kernel;
use crate::error::{check_finite, check_order, check_slice};
use crate::{Error, Family, Float, recur};
use core::fmt;
/// Maximum number of stack lanes processed together.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{batch::{eval_batch, BATCH_CHUNK}, Family};
/// // Longer inputs are accepted: they are processed in several chunks.
/// let xs = [0.5_f64; BATCH_CHUNK + 1];
/// let mut out = [0.0; BATCH_CHUNK + 1];
/// eval_batch(Family::Legendre, 1, &xs, &mut out).unwrap();
/// assert_eq!(out, xs);
/// ```
pub const BATCH_CHUNK: usize = 64;
/// Invalid batch inputs; errors leave the output unchanged.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{batch::{eval_batch, BatchError}, Family};
/// let mut out = [0.0_f64; 1];
/// let result = eval_batch(Family::Legendre, 1, &[0.0, 0.5], &mut out);
/// assert_eq!(result, Err(BatchError::LengthMismatch { xs: 2, out: 1 }));
/// ```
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
    match *family {
        Family::Legendre => crate::legendre::coef(k),
        Family::ChebyshevT => crate::chebyshev::coef_t(k),
        Family::ChebyshevU => crate::chebyshev::coef_u(k),
        Family::HermiteH => crate::hermite::coef_h(k),
        Family::HermiteHe => crate::hermite::coef_he(k),
        Family::Laguerre { alpha } => crate::laguerre::coef(k, alpha),
        Family::Gegenbauer { lambda } => crate::gegenbauer::coef(k, lambda),
        Family::Jacobi { alpha, beta } => crate::jacobi::coef(k, alpha, beta),
    }
}
/// Evaluates one family and order at every point; overflow follows the scalar sign rule. Use it when you need the same polynomial at many points.
///
/// # Usage
///
/// Use for one degree at many dimensionless coordinates; [`crate::chebyshev_t_all`]
/// instead fills many degrees at one point. `n <= crate::MAX_ORDER`, `family`
/// must pass [`Family::check`], and every `xs` entry must be finite.
/// `out.len()` must equal `xs.len()`; empty point slices are accepted.
/// Coordinates are not angles; finite points outside the support can overflow.
///
/// For `T = f32`, the family parameters, points, the arithmetic and `out` are `f32`, with the same
/// bits as the scalar `f32` routine; nothing is computed in `f64` and rounded.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] means unequal point/output lengths.
/// [`BatchError::Input`] wraps [`Error::OrderTooLarge`] for excessive `n`, or
/// [`Error::InvalidInput`] for invalid family parameters (`lane: None`) or the
/// first nonfinite point (`lane: Some(index)`). All checks precede writes.
///
/// # How it fits
///
/// The [three-term recurrence](https://en.wikipedia.org/wiki/Orthogonal_polynomials#Recurrence_relation) advances the chosen order at each point. The result has the same bits as the scalar call at that point. Use [`crate::legendre_p`] for a single Legendre value or [`crate::legendre_p_all`] for many orders at one point.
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
///
/// # References
///
/// - Method: docs/methods/batch.md#eval_batch
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eq. 18.9.1, Table 18.9.1; read 2026-11-29 (formula; read directly)
/// - Status: complete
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
/// Sums a Chebyshev series at every point with scalar Clenshaw arithmetic. Use it to evaluate a fitted Chebyshev sum at many points.
///
/// # Usage
///
/// Use for `sum c_k T_k(x)` at many dimensionless coordinates;
/// [`crate::chebyshev_series`] handles one point. Supply finite coefficients in
/// ascending degree, with `1 <= coeffs.len() <= crate::MAX_ORDER + 1`.
/// All `xs` must be finite and `out.len() == xs.len()`; empty point slices work.
/// The constant coefficient is used in full; accuracy is validated on `[-1, 1]`.
///
/// For `T = f32`, the coefficients, points, the arithmetic and `out` are `f32`, with the same
/// bits as the scalar `f32` routine; nothing is computed in `f64` and rounded.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] means unequal point/output lengths.
/// [`BatchError::Input`] wraps [`Error::EmptySlice`] for no coefficients,
/// [`Error::OrderTooLarge`] for excessive degree, or [`Error::InvalidInput`] for
/// nonfinite coefficients (`lane: None`) or the first nonfinite point
/// (`lane: Some(index)`). Errors leave `out` unchanged.
///
/// # How it fits
///
/// [Clenshaw summation](https://en.wikipedia.org/wiki/Clenshaw_algorithm) works backward through the same coefficients for each point. Use [`crate::chebyshev_series`] for one point or [`eval_batch`] for a single polynomial order.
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
///
/// # References
///
/// - Same method as chebyshev_series; see its sources.
/// - Status: gap: same as chebyshev_series, which is in the gap list (next part)
pub fn chebyshev_series_batch<T: Float>(
    coeffs: &[T],
    xs: &[T],
    out: &mut [T],
) -> Result<(), BatchError> {
    series(coeffs, xs, out, true)
}
/// Sums a Legendre series at every point with scalar Clenshaw arithmetic. Use it to evaluate a fitted Legendre sum at many points.
///
/// # Usage
///
/// Use for `sum c_k P_k(x)` at many dimensionless coordinates;
/// [`crate::legendre_series`] handles one point. Supply finite coefficients in
/// ascending degree, with `1 <= coeffs.len() <= crate::MAX_ORDER + 1`.
/// All `xs` must be finite and `out.len() == xs.len()`; empty point slices work.
/// The constant coefficient is used in full; accuracy is validated on `[-1, 1]`.
///
/// For `T = f32`, the coefficients, points, the arithmetic and `out` are `f32`, with the same
/// bits as the scalar `f32` routine; nothing is computed in `f64` and rounded.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] means unequal point/output lengths.
/// [`BatchError::Input`] wraps [`Error::EmptySlice`] for no coefficients,
/// [`Error::OrderTooLarge`] for excessive degree, or [`Error::InvalidInput`] for
/// nonfinite coefficients (`lane: None`) or the first nonfinite point
/// (`lane: Some(index)`). Errors leave `out` unchanged.
///
/// # How it fits
///
/// [Clenshaw summation](https://en.wikipedia.org/wiki/Clenshaw_algorithm) works backward through the same coefficients for each point. Use [`crate::legendre_series`] for one point or [`eval_batch`] for a single polynomial order.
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
///
/// # References
///
/// - Same method as legendre_series; see its sources.
/// - Status: gap: same as legendre_series, which is in the gap list (next part)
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
/// Reports the active lane kernel. Use it to identify which implementation handles batch calculations.
///
/// # Usage
///
/// Use to identify the implementation used by the batch routines. It takes no
/// inputs and returns `"scalar"` by default. With the opt-in `simd` feature it
/// can return `"x86-64-v3 avx2"` or `"aarch64 neon"`, depending on the target
/// and available CPU features; call [`eval_batch`] to evaluate points.
/// The name describes the kernel, not a polynomial family or a precision setting.
///
/// The result does not depend on the precision: the function takes no `f32` or
/// `f64` input. The batch routines keep `f32` work in `f32`.
///
/// # Errors
///
/// None: the function is infallible and returns no `Result`.
///
/// # How it fits
///
/// With [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data), one instruction can operate on several values. [`eval_batch`], [`chebyshev_series_batch`] and [`legendre_series_batch`] use the selected kernel while preserving scalar result bits.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::batch::batch_kernel;
/// assert!(matches!(batch_kernel(), "scalar" | "x86-64-v3 avx2" | "aarch64 neon"));
/// ```
///
/// # See also
///
/// [`eval_batch`] evaluates a family; [`chebyshev_series_batch`] and
/// [`legendre_series_batch`] sum series with this kernel.
///
/// # References
///
/// - Method: docs/methods/batch.md#batch_kernel
/// - No published source is cited; see the method section.
/// - Status: complete
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    {
        crate::simd::kernel_name()
    }
    #[cfg(not(feature = "simd"))]
    {
        "scalar"
    }
}
