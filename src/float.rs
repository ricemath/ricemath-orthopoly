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
    num_core::measured::MeasuredFloat
    + Copy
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
    /// Use it to bring a constant into a routine that accepts either number type.
    ///
    /// # How it fits
    ///
    /// Use [`Self::from_usize`] for an order or index. [`Self::to_f64`] converts in the other direction.
    ///
    /// [Background reading](https://en.wikipedia.org/wiki/Floating-point_arithmetic) explains the term.
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// The value nearest to `n` (exact for `n <= 2^24`, so for every order up to
    /// [`crate::MAX_ORDER`] and small multiples of it).
    /// Use it to convert an order or index into the number type used by a calculation.
    ///
    /// # How it fits
    ///
    /// Use [`Self::from_f64`] for floating-point constants. [`Self::to_f64`] exposes the converted value as `f64`.
    ///
    /// [Background reading](https://en.wikipedia.org/wiki/Floating-point_arithmetic) explains the term.
    #[must_use]
    fn from_usize(n: usize) -> Self;
    /// The value as `f64` (exact).
    /// Use it to inspect a generic result as a double-precision number.
    ///
    /// # How it fits
    ///
    /// Use [`Self::from_f64`] to convert back to the chosen type. [`Self::from_usize`] converts an integer index.
    ///
    /// [Background reading](https://en.wikipedia.org/wiki/Double-precision_floating-point_format) explains the term.
    fn to_f64(self) -> f64;
    /// The absolute value.
    /// Use it to measure size without the sign.
    ///
    /// # How it fits
    ///
    /// Use [`Self::copysign`] to attach a sign to a magnitude. [`Self::is_sign_negative`] inspects the sign bit.
    ///
    /// [Background reading](https://en.wikipedia.org/wiki/Absolute_value) explains the term.
    #[must_use]
    fn abs(self) -> Self;
    /// The value with the sign of `sign`.
    /// Use it to give a magnitude the sign of another value.
    ///
    /// # How it fits
    ///
    /// Use [`Self::abs`] to remove the sign. [`Self::is_sign_negative`] tests the sign bit, including signed zero.
    ///
    /// [Background reading](https://en.wikipedia.org/wiki/Sign_bit) explains the term.
    #[must_use]
    fn copysign(self, sign: Self) -> Self;
    /// The larger of two values (NaN is ignored).
    /// Use it to select an upper scale from two computed values.
    ///
    /// # How it fits
    ///
    /// Use [`Self::min`] to select the smaller value. [`Self::is_nan`] checks for the NaN that this comparison ignores.
    ///
    /// [Background reading](https://en.wikipedia.org/wiki/NaN) explains the term.
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// The smaller of two values (NaN is ignored).
    /// Use it to select a lower scale from two computed values.
    ///
    /// # How it fits
    ///
    /// Use [`Self::max`] to select the larger value. [`Self::is_nan`] checks for the NaN that this comparison ignores.
    ///
    /// [Background reading](https://en.wikipedia.org/wiki/NaN) explains the term.
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The square root (libm).
    /// Use it to recover a length from its square.
    ///
    /// # How it fits
    ///
    /// Use [`Self::hypot`] for the length of a pair without forming the squares directly. [`Self::powf`] handles other powers.
    ///
    /// [Background reading](https://en.wikipedia.org/wiki/Square_root) explains the term.
    #[must_use]
    fn sqrt(self) -> Self;
    /// `sqrt(self^2 + other^2)` without overflow in the squares (libm).
    /// Use it to find the length of a pair when squaring directly could overflow.
    ///
    /// # How it fits
    ///
    /// Use [`Self::sqrt`] when the squared size is already available. [`Self::abs`] gives the size of one value.
    ///
    /// [Background reading](https://en.wikipedia.org/wiki/Hypot) explains the term.
    #[must_use]
    fn hypot(self, other: Self) -> Self;
    /// The natural logarithm (libm).
    /// Use it to work with the logarithm of a positive scale.
    ///
    /// # How it fits
    ///
    /// Use [`Self::exp`] to return from a natural logarithm to a scale. [`Self::ln_gamma`] computes the log magnitude of the gamma function.
    ///
    /// [Background reading](https://en.wikipedia.org/wiki/Natural_logarithm) explains the term.
    #[must_use]
    fn ln(self) -> Self;
    /// `e` raised to the power `self` (libm).
    /// Use it to turn a natural logarithm back into a scale.
    ///
    /// # How it fits
    ///
    /// Use [`Self::ln`] to take the natural logarithm. [`Self::powf`] raises an arbitrary base to a power.
    ///
    /// [Background reading](https://en.wikipedia.org/wiki/Exponential_function) explains the term.
    #[must_use]
    fn exp(self) -> Self;
    /// `self` raised to the power `e` (libm).
    /// Use it when a power has a floating-point exponent.
    ///
    /// # How it fits
    ///
    /// Use [`Self::exp`] for powers of the constant e. [`Self::sqrt`] computes the square root.
    ///
    /// [Background reading](https://en.wikipedia.org/wiki/Exponentiation) explains the term.
    #[must_use]
    fn powf(self, e: Self) -> Self;
    /// The sine (libm).
    /// Use it for the sine of an angle in radians.
    ///
    /// # How it fits
    ///
    /// Use [`Self::cos`] for the companion cosine. Both use the same angle unit.
    ///
    /// [Background reading](https://en.wikipedia.org/wiki/Trigonometric_functions) explains the term.
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine (libm).
    /// Use it for the cosine of an angle in radians.
    ///
    /// # How it fits
    ///
    /// Use [`Self::sin`] for the companion sine. Both use the same angle unit.
    ///
    /// [Background reading](https://en.wikipedia.org/wiki/Trigonometric_functions) explains the term.
    #[must_use]
    fn cos(self) -> Self;
    /// The natural logarithm of `|Gamma(self)|` (libm).
    /// Use it when a gamma factor is too large to form before taking its logarithm.
    ///
    /// # How it fits
    ///
    /// Use [`Self::exp`] to turn a log magnitude into a magnitude. [`Self::ln`] handles an ordinary positive value.
    ///
    /// [Background reading](https://en.wikipedia.org/wiki/Gamma_function) explains the term.
    #[must_use]
    fn ln_gamma(self) -> Self;
    /// True for NaN.
    /// Use it to detect a missing numerical result before comparing values.
    ///
    /// # How it fits
    ///
    /// Use [`Self::is_finite`] to reject both NaN and infinity. [`Self::is_sign_negative`] tests the sign bit instead.
    ///
    /// [Background reading](https://en.wikipedia.org/wiki/NaN) explains the term.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    /// Use it to check that an input or result is a finite number.
    ///
    /// # How it fits
    ///
    /// Use [`Self::is_nan`] to test only for NaN. [`Self::abs`] measures a value after a finite-input check.
    ///
    /// [Background reading](https://en.wikipedia.org/wiki/Floating-point_arithmetic) explains the term.
    fn is_finite(self) -> bool;
    /// True when the sign bit is set (also for -0.0 and a negative NaN).
    /// Use it when the sign of zero or NaN matters.
    ///
    /// # How it fits
    ///
    /// Use [`Self::copysign`] to transfer the sign to another value. [`Self::abs`] removes the sign.
    ///
    /// [Background reading](https://en.wikipedia.org/wiki/Signed_zero) explains the term.
    fn is_sign_negative(self) -> bool;
}

