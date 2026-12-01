//! Gauss-Chebyshev rules of the first and second kind, in closed form.
#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]

use crate::error::{Error, check_len, check_slice};
use crate::float::Float;

/// Writes the `n = nodes.len()` Gauss-Chebyshev first-kind rule in rising order.
///
/// For the weight `1 / sqrt(1 - x^2)`, the nodes are
/// `cos((2i - 1) pi / (2n))`, `i = 1..n`, and all weights are `pi / n`.
/// Source: DLMF 3.5.22 (spec author read 2026-11-29).
///
/// # Errors
///
/// Returns [`Error::EmptySlice`] for empty `nodes`, [`Error::OrderTooLarge`] for
/// `n > crate::MAX_ORDER`, or [`Error::LengthMismatch`] if the slice lengths differ.
/// Both slices remain unchanged on an error.
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::gauss_chebyshev::gauss_chebyshev_t;
/// let mut nodes = [0.0_f64; 2];
/// let mut weights = [0.0_f64; 2];
/// gauss_chebyshev_t(&mut nodes, &mut weights).unwrap();
/// let root = 1.0 / libm::sqrt(2.0);
/// assert!((nodes[0] + root).abs() < 1e-15);
/// assert!((nodes[1] - root).abs() < 1e-15);
/// assert_eq!(weights, [core::f64::consts::PI / 2.0; 2]);
/// ```
pub fn gauss_chebyshev_t<T: Float>(nodes: &mut [T], weights: &mut [T]) -> Result<(), Error> {
    check_slice("nodes", nodes.len(), 0)?;
    check_len("weights", weights.len(), nodes.len())?;
    let n = nodes.len();
    let w = T::PI / T::from_usize(n);
    for i in 0..n.div_ceil(2) {
        let x = if i == n - 1 - i {
            T::ZERO
        } else {
            (T::PI * (T::from_usize(i) + T::HALF) / T::from_usize(n)).cos()
        };
        nodes[i] = -x;
        nodes[n - 1 - i] = x;
        weights[i] = w;
        weights[n - 1 - i] = w;
    }
    Ok(())
}

/// Writes the `n = nodes.len()` Gauss-Chebyshev second-kind rule in rising order.
///
/// For the weight `sqrt(1 - x^2)`, the nodes are `cos(i pi / (n + 1))` and
/// the weights are `pi / (n + 1) sin^2(i pi / (n + 1))`, `i = 1..n`.
/// Source: DLMF 3.5.23–3.5.24 (spec author read 2026-11-29).
///
/// # Errors
///
/// Returns [`Error::EmptySlice`] for empty `nodes`, [`Error::OrderTooLarge`] for
/// `n > crate::MAX_ORDER`, or [`Error::LengthMismatch`] if the slice lengths differ.
/// Both slices remain unchanged on an error.
///
/// # Example
///
/// ```
/// use ricemath_orthopoly::gauss_chebyshev::gauss_chebyshev_u;
/// let mut nodes = [0.0_f64; 2];
/// let mut weights = [0.0_f64; 2];
/// gauss_chebyshev_u(&mut nodes, &mut weights).unwrap();
/// assert!((nodes[0] + 0.5).abs() < 1e-15);
/// assert!((nodes[1] - 0.5).abs() < 1e-15);
/// assert!(weights.iter().all(|w| (w - core::f64::consts::PI / 4.0).abs() < 1e-15));
/// ```
pub fn gauss_chebyshev_u<T: Float>(nodes: &mut [T], weights: &mut [T]) -> Result<(), Error> {
    check_slice("nodes", nodes.len(), 0)?;
    check_len("weights", weights.len(), nodes.len())?;
    let n = nodes.len();
    let scale = T::PI / T::from_usize(n + 1);
    for i in 0..n.div_ceil(2) {
        let (x, s) = if i == n - 1 - i {
            (T::ZERO, T::ONE)
        } else {
            let angle = T::PI * T::from_usize(i + 1) / T::from_usize(n + 1);
            (angle.cos(), angle.sin())
        };
        let w = scale * s * s;
        nodes[i] = -x;
        nodes[n - 1 - i] = x;
        weights[i] = w;
        weights[n - 1 - i] = w;
    }
    Ok(())
}
