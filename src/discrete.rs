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
/// Nodes must be finite and weights finite and positive. There must be at least
/// one node; `weights.len() == nodes.len()`, `1 <= alpha.len() <= nodes.len()`,
/// `beta.len() == alpha.len()` and `work.len() == 2 * nodes.len()` are required.
/// A measure with fewer distinct support points than requested coefficients
/// terminates with [`Error::NoConvergence`].
///
/// Sources: Gautschi (2004), locator missing, read: none; DLMF 3.5.30,
/// read directly by the spec author on 2026-11-29.
///
/// # Examples
/// ```
/// use ricemath_orthopoly::discrete::stieltjes;
/// let (mut alpha, mut beta, mut work) = ([0.0; 2], [0.0; 2], [0.0; 4]);
/// stieltjes(&[-1.0, 1.0], &[1.0, 1.0], &mut alpha, &mut beta, &mut work)?;
/// assert_eq!(alpha, [0.0, 0.0]);
/// assert!((beta[0] - 2.0_f64).abs() < 1e-14);
/// assert!((beta[1] - 1.0_f64).abs() < 1e-14);
/// # Ok::<(), ricemath_orthopoly::Error>(())
/// ```
///
/// # Errors
/// Returns an error for invalid inputs or failure of the numerical method.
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
/// Input and workspace rules are the same as for [`stieltjes`].
///
/// Sources: Gragg and Harrod (1984) and Gautschi (2004), locators missing,
/// read: none; DLMF 3.5.30, read directly by the spec author on 2026-11-29.
///
/// # Examples
/// ```
/// use ricemath_orthopoly::discrete::lanczos;
/// let (mut alpha, mut beta, mut work) = ([0.0; 2], [0.0; 2], [0.0; 4]);
/// lanczos(&[-1.0, 1.0], &[1.0, 1.0], &mut alpha, &mut beta, &mut work)?;
/// assert!(alpha.iter().all(|x| f64::abs(*x) < 1e-14));
/// assert_eq!(beta[0], 2.0);
/// assert!((beta[1] - 1.0_f64).abs() < 1e-14);
/// # Ok::<(), ricemath_orthopoly::Error>(())
/// ```
///
/// # Errors
/// Returns an error for invalid inputs or failure of the numerical method.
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
