//! Monic recurrence coefficients of the classical orthogonal polynomial families.
//!
//! The convention is `x p_k = p_{k+1} + alpha_k p_k + beta_k p_{k-1}`,
//! with `beta_0` equal to the integral of the weight.

use crate::error::{check_len, check_order, check_slice};
use crate::{Error, Family, Float};

/// Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.
///
/// Returns the monic recurrence coefficients `(alpha_k, beta_k)`.
///
/// Symmetric families have `alpha_k = 0` exactly. For positive `k`, Legendre has
/// `beta_k = k^2 / (4k^2 - 1)`, Chebyshev T has `beta_1 = 1/2` and otherwise
/// `beta_k = 1/4`, Chebyshev U has `beta_k = 1/4`, Hermite H has `beta_k = k/2`,
/// and Hermite He has `beta_k = k`. Laguerre has `alpha_k = 2k + a + 1` and
/// `beta_k = k(k+a)`. Gegenbauer has
/// `beta_k = k(k+2lambda-1) / (4(k+lambda)(k+lambda-1))`.
/// Jacobi has `alpha_k = (b^2-a^2)/((2k+a+b)(2k+a+b+2))` and
/// `beta_k = 4k(k+a)(k+b)(k+a+b)/((2k+a+b)^2(2k+a+b+1)(2k+a+b-1))`.
/// Removable singularities use cancelled forms. At zero, `beta_0` is the
/// weight integral, evaluated with log-gamma and exponential for parameterized families.
///
/// Checks `k <= crate::MAX_ORDER` before checking the finite parameters and domains
/// of [`Family::check`]. Sources: DLMF 3.5.30 and Table 18.3.1 (spec read 2026-11-29),
/// and the Jacobi recurrence in DLMF 18.9.2 (spec read 2026-11-29).
///
/// # Usage
/// Use for one index `k`; use [`recurrence_table`] to fill `k = 0..n` in one call.
/// `family` carries dimensionless parameters: `alpha > -1`, `beta > -1`, `lambda > -1/2`
/// and `lambda != 0`. `k` is an index from 0 to [`MAX_ORDER`](crate::MAX_ORDER).
/// Both `f32` and `f64` work; use `f64` when you need more digits.
/// Common mistakes: these are the monic coefficients, not the `A_k`, `B_k`, `C_k` of the
/// standard normalization; `beta_0` is the weight integral, not 0.
///
/// # Errors
/// - [`Error::OrderTooLarge`] (name `"k"`): `k > MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"alpha"`, `"beta"` or `"lambda"`): a family parameter
///   is NaN, infinite or outside its rule.
///
/// # How it fits
///
/// Each pair describes how to build the next monic polynomial from the two before it. [Closed formulas](https://en.wikipedia.org/wiki/Closed-form_expression) give the pair directly for the chosen family and index. At index 0, `beta` is the integral of the weight. For a symmetric family, `alpha` is exactly 0.
///
/// Use [`Family::check`] to check the family parameters. Use [`recurrence_table`] when you need several consecutive pairs.
///
/// # Examples
/// ```
/// use ricemath_orthopoly::{Family, recurrence_coefficients};
///
/// fn main() -> Result<(), ricemath_orthopoly::Error> {
///     // Laguerre, alpha = 0: alpha_k = 2k + 1, beta_k = k^2.
///     let family = Family::Laguerre { alpha: 0.0_f64 };
///     assert_eq!(recurrence_coefficients(family, 2)?, (5.0, 4.0));
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`recurrence_table`]: the batch form, into two caller slices.
/// - [`gauss_from_recurrence`](crate::gauss_from_recurrence): makes a Gauss rule from these coefficients.
/// - [`stieltjes`](crate::stieltjes): finds the coefficients of a discrete measure.
/// - [`lanczos`](crate::lanczos): the same for a discrete measure, by the Lanczos method.
///
/// # References
///
/// - Method: `docs/methods/recurrence.md#recurrence_coefficients`
/// - NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29` (formula; read directly)
/// - NIST Digital Library of Mathematical Functions (DLMF), `Table 18.3.1; read 2026-11-29` (range; read directly)
/// - NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.2; read 2026-11-29` (formula; read directly)
/// - Status: complete
pub fn recurrence_coefficients<T: Float>(family: Family<T>, k: usize) -> Result<(T, T), Error> {
    check_order("k", k)?;
    family.check()?;
    Ok(coefficients(family, k))
}

/// Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.
///
/// Fills `alpha[k]` and `beta[k]` with the monic recurrence coefficients.
///
/// Uses the formulas of [`recurrence_coefficients`], including the weight integral
/// at `beta[0]` and exact zero `alpha[k]` for symmetric families. Sources: DLMF
/// 3.5.30 and Table 18.3.1 (spec read 2026-11-29).
///
/// Checks that `alpha` is nonempty and has at most `crate::MAX_ORDER + 1` entries,
/// then that `beta` has the same length, then checks [`Family::check`]. On an input
/// error neither slice is changed. The slices belong to the caller; no allocation occurs.
///
/// # Usage
/// Use to get `k = 0..n`; for a single index use [`recurrence_coefficients`].
/// `family` carries dimensionless parameters: `alpha > -1`, `beta > -1`, `lambda > -1/2`
/// and `lambda != 0`. The length `n` of `alpha` and `beta` is from 1 to `MAX_ORDER + 1`.
/// Both `f32` and `f64` work; use `f64` when you need more digits.
/// Common mistakes: slices of different lengths; reading these monic coefficients as the
/// `A_k`, `B_k`, `C_k` of the standard normalization.
///
/// # Errors
/// - [`Error::EmptySlice`] (name `"alpha"`): `alpha` is empty.
/// - [`Error::OrderTooLarge`] (name `"alpha"`): `alpha` has more than `MAX_ORDER + 1` entries.
/// - [`Error::LengthMismatch`] (name `"beta"`): `beta` and `alpha` differ in length.
/// - [`Error::InvalidInput`] (name `"alpha"`, `"beta"` or `"lambda"`): a family parameter
///   is NaN, infinite or outside its rule.
///
/// # How it fits
///
/// The output lists describe successive steps of the monic recurrence. [Closed formulas](https://en.wikipedia.org/wiki/Closed-form_expression) compute each pair without building polynomial values. The first `beta` entry is the total integral of the weight. The caller supplies both lists, so the function makes no memory requests.
///
/// Pass equal-length lists and a family that passes [`Family::check`]. Feed the table to [`gauss_from_recurrence`](crate::gauss_from_recurrence) to build a rule.
///
/// # Examples
/// ```
/// use ricemath_orthopoly::{Family, recurrence_table};
///
/// fn main() -> Result<(), ricemath_orthopoly::Error> {
///     let (mut alpha, mut beta) = ([0.0_f32; 3], [0.0_f32; 3]);
///     recurrence_table(Family::HermiteH, &mut alpha, &mut beta)?;
///     assert_eq!(alpha, [0.0; 3]);
///     assert_eq!(beta[2], 1.0);
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`recurrence_coefficients`]: one index, returned by value.
/// - [`gauss_from_recurrence`](crate::gauss_from_recurrence): makes a Gauss rule from these tables.
/// - [`stieltjes`](crate::stieltjes): fills such tables for a discrete measure.
/// - [`lanczos`](crate::lanczos): the same for a discrete measure, by the Lanczos method.
///
/// # References
///
/// - Method: `docs/methods/recurrence.md#recurrence_table`
/// - NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29` (formula; read directly)
/// - NIST Digital Library of Mathematical Functions (DLMF), `Table 18.3.1; read 2026-11-29` (range; read directly)
/// - NIST Digital Library of Mathematical Functions (DLMF), `eq. 18.9.2; read 2026-11-29` (formula; read directly)
/// - Status: complete
pub fn recurrence_table<T: Float>(
    family: Family<T>,
    alpha: &mut [T],
    beta: &mut [T],
) -> Result<(), Error> {
    check_slice("alpha", alpha.len(), 1)?;
    check_len("beta", beta.len(), alpha.len())?;
    family.check()?;
    for (k, (a, b)) in alpha.iter_mut().zip(beta.iter_mut()).enumerate() {
        (*a, *b) = coefficients(family, k);
    }
    Ok(())
}

// All inputs have been checked before this helper is called.
fn coefficients<T: Float>(family: Family<T>, k: usize) -> (T, T) {
    let n = T::from_usize(k);
    let four = T::TWO * T::TWO;
    let quarter = T::ONE / four;
    match family {
        Family::Legendre => (
            T::ZERO,
            if k == 0 {
                T::TWO
            } else {
                n * n / (four * n * n - T::ONE)
            },
        ),
        Family::ChebyshevT => (
            T::ZERO,
            match k {
                0 => T::PI,
                1 => T::HALF,
                _ => quarter,
            },
        ),
        Family::ChebyshevU => (T::ZERO, if k == 0 { T::PI * T::HALF } else { quarter }),
        Family::HermiteH => (T::ZERO, if k == 0 { T::PI.sqrt() } else { n * T::HALF }),
        Family::HermiteHe => (T::ZERO, if k == 0 { (T::TWO * T::PI).sqrt() } else { n }),
        Family::Laguerre { alpha } => (
            T::TWO * n + alpha + T::ONE,
            if k == 0 {
                (alpha + T::ONE).ln_gamma().exp()
            } else {
                n * (n + alpha)
            },
        ),
        Family::Gegenbauer { lambda } => {
            let b = if k == 0 {
                (T::HALF * T::PI.ln() + (lambda + T::HALF).ln_gamma()
                    - (lambda + T::ONE).ln_gamma())
                .exp()
            } else if k == 1 {
                T::ONE / (T::TWO * (lambda + T::ONE))
            } else {
                n * (n + T::TWO * lambda - T::ONE) / (four * (n + lambda) * (n + lambda - T::ONE))
            };
            (T::ZERO, b)
        }
        Family::Jacobi { alpha: a, beta: b } => {
            let s = a + b;
            let t = T::TWO * n + s;
            let al = if a == b {
                T::ZERO
            } else if k == 0 {
                (b - a) / (s + T::TWO)
            } else {
                (b - a) * s / (t * (t + T::TWO))
            };
            let be = if k == 0 {
                ((s + T::ONE) * T::TWO.ln() + (a + T::ONE).ln_gamma() + (b + T::ONE).ln_gamma()
                    - (s + T::TWO).ln_gamma())
                .exp()
            } else if k == 1 {
                four * (T::ONE + a) * (T::ONE + b)
                    / ((T::TWO + s) * (T::TWO + s) * (T::from_usize(3) + s))
            } else {
                four * n * (n + a) * (n + b) * (n + s) / (t * t * (t + T::ONE) * (t - T::ONE))
            };
            (al, be)
        }
    }
}
