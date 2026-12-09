//! The float trait of the crate: the operations that the routines need, for `f32` and `f64`.
//!
//! Design point O1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic (`sqrt`, `ln`, `exp`, `sin`, `cos`,
//! `hypot`, `ln_gamma`, `powf`) goes through the crate `libm`, so a routine gives the same bits
//! on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed: Sized {
        fn recurrence_step(
            abc: [Self; 3],
            xs: &[Self],
            state: (&mut [Self], &mut [Self]),
            done: &mut u64,
        );
        fn chebyshev_step(c: Self, xs: &[Self], b1: &mut [Self], b2: &mut [Self]);
        fn legendre_step(coeffs: [Self; 3], xs: &[Self], b1: &mut [Self], b2: &mut [Self]);
    }
    macro_rules! hooks {
        ($t:ty, $r:ident, $c:ident, $l:ident;) => {
            impl Sealed for $t {
                fn recurrence_step(
                    abc: [Self; 3],
                    xs: &[Self],
                    state: (&mut [Self], &mut [Self]),
                    done: &mut u64,
                ) {
                    let [a, b, c] = abc;
                    #[cfg(feature = "simd")]
                    crate::simd::$r(a, b, c, xs, state.0, state.1, done);
                    #[cfg(not(feature = "simd"))]
                    crate::batch::kernel::recurrence_step(a, b, c, xs, state.0, state.1, done);
                }
                fn chebyshev_step(c: Self, xs: &[Self], b1: &mut [Self], b2: &mut [Self]) {
                    #[cfg(feature = "simd")]
                    crate::simd::$c(c, xs, b1, b2);
                    #[cfg(not(feature = "simd"))]
                    crate::batch::kernel::chebyshev_step(c, xs, b1, b2);
                }
                fn legendre_step(coeffs: [Self; 3], xs: &[Self], b1: &mut [Self], b2: &mut [Self]) {
                    let [c, a, cn] = coeffs;
                    #[cfg(feature = "simd")]
                    crate::simd::$l(c, a, cn, xs, b1, b2);
                    #[cfg(not(feature = "simd"))]
                    crate::batch::kernel::legendre_step(c, a, cn, xs, b1, b2);
                }
            }
        };
    }
    hooks!(f64, recurrence_step_f64, chebyshev_step_f64, legendre_step_f64;);
    hooks!(f32, recurrence_step_f32, chebyshev_step_f32, legendre_step_f32;);
}

/// A binary floating-point type that the routines accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::Float;
/// fn twice<T: Float>(x: T) -> T {
///     x * T::TWO
/// }
/// assert_eq!(twice(1.5_f32), 3.0);
/// assert_eq!(twice(1.5_f64), 3.0);
/// ```
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 0.5.
    const HALF: Self;
    /// The value nearest to pi.
    const PI: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// Positive infinity.
    const INFINITY: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// The value nearest to `n` (exact for `n <= 2^24`, so for every order up to
    /// [`crate::MAX_ORDER`] and small multiples of it).
    #[must_use]
    fn from_usize(n: usize) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The value with the sign of `sign`.
    #[must_use]
    fn copysign(self, sign: Self) -> Self;
    /// The larger of two values (NaN is ignored).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// The smaller of two values (NaN is ignored).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `sqrt(self^2 + other^2)` without overflow in the squares (libm).
    #[must_use]
    fn hypot(self, other: Self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// `self` raised to the power `e` (libm).
    #[must_use]
    fn powf(self, e: Self) -> Self;
    /// The sine (libm).
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine (libm).
    #[must_use]
    fn cos(self) -> Self;
    /// The natural logarithm of `|Gamma(self)|` (libm).
    #[must_use]
    fn ln_gamma(self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
    /// True when the sign bit is set (also for -0.0 and a negative NaN).
    fn is_sign_negative(self) -> bool;
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $from_f64:expr, $pi:expr, $copysign:path, $sqrt:path, $hypot:path, $ln:path, $exp:path,
     $pow:path, $sin:path, $cos:path, $lgamma:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = $pi;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const INFINITY: Self = <$t>::INFINITY;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                ($from_f64)(v)
            }
            #[inline]
            #[expect(clippy::cast_precision_loss, reason = "The public conversion rounds arbitrary usize values to the nearest native float; validated orders are exact.")]
            fn from_usize(n: usize) -> Self {
                n as $t
            }
            #[inline]
            fn to_f64(self) -> f64 {
                f64::from(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn copysign(self, sign: Self) -> Self {
                $copysign(self, sign)
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self >= other || other.is_nan() {
                    self
                } else {
                    other
                }
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self <= other || other.is_nan() {
                    self
                } else {
                    other
                }
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn hypot(self, other: Self) -> Self {
                $hypot(self, other)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn powf(self, e: Self) -> Self {
                $pow(self, e)
            }
            #[inline]
            fn sin(self) -> Self {
                $sin(self)
            }
            #[inline]
            fn cos(self) -> Self {
                $cos(self)
            }
            #[inline]
            fn ln_gamma(self) -> Self {
                $lgamma(self)
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
            #[inline]
            fn is_sign_negative(self) -> bool {
                <$t>::is_sign_negative(self)
            }
        }
    };
}

impl_float!(
    f32,
    u32,
    |v: f64| {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "The public f64-to-f32 conversion intentionally uses native IEEE rounding, including overflow and underflow."
        )]
        let rounded = v as f32;
        rounded
    },
    core::f32::consts::PI,
    libm::copysignf,
    libm::sqrtf,
    libm::hypotf,
    libm::logf,
    libm::expf,
    libm::powf,
    libm::sinf,
    libm::cosf,
    libm::lgammaf
);
impl_float!(
    f64,
    u64,
    |v: f64| v,
    core::f64::consts::PI,
    libm::copysign,
    libm::sqrt,
    libm::hypot,
    libm::log,
    libm::exp,
    libm::pow,
    libm::sin,
    libm::cos,
    libm::lgamma
);

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64), 2.0);
        assert_eq!(Float::hypot(3.0_f32, 4.0), 5.0);
        assert_eq!(Float::powf(2.0_f32, 10.0), 1024.0);
        assert_eq!(Float::ln(1.0_f64), 0.0);
        assert_eq!(Float::exp(0.0_f32), 1.0);
        assert_eq!(Float::sin(0.0_f64), 0.0);
        assert_eq!(Float::cos(0.0_f32), 1.0);
        assert_eq!(Float::ln_gamma(1.0_f64), 0.0);
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::copysign(2.0_f32, -0.0), -2.0);
    }

    #[test]
    fn conversions_flags_and_order() {
        assert_eq!(<f32 as Float>::from_f64(0.1), 0.1_f32);
        assert_eq!(<f32 as Float>::from_usize(1 << 24), 16_777_216.0);
        assert_eq!(Float::to_f64(0.5_f32), 0.5);
        assert!(Float::is_nan(f64::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert!(Float::is_sign_negative(-0.0_f64));
        assert_eq!(Float::max(1.0_f64, f64::NAN), 1.0);
        assert_eq!(Float::min(f32::NAN, 2.0), 2.0);
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
    }
}
