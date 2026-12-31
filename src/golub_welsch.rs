//! Gauss rules from monic recurrence coefficients by the Golub–Welsch method.
//!
//! The symmetric Jacobi matrix is diagonalized by implicit QL iteration with a
//! Wilkinson shift. Only the first row of the eigenvector matrix is carried.
//! Newton refinement and Christoffel sums improve small-weight accuracy.

use crate::error::{check_above, check_finite, check_len, check_slice};
use crate::{Error, Float};

// A failed access indicates an internal length/index invariant was violated.
const INDEX_ERROR: Error = Error::NoConvergence {
    reason: "recurrence workspace index out of bounds",
};

fn entry<T: Copy>(values: &[T], index: usize) -> Result<T, Error> {
    values.get(index).copied().ok_or(INDEX_ERROR)
}

fn entry_mut<T>(values: &mut [T], index: usize) -> Result<&mut T, Error> {
    values.get_mut(index).ok_or(INDEX_ERROR)
}

/// Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.
///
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
///
/// # Usage
///
/// Build a rule for a custom measure from monic recurrence coefficients;
/// use [`crate::gauss_legendre()`] for unit weight on `[-1, 1]` without coefficients.
/// All five slices must have length `n`, with `1 <= n <= MAX_ORDER`.
/// `alpha` must be finite; `beta` must be finite and strictly positive.
/// Nodes have the coordinate units of `alpha`; `beta[k]` for `k >= 1` has squared
/// coordinate units, while `beta[0]` is the total mass and sets the weight units.
/// Pass monic coefficients, not orthonormal ones; do not take `sqrt(beta)` yourself.
/// `work` is overwritten scratch space; output nodes are sorted.
/// One coefficient pair gives the one-node rule `nodes[0] = alpha[0]`,
/// `weights[0] = beta[0]`. Both `f32` and `f64` are accepted; the `f32` fixtures
/// cover orders through 20, so prefer `f64` beyond that. Coefficients whose
/// Jacobi matrix overflows give [`Error::NoConvergence`], never infinite outputs.
///
/// For `T = f32`, the inputs, the iteration and the outputs are `f32`;
/// this routine does not compute in `f64` and round. A node or weight that `f32`
/// cannot represent gives [`Error::NoConvergence`], as stated under Errors.
///
/// # Errors
///
/// [`Error::EmptySlice`] for empty `nodes`; [`Error::OrderTooLarge`] for
/// `nodes.len() > MAX_ORDER`; [`Error::LengthMismatch`] for any other slice
/// whose length differs. [`Error::InvalidInput`] for nonfinite `alpha` or
/// nonfinite/nonpositive `beta`. These input checks precede output writes.
/// [`Error::NoConvergence`] for exceeding `30 * n` QL sweeps, intermediate
/// overflow, or unrepresentable nodes or positive weights; outputs may be partial.
///
/// # How it fits
///
/// The monic coefficients define a symmetric Jacobi matrix. The [Golub–Welsch method](https://en.wikipedia.org/wiki/Gaussian_quadrature#The_Golub%E2%80%93Welsch_algorithm) finds the nodes from its eigenvalues. Implicit QL iteration carries only the matrix information needed for the rule. Newton refinement and Christoffel sums improve the small weights. The nodes come out in increasing order, and `beta[0]` sets the total weight.
///
/// Obtain coefficients from [`recurrence_table`](crate::recurrence_table) for a known family or [`stieltjes`](crate::stieltjes) for weighted points. Choose [`gauss_legendre`](crate::gauss_legendre()) directly for constant weight on -1 to 1.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{gauss_from_recurrence, recurrence_table, Family};
/// let (mut alpha, mut beta) = ([0.0_f64; 2], [0.0; 2]);
/// recurrence_table(Family::Legendre, &mut alpha, &mut beta).unwrap();
/// let (mut x, mut w, mut work) = ([0.0_f64; 2], [0.0; 2], [0.0; 2]);
/// gauss_from_recurrence(&alpha, &beta, &mut x, &mut w, &mut work).unwrap();
/// assert!(x[0] < x[1]);
/// assert!(w.iter().all(|weight| *weight > 0.0));
/// ```
///
/// # See also
///
/// [`crate::recurrence_table`] supplies coefficients for classical families;
/// [`crate::stieltjes`] derives them from a discrete measure;
/// [`crate::gauss_legendre()`] directly constructs the unit-weight rule.
///
/// # References
///
/// - Method: `docs/methods/golub_welsch.md#gauss_from_recurrence`
/// - NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29` (formula; read directly)
/// - Calculation of Gauss quadrature rules, `missing` (algorithm; not read)
/// - Status: complete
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
        *entry_mut(work, k - 1)? = entry(beta, k)?.sqrt();
    }
    gauss_in_place(nodes, weights, work, entry(beta, 0)?, |k| {
        Ok((entry(alpha, k)?, entry(beta, k)?))
    })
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
    implicit_ql(nodes, weights, work)?;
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
        let (x, w) = (entry(nodes, i)?, entry(weights, i)?);
        let mut j = i;
        while j > 0 && entry(nodes, j - 1)? > x {
            *entry_mut(nodes, j)? = entry(nodes, j - 1)?;
            *entry_mut(weights, j)? = entry(weights, j - 1)?;
            j -= 1;
        }
        *entry_mut(nodes, j)? = x;
        *entry_mut(weights, j)? = w;
    }
    Ok(())
}

