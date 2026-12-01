//! Classical Gauss rules using the shared Golub–Welsch solver.
//!
//! Implicit QL diagonalization is followed by two Newton steps per node and
//! Christoffel weights from the orthonormal recurrence. No allocation occurs.
//! Sources via the specs: DLMF 3.5.26–3.5.28 (spec read 2026-11-29);
//! Golub and Welsch (1969), locator missing, read: none.
//!
//! All routines check nonempty nodes of length at most [`crate::MAX_ORDER`],
//! equal weights and work lengths, then finite family parameters in their
//! domains, before changing any slice. Nodes are returned in increasing order.
//! Unrepresentable results or failed iteration return [`Error::NoConvergence`].
#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]

use crate::error::{check_above, check_finite, check_len, check_slice};
use crate::recurrence::{recurrence_coefficients, recurrence_table};
use crate::{Error, Family, Float};

/// Gauss-Hermite rule for `exp(-x^2)` on the real line.
///
/// Uses the method, input checks and sources in the module documentation.
///
/// ```
/// use ricemath_orthopoly::gauss_classical::gauss_hermite;
/// let (mut x, mut w, mut work) = ([0.0_f64; 1], [0.0; 1], [0.0; 1]);
/// gauss_hermite(&mut x, &mut w, &mut work).unwrap();
/// assert_eq!(x[0], 0.0);
/// assert_eq!(w[0], libm::sqrt(core::f64::consts::PI));
/// ```
///
/// # Errors
/// Returns an error for invalid inputs or failure of the numerical method.
pub fn gauss_hermite<T: Float>(
    nodes: &mut [T],
    weights: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    rule(Family::HermiteH, nodes, weights, work)
}

/// Gauss-Hermite-E rule for `exp(-x^2 / 2)` on the real line.
///
/// Uses the method, input checks and sources in the module documentation.
///
/// # Errors
/// Returns an error for invalid inputs or failure of the numerical method.
pub fn gauss_hermite_e<T: Float>(
    nodes: &mut [T],
    weights: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    rule(Family::HermiteHe, nodes, weights, work)
}

/// Gauss-Laguerre rule for `exp(-x)` on `[0, infinity)`.
///
/// Uses the method, input checks and sources in the module documentation.
///
/// # Errors
/// Returns an error for invalid inputs or failure of the numerical method.
pub fn gauss_laguerre<T: Float>(
    nodes: &mut [T],
    weights: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    rule(Family::Laguerre { alpha: T::ZERO }, nodes, weights, work)
}

/// Generalized Gauss-Laguerre rule for `x^alpha exp(-x)` on `[0, infinity)`.
///
/// Requires finite `alpha > -1`. Uses the method, slice checks and sources in
/// the module documentation.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"alpha"` or `"beta"` also when an extreme parameter makes a
/// recurrence coefficient not finite or not positive.
///
/// # Errors
/// Returns an error for invalid inputs or failure of the numerical method.
pub fn gauss_gen_laguerre<T: Float>(
    alpha: T,
    nodes: &mut [T],
    weights: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    rule(Family::Laguerre { alpha }, nodes, weights, work)
}

/// Gauss-Gegenbauer rule for `(1 - x^2)^(lambda - 1/2)` on `[-1, 1]`.
///
/// Requires finite `lambda > -1/2`, `lambda != 0`. Uses the method, slice
/// checks and sources in the module documentation.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"alpha"` or `"beta"` also when an extreme parameter makes a
/// recurrence coefficient not finite or not positive.
///
/// # Errors
/// Returns an error for invalid inputs or failure of the numerical method.
pub fn gauss_gegenbauer<T: Float>(
    lambda: T,
    nodes: &mut [T],
    weights: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    rule(Family::Gegenbauer { lambda }, nodes, weights, work)
}

/// Gauss-Jacobi rule for `(1 - x)^alpha (1 + x)^beta` on `[-1, 1]`.
///
/// Requires finite `alpha > -1` and `beta > -1`. Uses the method, slice checks
/// and sources in the module documentation.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"alpha"` or `"beta"` also when an extreme parameter makes a
/// recurrence coefficient not finite or not positive.
///
/// # Errors
/// Returns an error for invalid inputs or failure of the numerical method.
pub fn gauss_jacobi<T: Float>(
    alpha: T,
    beta: T,
    nodes: &mut [T],
    weights: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    rule(Family::Jacobi { alpha, beta }, nodes, weights, work)
}

fn rule<T: Float>(
    family: Family<T>,
    nodes: &mut [T],
    weights: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    let n = nodes.len();
    check_slice("nodes", n, 0)?;
    check_len("weights", weights.len(), n)?;
    check_len("work", work.len(), n)?;
    family.check()?;
    recurrence_table(family, nodes, weights)?;
    for &a in nodes.iter() {
        check_finite("alpha", a)?;
    }
    for &b in weights.iter() {
        check_above("beta", b, T::ZERO, "must be finite and positive")?;
    }
    let mass = weights[0];
    for k in 1..n {
        work[k - 1] = weights[k].sqrt();
    }
    crate::golub_welsch::gauss_in_place(nodes, weights, work, mass, |k| {
        recurrence_coefficients(family, k)
    })
}