/// The high and the low 32 bits of `x`.
const fn halves(x: u64) -> (u32, u32) {
    let [a, b, c, d, e, f, g, h] = x.to_be_bytes();
    (
        u32::from_be_bytes([a, b, c, d]),
        u32::from_be_bytes([e, f, g, h]),
    )
}

/// The `f64` nearest to `n` (ties to even).
fn widen_u64(n: u64) -> f64 {
    let (high, low) = halves(n);
    // The product and both conversions are exact, so only the sum rounds.
    f64::from(high) * 4_294_967_296.0 + f64::from(low)
}

/// The `f32` nearest to `n` (ties to even).
fn narrow_u64(n: u64) -> f32 {
    // Above 53 bits, `n` goes to `f64` with "round to odd": the low 11 bits become one sticky bit.
    // The value is then exact in `f64`, and the step to `f32` is the only rounding.
    let exact = if n >> f64::MANTISSA_DIGITS == 0 {
        n
    } else {
        (n & !0x7FF) | (u64::from(n & 0x7FF != 0) << 11)
    };
    narrow(widen_u64(exact))
}

/// The `f32` nearest to `v` (ties to even), with IEEE 754 overflow and underflow.
///
/// A NaN keeps its sign and the high bits of its payload, and is quiet.
fn narrow(v: f64) -> f32 {
    /// The bits of `f64` infinity.
    const INFINITY: u64 = 0x7FF0_0000_0000_0000;
    /// The biased `f64` exponent of the smallest normal `f32`, `2^-126`.
    const MIN_NORMAL: u64 = 1023 - 126;
    /// The biased `f64` exponent of `2^128`, the first power of two above every finite `f32`.
    const OVERFLOW: u64 = 1023 + 128;

    let bits = v.to_bits();
    let sign = halves(bits).0 & 0x8000_0000;
    let magnitude = bits & !(1 << 63);
    let fraction = magnitude & ((1 << 52) - 1);
    let exponent = magnitude >> 52;
    if magnitude > INFINITY {
        let payload = halves(fraction >> 29).1;
        return f32::from_bits(sign | 0x7FC0_0000 | payload);
    }
    if exponent >= OVERFLOW {
        return f32::from_bits(sign | f32::INFINITY.to_bits());
    }
    let significand = fraction | (u64::from(exponent != 0) << 52);
    // Below `MIN_NORMAL` the result is subnormal and loses one more bit per exponent step.
    // From 34 extra bits on, every value rounds to zero.
    let floor = exponent.max(MIN_NORMAL);
    let shift = 29 + (floor - exponent).min(34);
    let kept = significand >> shift;
    let rest = significand & ((1 << shift) - 1);
    let half = 1 << (shift - 1);
    let up = rest > half || (rest == half && kept & 1 == 1);
    // The hidden bit of `kept` adds one to the exponent field, and so does a carry from rounding.
    let encoded = ((floor - MIN_NORMAL) << 23) + kept + u64::from(up);
    f32::from_bits(sign | halves(encoded).1)
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $from_f64:expr, $from_u64:expr, $pi:expr, $copysign:path, $sqrt:path, $hypot:path, $ln:path, $exp:path,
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
            fn from_usize(n: usize) -> Self {
                // No supported target has a `usize` wider than 64 bits.
                ($from_u64)(u64::try_from(n).unwrap_or(u64::MAX))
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
    narrow,
    narrow_u64,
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
    widen_u64,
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

    /// Each pair of adjacent `f32` values gives its midpoint, so the expected result of the
    /// conversion is known on the midpoint and on both sides of it.
    #[test]
    fn from_f64_rounds_to_nearest_even() {
        let edges = [0, 1, 0x007F_FFFF, 0x0080_0000, 0x3F7F_FFFF, 0x7F7F_FFFE];
        for low in (0..0x7F7F_FFFF).step_by(65_521).chain(edges) {
            let (a, b) = (f32::from_bits(low), f32::from_bits(low + 1));
            let middle = f64::midpoint(f64::from(a), f64::from(b));
            let even = if low & 1 == 0 { a } else { b };
            let below = f64::from_bits(middle.to_bits() - 1);
            let above = f64::from_bits(middle.to_bits() + 1);
            for (v, want) in [(f64::from(a), a), (below, a), (middle, even), (above, b)] {
                assert_eq!(<f32 as Float>::from_f64(v).to_bits(), want.to_bits());
                assert_eq!(<f32 as Float>::from_f64(-v).to_bits(), (-want).to_bits());
            }
        }
    }

    #[test]
    fn from_f64_special_values() {
        let narrow = <f32 as Float>::from_f64;
        // Half a unit above `f32::MAX` is the first value that goes to infinity.
        let limit = f64::from(f32::MAX) + f64::from_bits((1023 + 103) << 52);
        assert_eq!(narrow(f64::from_bits(limit.to_bits() - 1)), f32::MAX);
        assert_eq!(narrow(limit), f32::INFINITY);
        assert_eq!(narrow(-f64::MAX), f32::NEG_INFINITY);
        assert_eq!(narrow(f64::INFINITY), f32::INFINITY);
        assert_eq!(narrow(f64::MIN_POSITIVE).to_bits(), 0);
        assert_eq!(narrow(-f64::from_bits(1)).to_bits(), (-0.0_f32).to_bits());
        assert!(narrow(f64::NAN).is_nan());
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn from_usize_rounds_once() {
        assert_eq!(<f32 as Float>::from_usize((1 << 24) + 1), 16_777_216.0);
        assert_eq!(<f32 as Float>::from_usize((1 << 24) + 3), 16_777_220.0);
        assert_eq!(
            <f64 as Float>::from_usize((1 << 53) + 1),
            9_007_199_254_740_992.0
        );
        assert_eq!(
            <f64 as Float>::from_usize((1 << 53) + 3),
            9_007_199_254_740_996.0
        );
        // The result is 2^60 + 2^37. A step through a rounded `f64` would lose the last bit of `n`
        // and then round down.
        let n = (1 << 60) + (1 << 36) + 1;
        assert_eq!(
            <f32 as Float>::from_usize(n),
            f32::from_bits((187 << 23) | 1)
        );
        assert_eq!(
            <f32 as Float>::from_usize(usize::MAX),
            f32::from_bits(191 << 23)
        );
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
