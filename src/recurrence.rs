//! Monic recurrence coefficients of the classical orthogonal polynomial families.
//!
//! The convention is `x p_k = p_{k+1} + alpha_k p_k + beta_k p_{k-1}`,
//! with `beta_0` equal to the integral of the weight.

use crate::error::{check_len, check_order, check_slice};
use crate::{Error, Family, Float};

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
/// ```
/// use ricemath_orthopoly::{Family, recurrence::recurrence_coefficients};
/// assert_eq!(recurrence_coefficients(Family::<f64>::HermiteH, 2), Ok((0.0, 1.0)));
/// ```
///
/// # Errors
/// Returns an error for invalid inputs or failure of the numerical method.
pub fn recurrence_coefficients<T: Float>(family: Family<T>, k: usize) -> Result<(T, T), Error> {
    check_order("k", k)?;
    family.check()?;
    Ok(coefficients(family, k))
}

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
/// ```
/// use ricemath_orthopoly::{Family, recurrence::recurrence_table};
/// let (mut alpha, mut beta) = ([0.0_f32; 3], [0.0_f32; 3]);
/// recurrence_table(Family::HermiteH, &mut alpha, &mut beta).unwrap();
/// assert_eq!(alpha, [0.0; 3]);
/// assert_eq!(beta[2], 1.0);
/// ```
///
/// # Errors
/// Returns an error for invalid inputs or failure of the numerical method.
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
