//! The classical families as one type, with their parameter rules, support and symmetry.
//!
//! Design point O4 (`PLAN.md`). The recurrence coefficient routines and the general Gauss
//! routines take a [`Family`]. The weights and parameter rules are those of DLMF Table 18.3.1
//! (read 2026-11-29).

use crate::error::{Error, check_above};
use crate::float::Float;

/// A classical family of orthogonal polynomials, with its parameters.
///
/// | Variant | Weight `w(x)` | Support | Parameter rule |
/// |---|---|---|---|
/// | `Legendre` | `1` | `[-1, 1]` | - |
/// | `ChebyshevT` | `(1 - x^2)^(-1/2)` | `[-1, 1]` | - |
/// | `ChebyshevU` | `(1 - x^2)^(1/2)` | `[-1, 1]` | - |
/// | `HermiteH` | `exp(-x^2)` | `(-inf, inf)` | - |
/// | `HermiteHe` | `exp(-x^2 / 2)` | `(-inf, inf)` | - |
/// | `Laguerre { alpha }` | `x^alpha exp(-x)` | `[0, inf)` | `alpha > -1` |
/// | `Gegenbauer { lambda }` | `(1 - x^2)^(lambda - 1/2)` | `[-1, 1]` | `lambda > -1/2`, `lambda != 0` |
/// | `Jacobi { alpha, beta }` | `(1 - x)^alpha (1 + x)^beta` | `[-1, 1]` | `alpha > -1`, `beta > -1` |
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::Family;
/// let family = Family::Jacobi { alpha: 0.5_f64, beta: -0.5 };
/// assert_eq!(family.check(), Ok(()));
/// assert_eq!(family.support(), (-1.0, 1.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Family<T> {
    /// Legendre `P_n`.
    Legendre,
    /// Chebyshev of the first kind `T_n`.
    ChebyshevT,
    /// Chebyshev of the second kind `U_n`.
    ChebyshevU,
    /// Hermite `H_n` (physicists).
    HermiteH,
    /// Hermite `He_n` (probabilists).
    HermiteHe,
    /// Generalized Laguerre `L_n^(alpha)` (`alpha = 0`: Laguerre `L_n`).
    Laguerre {
        /// The parameter `alpha > -1`.
        alpha: T,
    },
    /// Gegenbauer (ultraspherical) `C_n^(lambda)`.
    Gegenbauer {
        /// The parameter `lambda > -1/2`, `lambda != 0`.
        lambda: T,
    },
    /// Jacobi `P_n^(alpha, beta)`.
    Jacobi {
        /// The parameter `alpha > -1`.
        alpha: T,
        /// The parameter `beta > -1`.
        beta: T,
    },
}

