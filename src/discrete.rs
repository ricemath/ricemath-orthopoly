//! Recurrence coefficients of a finite discrete measure with positive weights.
//!
//! Both methods return monic coefficients, with `beta[0]` equal to the total mass.
//! They use caller-owned workspace and allocate nothing.
#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]

use crate::error::{check_len, check_slice};
use crate::{Error, Float};

fn check<T: Float>(
    nodes: &[T],
    weights: &[T],
    alpha: &[T],
    beta: &[T],
    work: &[T],
) -> Result<(), Error> {
    check_slice("nodes", nodes.len(), 0)?;
    check_len("weights", weights.len(), nodes.len())?;
    check_len("beta", beta.len(), alpha.len())?;
    if alpha.is_empty() || alpha.len() > nodes.len() {
        return Err(Error::LengthMismatch {
            name: "alpha",
            expected: nodes.len(),
            found: alpha.len(),
        });
    }
    check_len("work", work.len(), 2 * nodes.len())?;
    if weights.iter().any(|&w| !w.is_finite() || w <= T::ZERO) {
        return Err(Error::InvalidInput {
            name: "weights",
            reason: "must be finite and positive",
        });
    }
    if nodes.iter().any(|&x| !x.is_finite()) {
        return Err(Error::InvalidInput {
            name: "nodes",
            reason: "must be finite",
        });
    }
    Ok(())
}

/// Computes monic recurrence coefficients by the discrete Stieltjes procedure.
///
/// Two orthonormal polynomial vectors occupy `work`. The weighted residual norm
/// gives each successive `beta`, and the weighted mean gives `alpha`.
///
/// Sources: Gautschi (2004), locator missing, read: none; DLMF 3.5.30,
/// read directly by the spec author on 2026-11-29.
///
/// # Usage
///
/// Use for a finite discrete measure; [`lanczos`] uses plane rotations when Stieltjes loses accuracy.
/// For `N` finite nodes, `1 <= N <= crate::MAX_ORDER`, supply `N` finite positive
/// weights, `1 <= alpha.len() == beta.len() <= N`, and exactly `2 * N` work entries.
/// Nodes are polynomial coordinates; weights are masses, not density samples.
/// `beta[0]` is total mass, not a recurrence ratio; do not normalize it away.
///
/// # Errors
///
/// - [`Error::EmptySlice`]: no nodes; [`Error::OrderTooLarge`]: too many nodes.
/// - [`Error::LengthMismatch`]: any slice length violates the rules in Usage.
/// - [`Error::InvalidInput`]: nonfinite nodes, or nonfinite/nonpositive weights.
/// - [`Error::NoConvergence`]: a residual norm is nonpositive or nonfinite,
///   including breakdown from too few distinct support points.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::stieltjes;
/// let (mut alpha, mut beta, mut work) = ([0.0; 1], [0.0; 1], [0.0; 2]);
/// stieltjes(&[0.5_f64], &[1.0], &mut alpha, &mut beta, &mut work).unwrap();
/// assert_eq!(alpha, [0.5]);
/// assert_eq!(beta, [1.0]);
/// ```
///
/// # See also
///
/// [`lanczos`] reconstructs the same coefficients by another method.
/// [`crate::recurrence_table`] handles classical families analytically;
/// [`crate::gauss_from_recurrence`] builds a Gauss rule from the coefficients.
pub fn stieltjes<T: Float>(
    nodes: &[T],
    weights: &[T],
    alpha: &mut [T],
    beta: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    check(nodes, weights, alpha, beta, work)?;
    let mass = weights.iter().fold(T::ZERO, |sum, &w| sum + w);
    let (previous, current) = work.split_at_mut(nodes.len());
    previous.fill(T::ZERO);
    current.fill(T::ONE / mass.sqrt());
    beta[0] = mass;
    let mut coupling = T::ZERO;
    for k in 0..alpha.len() {
        let mut mean = T::ZERO;
        for i in 0..nodes.len() {
            mean = mean + weights[i] * nodes[i] * current[i] * current[i];
        }
        alpha[k] = mean;
        if k + 1 == alpha.len() {
            break;
        }
        let mut norm = T::ZERO;
        for i in 0..nodes.len() {
            let residual = (nodes[i] - mean) * current[i] - coupling * previous[i];
            previous[i] = residual;
            norm = norm + weights[i] * residual * residual;
        }
        if !norm.is_finite() || norm <= T::ZERO {
            return Err(Error::NoConvergence {
                reason: "discrete Stieltjes residual has no positive finite norm",
            });
        }
        beta[k + 1] = norm;
        coupling = norm.sqrt();
        for i in 0..nodes.len() {
            let next = previous[i] / coupling;
            previous[i] = current[i];
            current[i] = next;
        }
    }
    Ok(())
}

