//! Gauss rules from monic recurrence coefficients by the Golub–Welsch method.
//!
//! The symmetric Jacobi matrix is diagonalized by implicit QL iteration with a
//! Wilkinson shift. Only the first row of the eigenvector matrix is carried.
//! Newton refinement and Christoffel sums improve small-weight accuracy.
#![expect(
    clippy::indexing_slicing,
    clippy::too_many_lines,
    reason = "lint standard v1 baseline: refactory clears it"
)]

use crate::error::{check_above, check_finite, check_len, check_slice};
use crate::{Error, Float};

/// Computes a Gauss rule from the monic three-term recurrence.
///
/// `alpha` is the Jacobi diagonal; `sqrt(beta[k])`, for `k >= 1`, is its
/// off-diagonal. `beta[0]` is the total mass. All coefficients must be finite
/// and all `beta` entries positive. All slices must have the same length,
/// between 1 and [`crate::MAX_ORDER`]. Inputs are checked before outputs change.
/// `work` is scratch space; nodes are returned in increasing order.
///
/// Implicit QL uses at most `30 * nodes.len()` sweeps, returning
/// [`Error::NoConvergence`] otherwise. Plain Golub–Welsch weights can lose
/// relative accuracy for small weights; Newton refinement of the recurrence
/// polynomial and Christoffel weights improve this accuracy. Intermediate
/// overflow or unrepresentable results return [`Error::NoConvergence`].
/// No allocation is performed.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::golub_welsch::gauss_from_recurrence;
/// let (mut x, mut w, mut work) = ([0.0_f64; 2], [0.0; 2], [0.0; 2]);
/// gauss_from_recurrence(&[0.0, 0.0], &[2.0, 1.0 / 3.0],
///     &mut x, &mut w, &mut work).unwrap();
/// assert!((x[0] + libm::sqrt(1.0 / 3.0)).abs() < 1e-15);
/// assert!((w[0] - 1.0).abs() < 1e-15);
/// ```
///
/// # Errors
/// Returns an error for invalid inputs or failure of the numerical method.
pub fn gauss_from_recurrence<T: Float>(
    alpha: &[T],
    beta: &[T],
    nodes: &mut [T],
    weights: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    let n = nodes.len();
    check_slice("nodes", n, 0)?;
    check_len("weights", weights.len(), n)?;
    check_len("work", work.len(), n)?;
    check_len("alpha", alpha.len(), n)?;
    check_len("beta", beta.len(), n)?;
    for &a in alpha {
        check_finite("alpha", a)?;
    }
    for &b in beta {
        check_above("beta", b, T::ZERO, "must be finite and positive")?;
    }
    nodes.copy_from_slice(alpha);
    for k in 1..n {
        work[k - 1] = beta[k].sqrt();
    }
    gauss_in_place(nodes, weights, work, beta[0], |k| Ok((alpha[k], beta[k])))
}

