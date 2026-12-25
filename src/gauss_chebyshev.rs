//! Gauss-Chebyshev rules of the first and second kind, in closed form.

const INDEX_ERROR: Error = Error::NoConvergence {
    reason: "quadrature output index out of bounds",
};

use crate::error::{Error, check_len, check_slice};
use crate::float::Float;

/// Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.
///
/// Writes the `n = nodes.len()` Gauss-Chebyshev first-kind rule in rising order.
///
/// For the weight `1 / sqrt(1 - x^2)`, the nodes are
/// `cos((2i - 1) pi / (2n))`, `i = 1..n`, and all weights are `pi / n`.
/// Source: DLMF 3.5.22 (spec author read 2026-11-29).
///
/// # Usage
///
/// Use for integrals of `f(x) / sqrt(1 - x^2)` on `[-1, 1]`.
/// [`crate::gauss_legendre()`] instead integrates with unit weight.
/// Provide equal-length output slices with `1 <= nodes.len() <= crate::MAX_ORDER`.
/// Nodes are dimensionless coordinates, not angles; sum `weights[i] * f(nodes[i])`
/// without applying the weight function a second time. Both precisions are accepted;
/// prefer `f64` beyond the validated `f32` orders (through 20).
/// Every node lies in `[-1, 1]` and every weight is finite and positive,
/// so no output overflows.
///
/// # Errors
///
/// Returns [`Error::EmptySlice`] for empty `nodes`, [`Error::OrderTooLarge`] for
/// `n > crate::MAX_ORDER`, or [`Error::LengthMismatch`] if the slice lengths differ.
/// Both slices remain unchanged on an error.
///
/// # How it fits
///
/// The rule includes the weight `1 / sqrt(1 - x^2)` on -1 to 1. [Closed formulas](https://en.wikipedia.org/wiki/Closed-form_expression) place the nodes using cosine values. All node weights equal `pi / n`, where `n` is the number of nodes. Apply the returned weights without applying the weight function again.
///
/// [`chebyshev_t`](crate::chebyshev_t) evaluates the polynomial whose zeros are these nodes. Choose [`gauss_chebyshev_u`] for the second-kind weight.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::gauss_chebyshev_t;
/// let mut nodes = [0.0_f64; 2];
/// let mut weights = [0.0_f64; 2];
/// gauss_chebyshev_t(&mut nodes, &mut weights).unwrap();
/// let root = 1.0 / libm::sqrt(2.0);
/// assert!((nodes[0] + root).abs() <= 32.0 * f64::EPSILON * root);
/// assert!((nodes[1] - root).abs() <= 32.0 * f64::EPSILON * root);
/// assert_eq!(weights, [core::f64::consts::PI / 2.0; 2]);
/// ```
///
/// # See also
///
/// [`gauss_chebyshev_u`] uses the second-kind weight;
/// [`crate::gauss_legendre()`] uses unit weight;
/// [`crate::chebyshev_t`] evaluates the corresponding polynomial.
///
/// # References
///
/// - Method: docs/methods/gauss_chebyshev.md#gauss_chebyshev_t
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eqs. 3.5.22, 3.5.23, 3.5.24; read 2026-11-29 (formula; read directly)
/// - Status: complete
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
        *nodes.get_mut(i).ok_or(INDEX_ERROR)? = -x;
        *nodes.get_mut(n - 1 - i).ok_or(INDEX_ERROR)? = x;
        *weights.get_mut(i).ok_or(INDEX_ERROR)? = w;
        *weights.get_mut(n - 1 - i).ok_or(INDEX_ERROR)? = w;
    }
    Ok(())
}

/// Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.
///
/// Writes the `n = nodes.len()` Gauss-Chebyshev second-kind rule in rising order.
///
/// For the weight `sqrt(1 - x^2)`, the nodes are `cos(i pi / (n + 1))` and
/// the weights are `pi / (n + 1) sin^2(i pi / (n + 1))`, `i = 1..n`.
/// Source: DLMF 3.5.23–3.5.24 (spec author read 2026-11-29).
///
/// # Usage
///
/// Use for integrals of `f(x) * sqrt(1 - x^2)` on `[-1, 1]`.
/// [`crate::gauss_legendre()`] instead integrates with unit weight.
/// Provide equal-length output slices with `1 <= nodes.len() <= crate::MAX_ORDER`.
/// Nodes are dimensionless coordinates, not angles; sum `weights[i] * f(nodes[i])`
/// without applying the weight function a second time. Both precisions are accepted;
/// prefer `f64` beyond the validated `f32` orders (through 20).
/// Every node lies in `[-1, 1]` and every weight is finite and positive,
/// so no output overflows.
///
/// # Errors
///
/// Returns [`Error::EmptySlice`] for empty `nodes`, [`Error::OrderTooLarge`] for
/// `n > crate::MAX_ORDER`, or [`Error::LengthMismatch`] if the slice lengths differ.
/// Both slices remain unchanged on an error.
///
/// # How it fits
///
/// The rule includes the weight `sqrt(1 - x^2)` on -1 to 1. [Closed formulas](https://en.wikipedia.org/wiki/Closed-form_expression) place the nodes using cosine values. Squared sine values set the weights, so they vary between nodes. Apply the returned weights without applying the weight function again.
///
/// [`chebyshev_u`](crate::chebyshev_u) evaluates the polynomial whose zeros are these nodes. Choose [`gauss_chebyshev_t`] for the first-kind weight.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::gauss_chebyshev_u;
/// let mut nodes = [0.0_f64; 2];
/// let mut weights = [0.0_f64; 2];
/// gauss_chebyshev_u(&mut nodes, &mut weights).unwrap();
/// let tolerance = 32.0 * f64::EPSILON;
/// assert!((nodes[0] + 0.5).abs() <= tolerance * 0.5);
/// assert!((nodes[1] - 0.5).abs() <= tolerance * 0.5);
/// let expected_weight = core::f64::consts::PI / 4.0;
/// assert!(weights.iter().all(|w| (w - expected_weight).abs() <= tolerance * expected_weight));
/// ```
///
/// # See also
///
/// [`gauss_chebyshev_t`] uses the first-kind weight;
/// [`crate::gauss_legendre()`] uses unit weight;
/// [`crate::chebyshev_u`] evaluates the corresponding polynomial.
///
/// # References
///
/// - Method: docs/methods/gauss_chebyshev.md#gauss_chebyshev_u
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eqs. 3.5.22, 3.5.23, 3.5.24; read 2026-11-29 (formula; read directly)
/// - Status: complete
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
        *nodes.get_mut(i).ok_or(INDEX_ERROR)? = -x;
        *nodes.get_mut(n - 1 - i).ok_or(INDEX_ERROR)? = x;
        *weights.get_mut(i).ok_or(INDEX_ERROR)? = w;
        *weights.get_mut(n - 1 - i).ok_or(INDEX_ERROR)? = w;
    }
    Ok(())
}