/// Computes monic coefficients by Lanczos reconstruction with plane rotations.
///
/// Each node is inserted into the Jacobi matrix. Givens rotations align the
/// square roots of the masses and chase the resulting bulge down the matrix.
/// `work` holds its diagonal and off-diagonal; squared off-diagonals give `beta`.
///
/// Sources: Gragg and Harrod (1984) and Gautschi (2004), locators missing,
/// read: none; DLMF 3.5.30, read directly by the spec author on 2026-11-29.
///
/// # Usage
///
/// Use for a finite discrete measure; [`stieltjes`] uses weighted polynomial residuals.
/// For `N` finite nodes, `1 <= N <= crate::MAX_ORDER`, supply `N` finite positive
/// weights, `1 <= alpha.len() == beta.len() <= N`, and exactly `2 * N` work entries.
/// Nodes are polynomial coordinates; weights are masses, not density samples.
/// `beta[0]` is total mass, not a recurrence ratio; do not normalize it away.
///
/// # Errors
///
/// - [`Error::EmptySlice`]: no nodes; [`Error::OrderTooLarge`]: too many nodes.
/// - [`Error::LengthMismatch`]: any slice length violates the rules in Usage.
/// - [`Error::InvalidInput`]: nonfinite nodes, or nonfinite/nonpositive weights.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::lanczos;
/// let (mut alpha, mut beta, mut work) = ([0.0; 1], [0.0; 1], [0.0; 2]);
/// lanczos(&[0.5_f64], &[1.0], &mut alpha, &mut beta, &mut work).unwrap();
/// assert_eq!(alpha, [0.5]);
/// assert_eq!(beta, [1.0]);
/// ```
///
/// # See also
///
/// [`stieltjes`] reconstructs the same coefficients by another method.
/// [`crate::recurrence_table`] handles classical families analytically;
/// [`crate::gauss_from_recurrence`] builds a Gauss rule from the coefficients.
pub fn lanczos<T: Float>(
    nodes: &[T],
    weights: &[T],
    alpha: &mut [T],
    beta: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    check(nodes, weights, alpha, beta, work)?;
    let (diagonal, off) = work.split_at_mut(nodes.len());
    diagonal[0] = nodes[0];
    off.fill(T::ZERO);
    let mut mass = weights[0];
    for m in 1..nodes.len() {
        diagonal.copy_within(..m, 1);
        off.copy_within(..m, 1);
        diagonal[0] = nodes[m];
        off[0] = T::ZERO;
        let root = weights[m].sqrt().hypot(mass.sqrt());
        let mut c = weights[m].sqrt() / root;
        let mut s = mass.sqrt() / root;
        mass = mass + weights[m];
        for j in 0..m {
            let a = diagonal[j];
            let b = diagonal[j + 1];
            let t = off[j];
            let cc = c * c;
            let ss = s * s;
            let cs = c * s;
            diagonal[j] = cc * a + T::TWO * cs * t + ss * b;
            diagonal[j + 1] = ss * a - T::TWO * cs * t + cc * b;
            off[j] = cs * (b - a) + (cc - ss) * t;
            if j + 1 < m {
                let bulge = s * off[j + 1];
                off[j + 1] = c * off[j + 1];
                let radius = off[j].hypot(bulge);
                if radius == T::ZERO {
                    c = T::ONE;
                    s = T::ZERO;
                } else {
                    c = off[j] / radius;
                    s = bulge / radius;
                }
                off[j] = radius;
            }
        }
    }
    alpha.copy_from_slice(&diagonal[..alpha.len()]);
    beta[0] = mass;
    for k in 1..beta.len() {
        beta[k] = off[k - 1] * off[k - 1];
    }
    Ok(())
}
