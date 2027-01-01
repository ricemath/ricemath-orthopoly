//! Checked scalar conversion for generated C number forms.
use ricemath_orthopoly::{Error, ExactNumber};

/// A signed ratio passed by value at the C boundary.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmRatio {
    /// Numerator.
    pub num: i64,
    /// Nonzero denominator.
    pub den: i64,
}

fn invalid(name: &'static str) -> Error {
    Error::InvalidInput {
        name,
        reason: "zero denominator or integer not representable exactly as double",
    }
}

pub(super) fn integer_real(value: i64, name: &'static str) -> Result<f64, Error> {
    value.to_f64().ok_or(invalid(name))
}

pub(super) fn ratio_real(value: RmRatio, name: &'static str) -> Result<f64, Error> {
    let num = i128::from(value.num);
    let den = i128::from(value.den);
    if den == 0 {
        return Err(invalid(name));
    }
    if num % den == 0 {
        let size = (num / den).unsigned_abs();
        if 128 - size.leading_zeros() > 53 + size.trailing_zeros() {
            return Err(invalid(name));
        }
    }
    (value.num, value.den).to_f64().ok_or(invalid(name))
}
