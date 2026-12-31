//! Recurrence coefficients of a finite discrete measure with positive weights.
//!
//! Both methods return monic coefficients, with `beta[0]` equal to the total mass.
//! They use caller-owned workspace and allocate nothing.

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

/// Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.
///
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
/// The fixtures cover measures with `N <= 20` in both `f32` and `f64`; prefer
/// `f64` for larger `N`. One node gives `beta[0] = weights[0]`, and `alpha[0]` equal
/// to `nodes[0]` up to rounding.
///
/// For `T = f32`, the inputs, `work` and the coefficients are `f32`; this routine
/// does not compute in `f64` and round. Rounding and overflow follow `f32`.
///
/// # Errors
///
/// - [`Error::EmptySlice`]: no nodes; [`Error::OrderTooLarge`]: too many nodes.
/// - [`Error::LengthMismatch`]: any slice length violates the rules in Usage.
/// - [`Error::InvalidInput`]: nonfinite nodes, or nonfinite/nonpositive weights.
/// - [`Error::NoConvergence`]: a residual norm is nonpositive or nonfinite,
///   including breakdown from too few distinct support points.
///
/// # How it fits
///
/// The output describes monic polynomials for the supplied weighted points. The [discrete Stieltjes procedure](https://en.wikipedia.org/wiki/Orthogonal_polynomials) builds one polynomial at a time. A weighted mean gives `alpha`, and the squared size of the remaining part gives the next `beta`. Too few distinct points can make that size vanish. The first `beta` entry retains the total mass.
///
/// Feed the output to [`gauss_from_recurrence`](crate::gauss_from_recurrence) to build a rule. Try [`lanczos`] when this procedure loses accuracy.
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
///
/// # References
///
/// - Method: `docs/methods/discrete.md#stieltjes`
/// - Orthogonal Polynomials: Computation and Approximation, `missing` (algorithm; not read)
/// - NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29` (see-also; read directly)
/// - Status: gap: only books that were not read (read none) and no full derivation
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
    *entry_mut(beta, 0)? = mass;
    let mut coupling = T::ZERO;
    for k in 0..alpha.len() {
        let mut mean = T::ZERO;
        for i in 0..nodes.len() {
            mean = mean
                + entry(weights, i)? * entry(nodes, i)? * entry(current, i)? * entry(current, i)?;
        }
        *entry_mut(alpha, k)? = mean;
        if k + 1 == alpha.len() {
            break;
        }
        let mut norm = T::ZERO;
        for i in 0..nodes.len() {
            let residual =
                (entry(nodes, i)? - mean) * entry(current, i)? - coupling * entry(previous, i)?;
            *entry_mut(previous, i)? = residual;
            norm = norm + entry(weights, i)? * residual * residual;
        }
        if !norm.is_finite() || norm <= T::ZERO {
            return Err(Error::NoConvergence {
                reason: "discrete Stieltjes residual has no positive finite norm",
            });
        }
        *entry_mut(beta, k + 1)? = norm;
        coupling = norm.sqrt();
        for i in 0..nodes.len() {
            let next = entry(previous, i)? / coupling;
            *entry_mut(previous, i)? = entry(current, i)?;
            *entry_mut(current, i)? = next;
        }
    }
    Ok(())
}

/// Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.
///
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
/// The fixtures cover measures with `N <= 20` in both `f32` and `f64`; prefer
/// `f64` for larger `N`. One node gives `alpha[0] = nodes[0]`, `beta[0] = weights[0]`.
///
/// For `T = f32`, the inputs, `work` and the coefficients are `f32`; this routine
/// does not compute in `f64` and round. Rounding and overflow follow `f32`.
///
/// # Errors
///
/// - [`Error::EmptySlice`]: no nodes; [`Error::OrderTooLarge`]: too many nodes.
/// - [`Error::LengthMismatch`]: any slice length violates the rules in Usage.
/// - [`Error::InvalidInput`]: nonfinite nodes, or nonfinite/nonpositive weights.
///
/// Outputs are not checked for overflow: when a node difference overflows,
/// `beta` can hold an infinite value and the call still returns `Ok`.
/// [`stieltjes`] returns [`Error::NoConvergence`] for the same input.
///
/// # How it fits
///
/// The output describes monic polynomials for the same weighted points. The [Lanczos method](https://en.wikipedia.org/wiki/Lanczos_algorithm) reduces a matrix using plane rotations. These rotations combine points while retaining the recurrence information. The first `beta` entry retains the total mass. Both input and work arithmetic use the selected number type.
///
/// This is an alternative to [`stieltjes`] for the same data. Feed its coefficients to [`gauss_from_recurrence`](crate::gauss_from_recurrence) to build a rule.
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
///
/// # References
///
/// - Method: `docs/methods/discrete.md#lanczos`
/// - The numerically stable reconstruction of Jacobi matrices from spectral data, `missing` (algorithm; not read)
/// - Orthogonal Polynomials: Computation and Approximation, `missing` (algorithm; not read)
/// - NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29` (see-also; read directly)
/// - Status: gap: only books that were not read (read none) and no full derivation
pub fn lanczos<T: Float>(
    nodes: &[T],
    weights: &[T],
    alpha: &mut [T],
    beta: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    check(nodes, weights, alpha, beta, work)?;
    let (diagonal, off) = work.split_at_mut(nodes.len());
    *entry_mut(diagonal, 0)? = entry(nodes, 0)?;
    off.fill(T::ZERO);
    let mut mass = entry(weights, 0)?;
    for m in 1..nodes.len() {
        diagonal.copy_within(..m, 1);
        off.copy_within(..m, 1);
        *entry_mut(diagonal, 0)? = entry(nodes, m)?;
        *entry_mut(off, 0)? = T::ZERO;
        let root = entry(weights, m)?.sqrt().hypot(mass.sqrt());
        let mut c = entry(weights, m)?.sqrt() / root;
        let mut s = mass.sqrt() / root;
        mass = mass + entry(weights, m)?;
        for j in 0..m {
            let a = entry(diagonal, j)?;
            let b = entry(diagonal, j + 1)?;
            let t = entry(off, j)?;
            let cc = c * c;
            let ss = s * s;
            let cs = c * s;
            *entry_mut(diagonal, j)? = cc * a + T::TWO * cs * t + ss * b;
            *entry_mut(diagonal, j + 1)? = ss * a - T::TWO * cs * t + cc * b;
            *entry_mut(off, j)? = cs * (b - a) + (cc - ss) * t;
            if j + 1 < m {
                let bulge = s * entry(off, j + 1)?;
                *entry_mut(off, j + 1)? = c * entry(off, j + 1)?;
                let radius = entry(off, j)?.hypot(bulge);
                if radius == T::ZERO {
                    c = T::ONE;
                    s = T::ZERO;
                } else {
                    c = entry(off, j)? / radius;
                    s = bulge / radius;
                }
                *entry_mut(off, j)? = radius;
            }
        }
    }
    alpha.copy_from_slice(diagonal.get(..alpha.len()).ok_or(INDEX_ERROR)?);
    *entry_mut(beta, 0)? = mass;
    for k in 1..beta.len() {
        *entry_mut(beta, k)? = entry(off, k - 1)? * entry(off, k - 1)?;
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/discrete.rs"]
mod forms;
pub use forms::*;
