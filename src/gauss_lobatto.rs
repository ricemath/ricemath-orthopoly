//! Gauss-Lobatto and left Gauss-Radau rules for the Legendre weight on `[-1, 1]`.
//!
//! Newton iteration uses the seed Legendre recurrence. Source note from
//! `spec/gauss_lobatto.yaml`: no source text was read for the Lobatto and Radau
//! formulas (`read: none`, locator missing); independent closed-form moments
//! validate them. The routines allocate nothing.

const INDEX_ERROR: Error = Error::NoConvergence {
    reason: "quadrature output index out of bounds",
};

use crate::error::{Error, check_len, check_slice};
use crate::float::Float;
use crate::legendre::{legendre_p, legendre_p_with_derivative};

// Interior Newton formulas are singular at the endpoints. A cosine seed can
// round to an endpoint in f32; reject it before evaluating an O(n) recurrence.
fn interior_newton<T: Float>(
    mut x: T,
    reason: &'static str,
    mut step_at: impl FnMut(T) -> Result<T, Error>,
) -> Result<T, Error> {
    if x.is_finite() && x.abs() < T::ONE {
        for _ in 0..64 {
            let step = step_at(x)?;
            let next = x - step;
            if !next.is_finite() || next.abs() >= T::ONE {
                break;
            }
            x = next;
            if step.abs() <= T::from_f64(4.0) * T::EPSILON {
                return Ok(x);
            }
        }
    }
    Err(Error::NoConvergence { reason })
}

/// Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.
///
/// Fills the `n`-point Gauss-Lobatto rule, exact through degree `2n - 3`.
///
/// The endpoints are `-1` and `1`; interior nodes are zeros of `P'_{n-1}`.
/// Every weight is `2 / (n (n - 1) P_{n-1}(x)^2)`. Newton's derivative is
/// obtained from `(1 - x^2) P'' = 2x P' - n(n - 1) P`.
/// Source: the formula note in `spec/gauss_lobatto.yaml` (`read: none`).
///
/// # Usage
///
/// Integrate with unit weight on the dimensionless interval `[-1, 1]` when
/// both endpoints must be sampled. Use [`crate::gauss_radau_legendre`] for
/// only the fixed left endpoint, or [`crate::gauss_legendre()`] for interior nodes.
/// Supply equal-length `nodes` and `weights`, with `2 <= nodes.len() <= MAX_ORDER`.
/// A one-node rule is invalid; map nodes and scale weights for another interval.
/// Both `f32` and `f64` are accepted; the `f32` fixtures cover orders through 20,
/// so prefer `f64` beyond that. On success every node lies in `[-1, 1]` and
/// every weight is finite and positive, so no output overflows.
///
/// For `T = f32`, the nodes, weights, the iteration and the outputs are `f32`;
/// this routine does not compute in `f64` and round. The stop
/// rule uses the `f32` machine epsilon.
///
/// # Errors
///
/// Empty `nodes` gives [`Error::EmptySlice`]; more than [`crate::MAX_ORDER`]
/// nodes gives [`Error::OrderTooLarge`]. Unequal slice lengths give
/// [`Error::LengthMismatch`] for `weights`. One node gives
/// [`Error::InvalidInput`] for `nodes`. These checks precede any output writes.
/// Newton iteration failing within 64 steps gives [`Error::NoConvergence`];
/// outputs may then be partially written.
///
/// # How it fits
///
/// The rule fixes nodes at -1 and 1 and finds only the inner nodes. [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) search for zeros of the slope of a Legendre polynomial. With exactly 2 nodes, there are no inner nodes to find. The iteration limit is 64 steps for each inner node.
///
/// Choose [`gauss_legendre`](crate::gauss_legendre()) when neither endpoint must be included. Choose [`gauss_radau_legendre`] when only the left endpoint is required.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::gauss_lobatto_legendre;
/// let (mut nodes, mut weights) = ([0.0_f64; 3], [0.0; 3]);
/// gauss_lobatto_legendre(&mut nodes, &mut weights).unwrap();
/// assert_eq!(nodes, [-1.0, 0.0, 1.0]);
/// assert_eq!(weights, [1.0 / 3.0, 4.0 / 3.0, 1.0 / 3.0]);
/// ```
///
/// # See also
///
/// [`crate::gauss_radau_legendre`] fixes only the left endpoint;
/// [`crate::gauss_legendre()`] uses only interior nodes.
///
/// # References
///
/// - Method: `docs/methods/gauss_lobatto.md#gauss_lobatto_legendre`
/// - No published source is cited; see the method section.
/// - Status: gap: no source read for the Lobatto and Radau formulas, and no full derivation yet
pub fn gauss_lobatto_legendre<T: Float>(nodes: &mut [T], weights: &mut [T]) -> Result<(), Error> {
    let n = nodes.len();
    check_slice("nodes", n, 0)?;
    check_len("weights", weights.len(), n)?;
    if n == 1 {
        return Err(Error::InvalidInput {
            name: "nodes",
            reason: "Lobatto needs at least two nodes",
        });
    }
    let scale = T::from_usize(n) * T::from_usize(n - 1);
    *nodes.get_mut(0).ok_or(INDEX_ERROR)? = -T::ONE;
    *nodes.get_mut(n - 1).ok_or(INDEX_ERROR)? = T::ONE;
    let endpoint_weight = T::TWO / scale;
    *weights.get_mut(0).ok_or(INDEX_ERROR)? = endpoint_weight;
    *weights.get_mut(n - 1).ok_or(INDEX_ERROR)? = endpoint_weight;
    for i in 1..n.div_ceil(2) {
        let seed = if 2 * i == n - 1 {
            T::ZERO
        } else {
            -(T::PI * T::from_usize(i) / T::from_usize(n - 1)).cos()
        };
        let x = interior_newton(seed, "Lobatto node Newton iteration", |x| {
            let (p, dp) = legendre_p_with_derivative(n - 1, x)?;
            let ddp = (T::TWO * x * dp - scale * p) / (T::ONE - x * x);
            Ok(dp / ddp)
        })?;
        let p = legendre_p(n - 1, x)?;
        let weight = T::TWO / (scale * p * p);
        *nodes.get_mut(i).ok_or(INDEX_ERROR)? = x;
        *nodes.get_mut(n - 1 - i).ok_or(INDEX_ERROR)? = -x;
        *weights.get_mut(i).ok_or(INDEX_ERROR)? = weight;
        *weights.get_mut(n - 1 - i).ok_or(INDEX_ERROR)? = weight;
    }
    Ok(())
}

/// Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.
///
/// Fills the `n`-point left Gauss-Radau rule, exact through degree `2n - 2`.
///
/// The first node is `-1`, with weight `2 / n^2`. Other nodes are the zeros
/// of `Q(x) = (P_{n-1}(x) + P_n(x)) / (1 + x)`, with weights
/// `(1 - x) / (n^2 P_{n-1}(x)^2)`. Newton iteration differentiates this
/// quotient, excluding the fixed endpoint root of its numerator.
/// Source: the formula note in `spec/gauss_lobatto.yaml` (`read: none`).
///
/// # Usage
///
/// Integrate with unit weight on the dimensionless interval `[-1, 1]` when
/// the left endpoint must be sampled. Use [`crate::gauss_lobatto_legendre`]
/// when both endpoints must be nodes, or [`crate::gauss_legendre()`] for interior nodes.
/// Supply equal-length `nodes` and `weights`, with `1 <= nodes.len() <= MAX_ORDER`.
/// The fixed endpoint is `-1`, not `1`; map nodes and scale weights for another interval.
/// Both `f32` and `f64` are accepted; the `f32` fixtures cover orders through 20,
/// so prefer `f64` beyond that. On success every node lies in `[-1, 1]` and
/// every weight is finite and positive; one node gives node `-1` with weight `2`.
///
/// # Errors
///
/// Empty `nodes` gives [`Error::EmptySlice`]; more than [`crate::MAX_ORDER`]
/// nodes gives [`Error::OrderTooLarge`]. Unequal slice lengths give
/// [`Error::LengthMismatch`] for `weights`. These checks precede output writes.
/// Newton iteration failing within 64 steps gives [`Error::NoConvergence`];
/// outputs may then be partially written. One node is valid.
///
/// # How it fits
///
/// The rule fixes the leftmost node at -1. [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) find the remaining zeros of the sum of two consecutive Legendre polynomials. With exactly 1 node, the fixed node alone gives the rule. The iteration limit is 64 steps for each node being found.
///
/// Choose [`gauss_lobatto_legendre`] when both endpoints must be included. Choose [`gauss_legendre`](crate::gauss_legendre()) when neither endpoint is required.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::gauss_radau_legendre;
/// let (mut nodes, mut weights) = ([0.0_f32; 1], [0.0; 1]);
/// gauss_radau_legendre(&mut nodes, &mut weights).unwrap();
/// assert_eq!(nodes, [-1.0]);
/// assert_eq!(weights, [2.0]);
/// ```
///
/// # See also
///
/// [`crate::gauss_lobatto_legendre`] includes both endpoints;
/// [`crate::gauss_legendre()`] uses only interior nodes.
///
/// # References
///
/// - Method: `docs/methods/gauss_lobatto.md#gauss_radau_legendre`
/// - No published source is cited; see the method section.
/// - Status: gap: no source read for the Lobatto and Radau formulas, and no full derivation yet
pub fn gauss_radau_legendre<T: Float>(nodes: &mut [T], weights: &mut [T]) -> Result<(), Error> {
    let n = nodes.len();
    check_slice("nodes", n, 0)?;
    check_len("weights", weights.len(), n)?;
    let nf = T::from_usize(n);
    let scale = nf * nf;
    *nodes.get_mut(0).ok_or(INDEX_ERROR)? = -T::ONE;
    *weights.get_mut(0).ok_or(INDEX_ERROR)? = T::TWO / scale;
    for i in 1..n {
        let seed = -(T::PI * (T::from_usize(i) + T::from_f64(0.25)) / nf).cos();
        let x = interior_newton(seed, "Radau node Newton iteration", |x| {
            let (p, dp) = legendre_p_with_derivative(n - 1, x)?;
            let (pn, dpn) = legendre_p_with_derivative(n, x)?;
            let sum = p + pn;
            Ok(sum / (dp + dpn - sum / (T::ONE + x)))
        })?;
        let p = legendre_p(n - 1, x)?;
        *nodes.get_mut(i).ok_or(INDEX_ERROR)? = x;
        *weights.get_mut(i).ok_or(INDEX_ERROR)? = (T::ONE - x) / (scale * p * p);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::interior_newton;
    use crate::Error;

    #[test]
    fn step_leaving_the_open_interval_is_rejected() {
        // Given a Newton step that lands outside (-1, 1), when solving, then fail at once.
        let mut calls = 0;
        let result = interior_newton(0.75_f64, "outside", |x| {
            calls += 1;
            Ok(if x < 1.0 { -0.5 } else { 0.0 })
        });
        assert_eq!(result, Err(Error::NoConvergence { reason: "outside" }));
        assert_eq!(calls, 1);
    }

    #[test]
    fn invalid_interior_seeds_fail_before_evaluation() {
        // Given a rounded endpoint or nonfinite seed, when solving, then do no recurrence work.
        for seed in [-1.0_f32, 1.0, f32::NAN, f32::NEG_INFINITY, f32::INFINITY] {
            let mut evaluations = 0;
            let result = interior_newton(seed, "endpoint seed", |_| {
                evaluations += 1;
                Ok(0.0)
            });
            assert_eq!(evaluations, 0);
            assert_eq!(
                result,
                Err(Error::NoConvergence {
                    reason: "endpoint seed"
                })
            );
        }
    }

    #[test]
    fn interior_newton_rejects_invalid_steps_and_exhaustion() {
        // Given a valid seed, when its next iterate leaves the interior, then fail.
        for step in [-1.0_f64, 1.0, f64::NAN, f64::INFINITY] {
            assert!(interior_newton(0.0, "invalid step", |_| Ok(step)).is_err());
        }
        // Given an oscillating step, when 64 iterations elapse, then fail without looping.
        let mut evaluations = 0;
        let result = interior_newton(0.25_f64, "iteration limit", |x| {
            evaluations += 1;
            Ok(2.0 * x)
        });
        assert_eq!(evaluations, 64);
        assert_eq!(
            result,
            Err(Error::NoConvergence {
                reason: "iteration limit"
            })
        );
        // Given a stationary interior root, when solving, then retain its exact bits.
        assert_eq!(interior_newton(0.0_f64, "root", |_| Ok(0.0)), Ok(0.0));
    }
}