// Inputs are validated by the caller. Nodes hold the diagonal and work holds
// sqrt(beta[k + 1]), followed by zero. Coefficients are replayed for refinement.
pub(crate) fn gauss_in_place<T: Float, F: Fn(usize) -> Result<(T, T), Error>>(
    nodes: &mut [T],
    weights: &mut [T],
    work: &mut [T],
    mass: T,
    coefficients: F,
) -> Result<(), Error> {
    let n = nodes.len();
    weights.fill(T::ZERO);
    weights[0] = T::ONE;
    work[n - 1] = T::ZERO;
    let mut sweeps = 0;
    for l in 0..n {
        loop {
            let mut m = l;
            while m + 1 < n {
                let scale = nodes[m].abs().max(nodes[m + 1].abs());
                if work[m].abs() <= T::EPSILON * scale {
                    break;
                }
                m += 1;
            }
            if m == l {
                break;
            }
            if sweeps == 30 * n {
                return Err(Error::NoConvergence {
                    reason: "implicit QL sweep limit",
                });
            }
            sweeps += 1;
            // The eigenvalue of the leading 2 by 2 block nearest nodes[l].
            let delta = (nodes[l + 1] - nodes[l]) * T::HALF;
            let radius = delta.hypot(work[l]);
            let shift = work[l] * (work[l] / (delta + radius.copysign(delta)));
            let mut g = (nodes[m] - nodes[l]) + shift;
            let (mut s, mut c, mut p) = (T::ONE, T::ONE, T::ZERO);
            for i in (l..m).rev() {
                // Rotate away the bulge, propagating it towards the leading end.
                let f = s * work[i];
                let b = c * work[i];
                let radius = f.hypot(g);
                work[i + 1] = radius;
                if radius == T::ZERO {
                    c = T::ONE;
                    s = T::ZERO;
                } else {
                    s = f / radius;
                    c = g / radius;
                }
                g = nodes[i + 1] - p;
                let r = (nodes[i] - g) * s + T::TWO * c * b;
                p = s * r;
                nodes[i + 1] = g + p;
                g = c * r - b;
                let z = weights[i + 1];
                weights[i + 1] = s * weights[i] + c * z;
                weights[i] = c * weights[i] - s * z;
            }
            nodes[l] = nodes[l] - p;
            work[l] = g;
            work[m] = T::ZERO;
            if !nodes[l].is_finite() || !g.is_finite() {
                return Err(Error::NoConvergence {
                    reason: "implicit QL overflow",
                });
            }
        }
    }
    for z in weights.iter_mut() {
        *z = mass * *z * *z;
    }
    // Work now holds the recurrence denominators, rather than QL off-diagonals.
    for (k, root) in work.iter_mut().enumerate().skip(1) {
        *root = coefficients(k)?.1.sqrt();
    }
    for (x, w) in nodes.iter_mut().zip(weights.iter_mut()) {
        for _ in 0..2 {
            let (p, dp, _) = christoffel(&coefficients, work, *x)?;
            let step = p / dp;
            if !step.is_finite() {
                return Err(Error::NoConvergence {
                    reason: "Newton refinement overflow",
                });
            }
            *x = *x - step;
        }
        let (_, _, sum) = christoffel(&coefficients, work, *x)?;
        *w = mass / sum;
        if !x.is_finite() || !w.is_finite() || *w <= T::ZERO {
            return Err(Error::NoConvergence {
                reason: "Christoffel weight overflow or underflow",
            });
        }
    }
    for i in 1..n {
        let (x, w) = (nodes[i], weights[i]);
        let mut j = i;
        while j > 0 && nodes[j - 1] > x {
            nodes[j] = nodes[j - 1];
            weights[j] = weights[j - 1];
            j -= 1;
        }
        nodes[j] = x;
        weights[j] = w;
    }
    Ok(())
}

// q_k are orthonormal for the measure divided by its total mass (q_0 = 1).
// The final polynomial needs no denominator: its Newton quotient is unchanged.
fn christoffel<T: Float, F: Fn(usize) -> Result<(T, T), Error>>(
    coefficients: &F,
    root_beta: &[T],
    x: T,
) -> Result<(T, T, T), Error> {
    let (mut prev, mut q) = (T::ZERO, T::ONE);
    let (mut dprev, mut dq) = (T::ZERO, T::ZERO);
    let mut sum = T::ONE;
    for k in 0..root_beta.len() {
        let alpha = coefficients(k)?.0;
        let b = if k == 0 { T::ZERO } else { root_beta[k] };
        let p = (x - alpha) * q - b * prev;
        let dp = q + (x - alpha) * dq - b * dprev;
        if k + 1 == root_beta.len() {
            return Ok((p, dp, sum));
        }
        prev = q;
        dprev = dq;
        q = p / root_beta[k + 1];
        dq = dp / root_beta[k + 1];
        sum = sum + q * q;
    }
    Ok((q, dq, sum))
}
