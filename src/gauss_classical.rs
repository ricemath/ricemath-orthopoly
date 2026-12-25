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

use crate::error::{check_above, check_finite, check_len, check_slice};
use crate::recurrence::{recurrence_coefficients, recurrence_table};
use crate::{Error, Family, Float};

/// Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.
///
/// Gauss-Hermite rule for `exp(-x^2)` on the real line.
///
/// # Usage
///
/// Integrate with `exp(-x^2)`; use [`crate::gauss_hermite_e`] for
/// `exp(-x^2 / 2)` instead.
/// `n = nodes.len()` must be in `1..=crate::MAX_ORDER`; `weights` and
/// `work` must also have length `n`. `work` is overwritten scratch space.
/// Nodes use the dimensionless coordinate of the weight above and are sorted;
/// weights already include that weight, so do not multiply it in again.
/// Both `f32` and `f64` are accepted; the `f32` fixtures cover orders through 20,
/// so prefer `f64` beyond that. Outputs never overflow silently: an
/// unrepresentable coefficient, node or weight gives an error, not `Ok`.
///
/// For `T = f32`, the parameters (if any), the iteration and the outputs are `f32`;
/// this routine does not compute in `f64` and round. A node or weight that `f32`
/// cannot represent gives [`Error::NoConvergence`], as stated under Errors.
///
/// # Errors
///
/// [`Error::EmptySlice`] for empty `nodes`; [`Error::OrderTooLarge`] for
/// `n > crate::MAX_ORDER`; [`Error::LengthMismatch`] for a different `weights`
/// or `work` length. [`Error::NoConvergence`] for failed iteration or
/// unrepresentable intermediate values, nodes, or positive weights.
///
/// # How it fits
///
/// The rule includes the weight `exp(-x^2)` on the whole number line. The [Golub–Welsch method](https://en.wikipedia.org/wiki/Gaussian_quadrature#The_Golub%E2%80%93Welsch_algorithm) turns the family recurrence coefficients into nodes and weights. Newton refinement and Christoffel weights improve the computed rule. The nodes come out in increasing order. Apply the returned weights without applying the weight function again.
///
/// [`recurrence_table`] supplies the family coefficients for a custom rule built with [`gauss_from_recurrence`](crate::gauss_from_recurrence). Compare [`gauss_hermite_e`] when choosing the weight for your integral.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::gauss_hermite;
/// let (mut x, mut w, mut work) = ([0.0_f64; 1], [0.0; 1], [0.0; 1]);
/// gauss_hermite(&mut x, &mut w, &mut work).unwrap();
/// assert_eq!(x[0], 0.0);
/// assert_eq!(w[0], libm::sqrt(core::f64::consts::PI));
/// ```
///
/// # See also
///
/// [`crate::gauss_hermite_e`] uses the other Gaussian scale;
/// [`crate::hermite_h`] evaluates the polynomial instead of making a rule.
///
/// # References
///
/// - Method: docs/methods/gauss_classical.md#gauss_hermite
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29 (formula; read directly)
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eq. 3.5.28; read 2026-11-29 (formula; read directly)
/// - Calculation of Gauss quadrature rules, missing (algorithm; not read)
/// - Status: complete
pub fn gauss_hermite<T: Float>(
    nodes: &mut [T],
    weights: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    rule(Family::HermiteH, nodes, weights, work)
}

/// Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.
///
/// Gauss-Hermite-E rule for `exp(-x^2 / 2)` on the real line.
///
/// # Usage
///
/// Integrate with `exp(-x^2 / 2)`; use [`crate::gauss_hermite`] for
/// `exp(-x^2)` instead. These weights are not normalized probabilities.
/// `n = nodes.len()` must be in `1..=crate::MAX_ORDER`; `weights` and
/// `work` must also have length `n`. `work` is overwritten scratch space.
/// Nodes use the dimensionless coordinate of the weight above and are sorted;
/// weights already include that weight, so do not multiply it in again.
/// Both `f32` and `f64` are accepted; the `f32` fixtures cover orders through 20,
/// so prefer `f64` beyond that. Outputs never overflow silently: an
/// unrepresentable coefficient, node or weight gives an error, not `Ok`.
///
/// For `T = f32`, the parameters (if any), the iteration and the outputs are `f32`;
/// this routine does not compute in `f64` and round. A node or weight that `f32`
/// cannot represent gives [`Error::NoConvergence`], as stated under Errors.
///
/// # Errors
///
/// [`Error::EmptySlice`] for empty `nodes`; [`Error::OrderTooLarge`] for
/// `n > crate::MAX_ORDER`; [`Error::LengthMismatch`] for a different `weights`
/// or `work` length. [`Error::NoConvergence`] for failed iteration or
/// unrepresentable intermediate values, nodes, or positive weights.
///
/// # How it fits
///
/// The rule includes the weight `exp(-x^2 / 2)` on the whole number line. The [Golub–Welsch method](https://en.wikipedia.org/wiki/Gaussian_quadrature#The_Golub%E2%80%93Welsch_algorithm) turns the family recurrence coefficients into nodes and weights. Newton refinement and Christoffel weights improve the computed rule. The nodes come out in increasing order. Apply the returned weights without applying the weight function again.
///
/// [`recurrence_table`] supplies the family coefficients for a custom rule built with [`gauss_from_recurrence`](crate::gauss_from_recurrence). Compare [`gauss_hermite`] when choosing the weight for your integral.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::gauss_hermite_e;
/// let (mut x, mut w, mut work) = ([0.0_f64; 1], [0.0; 1], [0.0; 1]);
/// gauss_hermite_e(&mut x, &mut w, &mut work).unwrap();
/// assert_eq!(x[0], 0.0);
/// assert_eq!(w[0], libm::sqrt(2.0 * core::f64::consts::PI));
/// ```
///
/// # See also
///
/// [`crate::gauss_hermite`] uses `exp(-x^2)`;
/// [`crate::hermite_he`] evaluates the polynomial instead of making a rule.
///
/// # References
///
/// - Method: docs/methods/gauss_classical.md#gauss_hermite_e
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29 (formula; read directly)
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eq. 3.5.28; read 2026-11-29 (formula; read directly)
/// - Calculation of Gauss quadrature rules, missing (algorithm; not read)
/// - Status: complete
pub fn gauss_hermite_e<T: Float>(
    nodes: &mut [T],
    weights: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    rule(Family::HermiteHe, nodes, weights, work)
}

/// Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.
///
/// Gauss-Laguerre rule for `exp(-x)` on `[0, infinity)`.
///
/// # Usage
///
/// Integrate with `exp(-x)` on the positive half-line; use
/// [`crate::gauss_gen_laguerre`] when the weight also contains `x^alpha`.
/// `n = nodes.len()` must be in `1..=crate::MAX_ORDER`; `weights` and
/// `work` must also have length `n`. `work` is overwritten scratch space.
/// Nodes use the dimensionless coordinate of the weight above and are sorted;
/// weights already include that weight, so do not multiply it in again.
/// Both `f32` and `f64` are accepted; the `f32` fixtures cover orders through 20,
/// so prefer `f64` beyond that. Outputs never overflow silently: an
/// unrepresentable coefficient, node or weight gives an error, not `Ok`.
///
/// For `T = f32`, the parameters (if any), the iteration and the outputs are `f32`;
/// this routine does not compute in `f64` and round. A node or weight that `f32`
/// cannot represent gives [`Error::NoConvergence`], as stated under Errors.
///
/// # Errors
///
/// [`Error::EmptySlice`] for empty `nodes`; [`Error::OrderTooLarge`] for
/// `n > crate::MAX_ORDER`; [`Error::LengthMismatch`] for a different `weights`
/// or `work` length. [`Error::NoConvergence`] for failed iteration or
/// unrepresentable intermediate values, nodes, or positive weights.
///
/// # How it fits
///
/// The rule includes the weight `exp(-x)` from 0 to infinity. The [Golub–Welsch method](https://en.wikipedia.org/wiki/Gaussian_quadrature#The_Golub%E2%80%93Welsch_algorithm) turns the family recurrence coefficients into nodes and weights. Newton refinement and Christoffel weights improve the computed rule. The nodes come out in increasing order. Apply the returned weights without applying the weight function again.
///
/// [`recurrence_table`] supplies the family coefficients for a custom rule built with [`gauss_from_recurrence`](crate::gauss_from_recurrence). Compare [`gauss_gen_laguerre`] when choosing the weight for your integral.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::gauss_laguerre;
/// let (mut x, mut w, mut work) = ([0.0_f64; 1], [0.0; 1], [0.0; 1]);
/// gauss_laguerre(&mut x, &mut w, &mut work).unwrap();
/// assert_eq!(x[0], 1.0);
/// assert_eq!(w[0], 1.0);
/// ```
///
/// # See also
///
/// [`crate::gauss_gen_laguerre`] adds a power at the origin;
/// [`crate::laguerre_l`] evaluates the polynomial instead of making a rule.
///
/// # References
///
/// - Method: docs/methods/gauss_classical.md#gauss_laguerre
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29 (formula; read directly)
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eq. 3.5.27; read 2026-11-29 (formula; read directly)
/// - Calculation of Gauss quadrature rules, missing (algorithm; not read)
/// - Status: complete
pub fn gauss_laguerre<T: Float>(
    nodes: &mut [T],
    weights: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    rule(Family::Laguerre { alpha: T::ZERO }, nodes, weights, work)
}

/// Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.
///
/// Generalized Gauss-Laguerre rule for `x^alpha exp(-x)` on `[0, infinity)`.
///
/// # Usage
///
/// Integrate on the positive half-line with dimensionless, finite `alpha > -1`.
/// Use [`crate::gauss_laguerre`] for `alpha = 0`; the boundary `alpha = -1` is invalid.
/// `n = nodes.len()` must be in `1..=crate::MAX_ORDER`; `weights` and
/// `work` must also have length `n`. `work` is overwritten scratch space.
/// Nodes use the dimensionless coordinate of the weight above and are sorted;
/// weights already include that weight, so do not multiply it in again.
/// Both `f32` and `f64` are accepted; the `f32` fixtures cover orders through 20,
/// so prefer `f64` beyond that. Outputs never overflow silently: an
/// unrepresentable coefficient, node or weight gives an error, not `Ok`.
///
/// For `T = f32`, the parameters (if any), the iteration and the outputs are `f32`;
/// this routine does not compute in `f64` and round. A node or weight that `f32`
/// cannot represent gives [`Error::NoConvergence`], as stated under Errors.
///
/// # Errors
///
/// [`Error::EmptySlice`] for empty `nodes`; [`Error::OrderTooLarge`] for
/// `n > crate::MAX_ORDER`; [`Error::LengthMismatch`] for a different `weights`
/// or `work` length. [`Error::NoConvergence`] for failed iteration or
/// unrepresentable intermediate values, nodes, or positive weights.
/// [`Error::InvalidInput`] for nonfinite `alpha` or `alpha <= -1`, or for
/// nonfinite recurrence `alpha` coefficients or nonpositive/nonfinite recurrence
/// `beta` coefficients produced by extreme parameters.
///
/// # How it fits
///
/// The rule includes the weight `x^alpha exp(-x)` from 0 to infinity. The [Golub–Welsch method](https://en.wikipedia.org/wiki/Gaussian_quadrature#The_Golub%E2%80%93Welsch_algorithm) turns the family recurrence coefficients into nodes and weights. Newton refinement and Christoffel weights improve the computed rule. The nodes come out in increasing order. Apply the returned weights without applying the weight function again.
///
/// [`recurrence_table`] supplies the family coefficients for a custom rule built with [`gauss_from_recurrence`](crate::gauss_from_recurrence). Compare [`gauss_laguerre`] when choosing the weight for your integral.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::gauss_gen_laguerre;
/// let (mut x, mut w, mut work) = ([0.0_f64; 1], [0.0; 1], [0.0; 1]);
/// gauss_gen_laguerre(1.0, &mut x, &mut w, &mut work).unwrap();
/// assert_eq!(x[0], 2.0);
/// assert_eq!(w[0], 1.0);
/// ```
///
/// # See also
///
/// [`crate::gauss_laguerre`] fixes `alpha = 0`;
/// [`crate::gen_laguerre_l`] evaluates the polynomial instead of making a rule.
///
/// # References
///
/// - Method: docs/methods/gauss_classical.md#gauss_gen_laguerre
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29 (formula; read directly)
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eq. 3.5.27; read 2026-11-29 (formula; read directly)
/// - Calculation of Gauss quadrature rules, missing (algorithm; not read)
/// - Status: complete
pub fn gauss_gen_laguerre<T: Float>(
    alpha: T,
    nodes: &mut [T],
    weights: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    rule(Family::Laguerre { alpha }, nodes, weights, work)
}

/// Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.
///
/// Gauss-Gegenbauer rule for `(1 - x^2)^(lambda - 1/2)` on `[-1, 1]`.
///
/// # Usage
///
/// Integrate with the symmetric weight above; use [`crate::gauss_jacobi`]
/// for unequal endpoint powers. Dimensionless `lambda` must be finite,
/// `lambda > -1/2` and nonzero; zero is excluded even though the weight is integrable.
/// `n = nodes.len()` must be in `1..=crate::MAX_ORDER`; `weights` and
/// `work` must also have length `n`. `work` is overwritten scratch space.
/// Nodes use the dimensionless coordinate of the weight above and are sorted;
/// weights already include that weight, so do not multiply it in again.
/// Both `f32` and `f64` are accepted; the `f32` fixtures cover orders through 20,
/// so prefer `f64` beyond that. Outputs never overflow silently: an
/// unrepresentable coefficient, node or weight gives an error, not `Ok`.
/// Accuracy is not claimed outside the fixture parameters: for a very large
/// `lambda` the call can return `Ok` with finite but wrong weights.
///
/// For `T = f32`, the parameters (if any), the iteration and the outputs are `f32`;
/// this routine does not compute in `f64` and round. A node or weight that `f32`
/// cannot represent gives [`Error::NoConvergence`], as stated under Errors.
///
/// # Errors
///
/// [`Error::EmptySlice`] for empty `nodes`; [`Error::OrderTooLarge`] for
/// `n > crate::MAX_ORDER`; [`Error::LengthMismatch`] for a different `weights`
/// or `work` length. [`Error::NoConvergence`] for failed iteration or
/// unrepresentable intermediate values, nodes, or positive weights.
/// [`Error::InvalidInput`] for nonfinite `lambda`, `lambda <= -1/2`, or zero;
/// also for nonfinite recurrence `alpha` coefficients or nonpositive/nonfinite
/// recurrence `beta` coefficients produced by extreme parameters.
///
/// # How it fits
///
/// The rule includes the weight `(1 - x^2)^(lambda - 1/2)` on -1 to 1. The [Golub–Welsch method](https://en.wikipedia.org/wiki/Gaussian_quadrature#The_Golub%E2%80%93Welsch_algorithm) turns the family recurrence coefficients into nodes and weights. Newton refinement and Christoffel weights improve the computed rule. The nodes come out in increasing order. Apply the returned weights without applying the weight function again.
///
/// [`recurrence_table`] supplies the family coefficients for a custom rule built with [`gauss_from_recurrence`](crate::gauss_from_recurrence). Compare [`gauss_jacobi`] when choosing the weight for your integral.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::gauss_gegenbauer;
/// let (mut x, mut w, mut work) = ([0.0_f64; 1], [0.0; 1], [0.0; 1]);
/// gauss_gegenbauer(0.5, &mut x, &mut w, &mut work).unwrap();
/// assert_eq!(x[0], 0.0);
/// assert!(w[0] > 0.0);
/// ```
///
/// # See also
///
/// [`crate::gauss_jacobi`] allows unequal endpoint powers;
/// [`crate::gauss_legendre()`] uses unit weight;
/// [`crate::gegenbauer_c`] evaluates the polynomial instead of making a rule.
///
/// # References
///
/// - Method: docs/methods/gauss_classical.md#gauss_gegenbauer
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29 (formula; read directly)
/// - Calculation of Gauss quadrature rules, missing (algorithm; not read)
/// - Status: complete
pub fn gauss_gegenbauer<T: Float>(
    lambda: T,
    nodes: &mut [T],
    weights: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    rule(Family::Gegenbauer { lambda }, nodes, weights, work)
}

/// Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.
///
/// Gauss-Jacobi rule for `(1 - x)^alpha (1 + x)^beta` on `[-1, 1]`.
///
/// # Usage
///
/// Integrate with endpoint powers; use [`crate::gauss_legendre()`] for unit weight.
/// Dimensionless `alpha` and `beta` must be finite and greater than `-1`.
/// `alpha` belongs to the right endpoint factor `(1 - x)`, not `(1 + x)`.
/// `n = nodes.len()` must be in `1..=crate::MAX_ORDER`; `weights` and
/// `work` must also have length `n`. `work` is overwritten scratch space.
/// Nodes use the dimensionless coordinate of the weight above and are sorted;
/// weights already include that weight, so do not multiply it in again.
/// Both `f32` and `f64` are accepted; the `f32` fixtures cover orders through 20,
/// so prefer `f64` beyond that. Outputs never overflow silently: an
/// unrepresentable coefficient, node or weight gives an error, not `Ok`.
///
/// For `T = f32`, the parameters (if any), the iteration and the outputs are `f32`;
/// this routine does not compute in `f64` and round. A node or weight that `f32`
/// cannot represent gives [`Error::NoConvergence`], as stated under Errors.
///
/// # Errors
///
/// [`Error::EmptySlice`] for empty `nodes`; [`Error::OrderTooLarge`] for
/// `n > crate::MAX_ORDER`; [`Error::LengthMismatch`] for a different `weights`
/// or `work` length. [`Error::NoConvergence`] for failed iteration or
/// unrepresentable intermediate values, nodes, or positive weights.
/// [`Error::InvalidInput`] for nonfinite `alpha` or `beta`, or either `<= -1`;
/// also for nonfinite recurrence `alpha` coefficients or nonpositive/nonfinite
/// recurrence `beta` coefficients produced by extreme parameters.
///
/// # How it fits
///
/// The rule includes the weight `(1 - x)^alpha (1 + x)^beta` on -1 to 1. The [Golub–Welsch method](https://en.wikipedia.org/wiki/Gaussian_quadrature#The_Golub%E2%80%93Welsch_algorithm) turns the family recurrence coefficients into nodes and weights. Newton refinement and Christoffel weights improve the computed rule. The nodes come out in increasing order. Apply the returned weights without applying the weight function again.
///
/// [`recurrence_table`] supplies the family coefficients for a custom rule built with [`gauss_from_recurrence`](crate::gauss_from_recurrence). Compare [`gauss_gegenbauer`] when choosing the weight for your integral.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::gauss_jacobi;
/// let (mut x, mut w, mut work) = ([0.0_f64; 1], [0.0; 1], [0.0; 1]);
/// gauss_jacobi(0.0, 0.0, &mut x, &mut w, &mut work).unwrap();
/// assert_eq!(x[0], 0.0);
/// assert!(w[0] > 0.0);
/// ```
///
/// # See also
///
/// [`crate::gauss_legendre()`] fixes both powers to zero;
/// [`crate::gauss_gegenbauer`] uses equal endpoint powers;
/// [`crate::jacobi_p`] evaluates the polynomial instead of making a rule.
///
/// # References
///
/// - Method: docs/methods/gauss_classical.md#gauss_jacobi
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29 (formula; read directly)
/// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, eq. 3.5.26; read 2026-11-29 (formula; read directly)
/// - Calculation of Gauss quadrature rules, missing (algorithm; not read)
/// - Status: complete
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
    let mass = *weights
        .first()
        .ok_or(Error::EmptySlice { name: "weights" })?;
    for (slot, &beta) in work.iter_mut().zip(weights.iter().skip(1)) {
        *slot = beta.sqrt();
    }
    crate::golub_welsch::gauss_in_place(nodes, weights, work, mass, |k| {
        recurrence_coefficients(family, k)
    })
}