impl<T: Float> Family<T> {
    /// Tells you if the shape parameters of a family are allowed. Use it before you build a rule.
    ///
    /// Checks the parameter rule of the table above.
    ///
    /// # Usage
    ///
    /// Use to validate dimensionless family parameters before building a rule;
    /// [`Self::support`] only reports the integration interval and does not validate.
    /// Laguerre and Jacobi require finite `alpha > -1` (also `beta > -1` for Jacobi).
    /// Gegenbauer requires finite `lambda > -1/2` and `lambda != 0`.
    /// The boundary values are excluded; parameter-free families always pass.
    ///
    /// For `T = f32`, the parameters are compared as `f32` values, after any rounding
    /// that the caller's conversion to `f32` made.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] names `"alpha"`, `"beta"` or `"lambda"` when the
    /// parameter is NaN, infinite or violates the bounds in Usage.
    ///
    /// # How it fits
    ///
    /// The check compares each shape parameter with its permitted bounds. Each parameter controls the shape of the family rather than the evaluation point. Every parameter must be finite, and equality at an excluded bound fails. Families without shape parameters always pass.
    ///
    /// Call this before [`Family::support`] or [`Family::is_symmetric`] when the parameters may be invalid. [`recurrence_table`](crate::recurrence_table) also checks its family before computing.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_orthopoly::Family;
    /// let family = Family::Laguerre { alpha: -0.5_f64 };
    /// assert_eq!(family.check(), Ok(()));
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::support`] gives the interval; [`Self::is_symmetric`] reports evenness.
    /// [`crate::recurrence_coefficients`] computes coefficients after validation.
    ///
    /// # References
    ///
    /// - Method: docs/methods/family.md#familycheck
    /// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, Table 18.3.1; read 2026-11-29 (range; read directly)
    /// - Status: complete
    pub fn check(&self) -> Result<(), Error> {
        let minus_one = -T::ONE;
        match *self {
            Self::Laguerre { alpha } => check_above(
                "alpha",
                alpha,
                minus_one,
                "must be finite and greater than -1",
            ),
            Self::Gegenbauer { lambda } => {
                let reason = "must be finite, greater than -1/2 and not 0";
                check_above("lambda", lambda, -T::HALF, reason)?;
                if lambda == T::ZERO {
                    return Err(Error::InvalidInput {
                        name: "lambda",
                        reason,
                    });
                }
                Ok(())
            }
            Self::Jacobi { alpha, beta } => {
                let reason = "must be finite and greater than -1";
                check_above("alpha", alpha, minus_one, reason)?;
                check_above("beta", beta, minus_one, reason)
            }
            _ => Ok(()),
        }
    }

    /// Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.
    ///
    /// The ends of the support: `(-1, 1)`, `(0, inf)` or `(-inf, inf)`.
    ///
    /// # Usage
    ///
    /// Use for the weight's interval in the dimensionless polynomial coordinate:
    /// Laguerre returns `(0, inf)`, Hermite returns `(-inf, inf)`, others `(-1, 1)`.
    /// These are endpoint values, not a restriction on polynomial evaluation inputs.
    /// Call [`Self::check`] first when parameter validity matters; this method accepts
    /// any stored parameters without checking them.
    ///
    /// For `T = f32`, the ends are `f32` values; they are exact (`-1`, `0`, `1` or
    /// an infinity).
    ///
    /// # How it fits
    ///
    /// The result gives the two ends of the interval used by the weight. This interval is called the support. Hermite uses the whole number line, and Laguerre starts at 0. The other families use -1 to 1. This query does not limit where a polynomial may be evaluated.
    ///
    /// Use [`Family::check`] first if you need parameter validation. Use [`Family::is_symmetric`] to ask about reflection around zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_orthopoly::Family;
    /// assert_eq!(Family::<f64>::ChebyshevT.support(), (-1.0, 1.0));
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::check`] validates parameters; [`Self::is_symmetric`] checks evenness.
    ///
    /// # References
    ///
    /// - Method: docs/methods/family.md#familysupport
    /// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, Table 18.3.1; read 2026-11-29 (range; read directly)
    /// - Status: complete
    pub fn support(&self) -> (T, T) {
        match self {
            Self::HermiteH | Self::HermiteHe => (-T::INFINITY, T::INFINITY),
            Self::Laguerre { .. } => (T::ZERO, T::INFINITY),
            _ => (-T::ONE, T::ONE),
        }
    }

    /// Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.
    ///
    /// True when the weight is even (`w(-x) = w(x)`), so the Gauss nodes are symmetric and
    /// every `alpha_k` is 0.
    ///
    /// # Usage
    ///
    /// Use to identify symmetry about zero for a valid family. Laguerre returns false;
    /// Jacobi returns `alpha == beta` using exact equality; all others return true.
    /// Parameters are dimensionless and are not validated here: use [`Self::check`]
    /// first. Nearly equal Jacobi parameters do not count as equal.
    ///
    /// For `T = f32`, `alpha` and `beta` are compared as `f32` values: values that
    /// differ in `f64` can be equal after rounding to `f32`.
    ///
    /// # How it fits
    ///
    /// The answer describes symmetry of the weight about zero. Laguerre returns `false`, and Jacobi returns `true` only when its two stored parameters are exactly equal. All the other families return `true`. The method does not check parameter validity or allow a tolerance for nearly equal values.
    ///
    /// Use [`Family::check`] first to establish parameter validity. For a valid symmetric family, [`recurrence_coefficients`](crate::recurrence_coefficients) gives `alpha` equal to 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_orthopoly::Family;
    /// let family = Family::Jacobi { alpha: 0.5_f64, beta: 0.5 };
    /// assert!(family.is_symmetric());
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::check`] validates parameters; [`Self::support`] gives the interval.
    /// [`crate::recurrence_coefficients`] returns the monic coefficients.
    ///
    /// # References
    ///
    /// - Method: docs/methods/family.md#familyis_symmetric
    /// - NIST Digital Library of Mathematical Functions, chapters 3 (section 3.5) and 18, Table 18.3.1; read 2026-11-29 (range; read directly)
    /// - Status: complete
    pub fn is_symmetric(&self) -> bool {
        match *self {
            Self::Laguerre { .. } => false,
            Self::Jacobi { alpha, beta } => alpha == beta,
            _ => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Family;
    use crate::error::Error;

    #[test]
    fn parameter_rules() {
        assert_eq!(Family::<f64>::Legendre.check(), Ok(()));
        assert_eq!(Family::Laguerre { alpha: -0.5_f64 }.check(), Ok(()));
        assert!(matches!(
            Family::Laguerre { alpha: -1.0_f32 }.check(),
            Err(Error::InvalidInput { name: "alpha", .. })
        ));
        for lambda in [0.0_f64, -0.5, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                Family::Gegenbauer { lambda }.check(),
                Err(Error::InvalidInput { name: "lambda", .. })
            ));
        }
        assert!(matches!(
            Family::Jacobi {
                alpha: 0.0_f64,
                beta: -1.0
            }
            .check(),
            Err(Error::InvalidInput { name: "beta", .. })
        ));
    }

    #[test]
    fn support_and_symmetry() {
        assert_eq!(Family::<f64>::ChebyshevT.support(), (-1.0, 1.0));
        assert_eq!(
            Family::Laguerre { alpha: 0.0_f32 }.support(),
            (0.0, f32::INFINITY)
        );
        assert!(Family::<f64>::HermiteHe.is_symmetric());
        assert!(
            !Family::Jacobi {
                alpha: 0.5_f64,
                beta: -0.5
            }
            .is_symmetric()
        );
        assert!(
            Family::Jacobi {
                alpha: 2.0_f64,
                beta: 2.0
            }
            .is_symmetric()
        );
    }
}