// Diagonalize the Jacobi matrix while carrying its first eigenvector row.
fn implicit_ql<T: Float>(nodes: &mut [T], weights: &mut [T], work: &mut [T]) -> Result<(), Error> {
    let n = nodes.len();
    weights.fill(T::ZERO);
    *entry_mut(weights, 0)? = T::ONE;
    *entry_mut(work, n - 1)? = T::ZERO;
    let mut sweeps = 0;
    for l in 0..n {
        loop {
            let mut m = l;
            while m + 1 < n {
                let scale = entry(nodes, m)?.abs().max(entry(nodes, m + 1)?.abs());
                if entry(work, m)?.abs() <= T::EPSILON * scale {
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
            let delta = (entry(nodes, l + 1)? - entry(nodes, l)?) * T::HALF;
            let radius = delta.hypot(entry(work, l)?);
            let shift = entry(work, l)? * (entry(work, l)? / (delta + radius.copysign(delta)));
            let mut g = (entry(nodes, m)? - entry(nodes, l)?) + shift;
            let (mut s, mut c, mut p) = (T::ONE, T::ONE, T::ZERO);
            for i in (l..m).rev() {
                // Rotate away the bulge, propagating it towards the leading end.
                let f = s * entry(work, i)?;
                let b = c * entry(work, i)?;
                let radius = f.hypot(g);
                *entry_mut(work, i + 1)? = radius;
                if radius == T::ZERO {
                    c = T::ONE;
                    s = T::ZERO;
                } else {
                    s = f / radius;
                    c = g / radius;
                }
                g = entry(nodes, i + 1)? - p;
                let r = (entry(nodes, i)? - g) * s + T::TWO * c * b;
                p = s * r;
                *entry_mut(nodes, i + 1)? = g + p;
                g = c * r - b;
                let z = entry(weights, i + 1)?;
                *entry_mut(weights, i + 1)? = s * entry(weights, i)? + c * z;
                *entry_mut(weights, i)? = c * entry(weights, i)? - s * z;
            }
            *entry_mut(nodes, l)? = entry(nodes, l)? - p;
            *entry_mut(work, l)? = g;
            *entry_mut(work, m)? = T::ZERO;
            if !entry(nodes, l)?.is_finite() || !g.is_finite() {
                return Err(Error::NoConvergence {
                    reason: "implicit QL overflow",
                });
            }
        }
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
        let b = if k == 0 {
            T::ZERO
        } else {
            entry(root_beta, k)?
        };
        let p = (x - alpha) * q - b * prev;
        let dp = q + (x - alpha) * dq - b * dprev;
        if k + 1 == root_beta.len() {
            return Ok((p, dp, sum));
        }
        prev = q;
        dprev = dq;
        q = p / entry(root_beta, k + 1)?;
        dq = dp / entry(root_beta, k + 1)?;
        sum = sum + q * q;
    }
    Ok((q, dq, sum))
}

#[rustfmt::skip]
#[path = "generated/golub_welsch.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::gauss_in_place;
    use crate::Error;
    use core::cell::Cell;

    #[test]
    fn ql_deflates_at_epsilon_times_larger_neighbor() {
        let edge = 4.0 * f64::EPSILON;
        let (mut nodes, mut weights, mut work) = ([1.0_f64, 4.0], [0.0; 2], [edge, 0.0]);
        let failure = Error::NoConvergence {
            reason: "coefficient unavailable",
        };
        assert_eq!(
            gauss_in_place(&mut nodes, &mut weights, &mut work, 5.0, |_| Err(failure)),
            Err(failure)
        );
        assert_eq!(nodes.map(f64::to_bits), [1.0_f64, 4.0].map(f64::to_bits));
        assert_eq!(weights.map(f64::to_bits), [5.0_f64, 0.0].map(f64::to_bits));
        assert_eq!(work[0].to_bits(), edge.to_bits());
    }

    #[test]
    fn ql_rejects_infinite_node_with_finite_residual() {
        // This finite symmetric matrix has an eigenvalue below -MAX.
        let (mut nodes, mut weights, mut work) = ([-f64::MAX; 2], [0.0; 2], [f64::MAX / 2.0, 0.0]);
        let calls = Cell::new(0);
        assert_eq!(
            gauss_in_place(&mut nodes, &mut weights, &mut work, 1.0, |_| {
                calls.set(calls.get() + 1);
                Err(Error::NoConvergence {
                    reason: "coefficient unavailable",
                })
            }),
            Err(Error::NoConvergence {
                reason: "implicit QL overflow"
            })
        );
        assert_eq!(calls.get(), 0);
        assert!(!nodes[0].is_finite());
        assert!(work[0].is_finite());
    }

    #[test]
    fn rank_one_ql_preserves_exact_zero_eigenvalues() {
        // Outer products [p,q]^T [p,q] have an exact zero eigenvalue.
        for (p, q) in [
            (1, 2),
            (2, 11),
            (3, 7),
            (4, 5),
            (5, 11),
            (6, 7),
            (7, 8),
            (9, 12),
            (10, 11),
            (12, 5),
        ] {
            let (p, q) = (f64::from(p), f64::from(q));
            let (mut nodes, mut weights, mut work) = ([p * p, q * q], [0.0; 2], [p * q, 0.0]);
            let failure = Error::NoConvergence {
                reason: "coefficient unavailable",
            };
            assert_eq!(
                gauss_in_place(&mut nodes, &mut weights, &mut work, 1.0, |_| Err(failure)),
                Err(failure)
            );
            let zero = nodes[0].abs().min(nodes[1].abs());
            assert_eq!(zero.to_bits(), 0.0_f64.to_bits(), "p={p}, q={q}");
        }
    }

    #[test]
    fn christoffel_rejects_nonfinite_weight_with_finite_node() {
        // Exercise the internal result guard directly; the public entry checks mass.
        let (mut nodes, mut weights, mut work) = ([2.0_f64], [0.0], [0.0]);
        assert_eq!(
            gauss_in_place(&mut nodes, &mut weights, &mut work, f64::INFINITY, |_| Ok(
                (2.0, 1.0)
            )),
            Err(Error::NoConvergence {
                reason: "Christoffel weight overflow or underflow"
            })
        );
        assert!(nodes[0].is_finite());
        assert!(!weights[0].is_finite());
    }

    #[test]
    fn ql_subnormal_stagnation_stops_at_sweep_limit() {
        #[cfg(not(feature = "std"))]
        extern crate std;
        // A watchdog also makes a broken sweep counter fail promptly.
        let (send, receive) = std::sync::mpsc::channel();
        let worker = std::thread::spawn(move || {
            // Rounded rotations stagnate for this subnormal symmetric matrix.
            let tiny = f64::from_bits(1);
            let (mut nodes, mut weights, mut work) =
                ([-3.0 * tiny; 3], [0.0; 3], [tiny, tiny, 0.0]);
            let calls = Cell::new(0);
            let result = gauss_in_place(&mut nodes, &mut weights, &mut work, 1.0, |_| {
                calls.set(calls.get() + 1);
                Ok((0.0, 1.0))
            });
            send.send((result, calls.get())).unwrap();
        });
        let (result, calls) = receive
            .recv_timeout(core::time::Duration::from_secs(1))
            .unwrap();
        worker.join().unwrap();
        assert_eq!(
            result,
            Err(Error::NoConvergence {
                reason: "implicit QL sweep limit"
            })
        );
        assert_eq!(calls, 0);
    }

    #[test]
    fn ql_eigenpairs_survive_coefficient_failure() {
        // Stop before refinement: these exact matrices have eigenvalues 0 and 5.
        // Their first eigenvector components squared are (4/5, 1/5), or reversed.
        for (diagonal, expected) in [([1.0_f64, 4.0], [4.0, 1.0]), ([4.0, 1.0], [1.0, 4.0])] {
            let (mut nodes, mut weights, mut work) = (diagonal, [0.0; 2], [2.0, 0.0]);
            let calls = Cell::new(0);
            let failure = Error::NoConvergence {
                reason: "coefficient unavailable",
            };
            let result = gauss_in_place(&mut nodes, &mut weights, &mut work, 5.0, |_| {
                calls.set(calls.get() + 1);
                Err(failure)
            });
            assert_eq!(result, Err(failure));
            assert_eq!(calls.get(), 1);
            for (&x, &w) in nodes.iter().zip(&weights) {
                let (root, weight) = if x < 2.5 {
                    (0.0, expected[0])
                } else {
                    (5.0, expected[1])
                };
                assert!((x - root).abs() <= 32.0 * f64::EPSILON);
                assert!((w - weight).abs() <= 64.0 * f64::EPSILON);
            }
            assert!((nodes[0] - nodes[1]).abs() > 4.0);
        }
    }

    #[test]
    fn ql_three_by_three_eigenvectors_before_refinement() {
        // Diagonal 2, off-diagonal 1: roots 2-sqrt(2), 2, 2+sqrt(2).
        // With mass 4 the corresponding first-component weights are 1, 2, 1.
        let (mut nodes, mut weights, mut work) = ([2.0_f64; 3], [0.0; 3], [1.0, 1.0, 0.0]);
        let failure = Error::NoConvergence {
            reason: "coefficient unavailable",
        };
        assert_eq!(
            gauss_in_place(&mut nodes, &mut weights, &mut work, 4.0, |_| Err(failure)),
            Err(failure)
        );
        let mut pairs = [
            (nodes[0], weights[0]),
            (nodes[1], weights[1]),
            (nodes[2], weights[2]),
        ];
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        let radius = libm::sqrt(2.0);
        for ((x, w), (root, weight)) in
            pairs
                .into_iter()
                .zip([(2.0 - radius, 1.0), (2.0, 2.0), (2.0 + radius, 1.0)])
        {
            assert!((x - root).abs() <= 64.0 * f64::EPSILON);
            assert!((w - weight).abs() <= 64.0 * f64::EPSILON);
        }
    }

    #[test]
    fn sort_keeps_the_order_of_equal_nodes() {
        // The recurrence has p_2(x) = (x + 1)^2 - 1, so +0 and -0 are both exact
        // roots with equal weights. They compare equal: the sort must not swap them.
        let (mut nodes, mut weights, mut work) = ([0.0_f64, -0.0], [0.0; 2], [0.0; 2]);
        gauss_in_place(&mut nodes, &mut weights, &mut work, 2.0, |_| {
            Ok((-1.0, 1.0))
        })
        .unwrap();
        assert_eq!(nodes.map(f64::to_bits), [0.0_f64, -0.0].map(f64::to_bits));
        assert_eq!(weights.map(f64::to_bits), [1.0_f64; 2].map(f64::to_bits));
    }
}
