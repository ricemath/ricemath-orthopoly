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
    /// Checks the parameter rule of the table above.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] with the name of the parameter (`"alpha"`, `"beta"` or
    /// `"lambda"`) when it is NaN, infinite or outside its rule.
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

    /// The ends of the support: `(-1, 1)`, `(0, inf)` or `(-inf, inf)`.
    pub fn support(&self) -> (T, T) {
        match self {
            Self::HermiteH | Self::HermiteHe => (-T::INFINITY, T::INFINITY),
            Self::Laguerre { .. } => (T::ZERO, T::INFINITY),
            _ => (-T::ONE, T::ONE),
        }
    }

    /// True when the weight is even (`w(-x) = w(x)`), so the Gauss nodes are symmetric and
    /// every `alpha_k` is 0.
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
