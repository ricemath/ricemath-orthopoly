//! The Gauss-Legendre rule, computed by Newton iteration on `P_n`.

const INDEX_ERROR: Error = Error::NoConvergence {
    reason: "quadrature output index out of bounds",
};

use crate::error::{Error, check_len, check_slice};
use crate::float::Float;
use crate::legendre::legendre_p_with_derivative;

/// Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.
///
/// Writes the `n = nodes.len()` Gauss-Legendre nodes in rising order and their weights.
///
/// The nodes are the zeros of `P_n`; the weights are
/// `2 / ((1 - x^2) P_n'(x)^2)`. Newton iteration starts at
/// `cos(pi (i + 3/4) / (n + 1/2))`; symmetric nodes share a weight.
/// Source: DLMF 3.5.21 (spec author read 2026-11-29).
///
/// # Usage
///
/// Integrate with unit weight on the dimensionless interval `[-1, 1]`.
/// Use [`crate::gauss_lobatto_legendre`] when both endpoints must be nodes.
/// Supply equal-length `nodes` and `weights`, with `1 <= nodes.len() <= MAX_ORDER`.
/// Map nodes and scale weights for a different interval; the endpoints are not nodes.
/// Both `f32` and `f64` are accepted; the spec's `f32` fixtures cover orders
/// through 20. Prefer `f64` beyond that validated `f32` coverage.
/// On success every node lies in `[-1, 1]` and every weight is finite and
/// positive, so no output overflows; one node gives node `0` with weight `2`.
///
/// # Errors
///
/// Returns [`Error::EmptySlice`] for empty `nodes`, [`Error::OrderTooLarge`] for
/// `n > crate::MAX_ORDER`, or [`Error::LengthMismatch`] if the slice lengths differ.
/// These checks leave both slices unchanged. Returns [`Error::NoConvergence`] if
/// a root needs more than 100 Newton steps; the slices may then be partly filled.
///
/// # How it fits
///
/// The nodes are the zeros of the Legendre polynomial of the requested order. [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) move each guess using the polynomial value and slope. The slope also determines the weight at each node. The nodes come out in increasing order on -1 to 1.
///
/// [`legendre_p_with_derivative`] supplies the values used in the node search. Choose [`gauss_lobatto_legendre`](crate::gauss_lobatto_legendre) when both ends must be nodes.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::gauss_legendre;
/// let mut nodes = [0.0_f64; 2];
/// let mut weights = [0.0_f64; 2];
/// gauss_legendre(&mut nodes, &mut weights).unwrap();
/// let root = 1.0 / libm::sqrt(3.0);
/// assert!((nodes[0] + root).abs() < 1e-15);
/// assert!((nodes[1] - root).abs() < 1e-15);
/// assert!(weights.iter().all(|w| (w - 1.0).abs() < 1e-15));
/// ```
///
/// # See also
///
/// [`crate::gauss_lobatto_legendre`] includes both endpoints;
/// [`crate::gauss_radau_legendre`] fixes the left endpoint;
/// [`crate::gauss_from_recurrence`] accepts a general monic recurrence.
///
/// # References
///
/// - Method: docs/methods/gauss_legendre.md#gauss_legendre
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eq. 3.5.21; read 2026-11-29 (formula; read directly)
/// - Status: complete
pub fn gauss_legendre<T: Float>(nodes: &mut [T], weights: &mut [T]) -> Result<(), Error> {
    check_slice("nodes", nodes.len(), 0)?;
    check_len("weights", weights.len(), nodes.len())?;
    let n = nodes.len();
    for i in 0..n.div_ceil(2) {
        let middle = i == n - 1 - i;
        let mut x = if middle {
            T::ZERO
        } else {
            (T::PI * (T::from_usize(i) + T::from_f64(0.75)) / (T::from_usize(n) + T::HALF)).cos()
        };
        let mut converged = middle;
        if !middle {
            for _ in 0..100 {
                let (p, dp) = legendre_p_with_derivative(n, x)?;
                let step = p / dp;
                x = x - step;
                if step.abs() <= T::TWO * T::EPSILON * x.abs() {
                    converged = true;
                    break;
                }
            }
        }
        if !converged {
            return Err(Error::NoConvergence {
                reason: "Gauss-Legendre Newton iteration exceeded 100 steps",
            });
        }
        let (_, dp) = legendre_p_with_derivative(n, x)?;
        let w = T::TWO / ((T::ONE - x * x) * dp * dp);
        *nodes.get_mut(i).ok_or(INDEX_ERROR)? = -x;
        *nodes.get_mut(n - 1 - i).ok_or(INDEX_ERROR)? = x;
        *weights.get_mut(i).ok_or(INDEX_ERROR)? = w;
        *weights.get_mut(n - 1 - i).ok_or(INDEX_ERROR)? = w;
    }
    Ok(())
}
