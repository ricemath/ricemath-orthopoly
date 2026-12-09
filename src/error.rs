//! The error type of every routine, the order limit, and the shared input checks.
//!
//! Design point O3 (`PLAN.md`). The checks are crate-internal: a routine calls them first, in
//! the order of its arguments, and computes nothing before they pass.

use core::fmt;

use crate::float::Float;

/// The largest polynomial order, Gauss rule length or coefficient index that a routine
/// accepts: `2^20`. Below it every integer coefficient of the recurrences (such as `2k + 1`,
/// `4k + 2`) is exact in `f32`.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{chebyshev_t, Error, MAX_ORDER};
/// assert!(matches!(
///     chebyshev_t(MAX_ORDER + 1, 0.5_f64),
///     Err(Error::OrderTooLarge { max: MAX_ORDER, .. })
/// ));
/// ```
pub const MAX_ORDER: usize = 1 << 20;

/// Why a routine gave no result.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{chebyshev_t, Error};
/// assert!(matches!(
///     chebyshev_t(1, f64::NAN),
///     Err(Error::InvalidInput { name: "x", .. })
/// ));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its domain (for example a Laguerre
    /// `alpha <= -1`), or a slice holds a value that is not valid.
    InvalidInput {
        /// The name of the input (`"x"`, `"alpha"`, `"beta"`, `"lambda"`, `"weights"`, ...).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// An order, an index or a slice length is above [`MAX_ORDER`].
    OrderTooLarge {
        /// The name of the input (`"n"`, `"k"`, `"out"`, `"nodes"`, ...).
        name: &'static str,
        /// The value given.
        value: usize,
        /// The largest value accepted.
        max: usize,
    },
    /// The length of a slice does not agree with the length of another slice.
    LengthMismatch {
        /// The name of the slice with the wrong length.
        name: &'static str,
        /// The length that it must have.
        expected: usize,
        /// The length that it has.
        found: usize,
    },
    /// A slice has length 0.
    EmptySlice {
        /// The name of the slice.
        name: &'static str,
    },
    /// An iteration did not meet its stop rule within its iteration limit.
    NoConvergence {
        /// Which iteration.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::OrderTooLarge { name, value, max } => {
                write!(f, "{name} = {value} is above the limit {max}")
            }
            Self::LengthMismatch {
                name,
                expected,
                found,
            } => write!(
                f,
                "slice {name} has length {found}, it must have length {expected}"
            ),
            Self::EmptySlice { name } => write!(f, "slice {name} is empty"),
            Self::NoConvergence { reason } => write!(f, "no convergence: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// Checks that an order or index `n` is at most [`MAX_ORDER`].
pub(crate) fn check_order(name: &'static str, n: usize) -> Result<(), Error> {
    if n <= MAX_ORDER {
        Ok(())
    } else {
        Err(Error::OrderTooLarge {
            name,
            value: n,
            max: MAX_ORDER,
        })
    }
}

/// Checks that `v` is finite (not NaN, not infinite).
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite",
        })
    }
}

/// Checks that `v` is finite and greater than `bound`.
pub(crate) fn check_above<T: Float>(
    name: &'static str,
    v: T,
    bound: T,
    reason: &'static str,
) -> Result<(), Error> {
    if v.is_finite() && v > bound {
        Ok(())
    } else {
        Err(Error::InvalidInput { name, reason })
    }
}

/// Checks that a slice is not empty and that its length is at most [`MAX_ORDER`] + `extra`.
pub(crate) fn check_slice(name: &'static str, len: usize, extra: usize) -> Result<(), Error> {
    if len == 0 {
        return Err(Error::EmptySlice { name });
    }
    check_order(name, len - extra.min(len))
}

/// Checks that slice `name` has length `expected`.
// Used by the slice routines that the rows write (design point O3 of `PLAN.md`).
pub(crate) fn check_len(name: &'static str, found: usize, expected: usize) -> Result<(), Error> {
    if found == expected {
        Ok(())
    } else {
        Err(Error::LengthMismatch {
            name,
            expected,
            found,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, MAX_ORDER, check_above, check_finite, check_len, check_order, check_slice};

    #[test]
    fn checks() {
        assert_eq!(check_order("n", MAX_ORDER), Ok(()));
        assert!(matches!(
            check_order("n", MAX_ORDER + 1),
            Err(Error::OrderTooLarge { name: "n", .. })
        ));
        assert_eq!(check_finite("x", 0.5_f32), Ok(()));
        assert!(check_finite("x", f64::NAN).is_err());
        assert!(check_finite("x", f64::NEG_INFINITY).is_err());
        assert_eq!(check_above("alpha", -0.5_f64, -1.0, "r"), Ok(()));
        assert!(check_above("alpha", -1.0_f64, -1.0, "r").is_err());
        assert!(check_above("alpha", f32::NAN, -1.0, "r").is_err());
        assert_eq!(
            check_slice("out", 0, 1),
            Err(Error::EmptySlice { name: "out" })
        );
        assert_eq!(check_slice("out", MAX_ORDER + 1, 1), Ok(()));
        assert!(check_slice("nodes", MAX_ORDER + 1, 0).is_err());
        assert_eq!(
            check_len("weights", 3, 4),
            Err(Error::LengthMismatch {
                name: "weights",
                expected: 4,
                found: 3
            })
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std;
        use std::string::ToString;
        let e = Error::OrderTooLarge {
            name: "n",
            value: 9,
            max: 8,
        };
        assert_eq!(e.to_string(), "n = 9 is above the limit 8");
        assert_eq!(
            Error::EmptySlice { name: "out" }.to_string(),
            "slice out is empty"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
