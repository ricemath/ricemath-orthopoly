//! The forward three-term recurrence of DLMF 18.9.1 (read 2026-11-29), shared by every family.
//!
//! `p_0 = 1`, `p_{k+1} = (A_k x + B_k) p_k - C_k p_{k-1}`; the derivative follows from the same
//! recurrence differentiated: `p'_{k+1} = A_k p_k + (A_k x + B_k) p'_k - C_k p'_{k-1}`. A family
//! gives its coefficients as a closure `k -> (A_k, B_k, C_k)` (`C_0` is not used).
//!
//! Overflow (design point O5 of `PLAN.md`): when a term is no longer finite, the routine stops
//! and returns an infinity. Its sign is the sign of the last finite term times the signs of
//! `A_j x + B_j` for the steps that are left. This is the sign of the true value when `x` is
//! outside the interval that holds the zeros, the only place where the fixtures ask for an
//! infinity. The input checks are done by the caller; these helpers do not fail.

use crate::float::Float;

/// The sign rule of an overflow at step `k` (term `p_k` is the last finite one).
///
/// The sign is taken from the last finite term and from each factor `A_j x + B_j` that is
/// ordered (`< 0`). A NaN factor (for example `inf - inf` in a coefficient) has no sign, so it
/// is never tested with `is_sign_negative`, whose result for a NaN differs between platforms.
/// Such a factor flips no sign, and the answer is the same on every platform.
fn infinity<T: Float, F: Fn(usize) -> (T, T, T)>(last: T, k: usize, n: usize, x: T, coef: &F) -> T {
    let mut negative = last.is_sign_negative();
    for j in k..n {
        let (a, b, _) = coef(j);
        if a * x + b < T::ZERO {
            negative = !negative;
        }
    }
    if negative { -T::INFINITY } else { T::INFINITY }
}

/// `p_n(x)`.
pub(crate) fn value<T: Float, F: Fn(usize) -> (T, T, T)>(n: usize, x: T, coef: F) -> T {
    let (mut p0, mut p1) = (T::ZERO, T::ONE);
    for k in 0..n {
        let (a, b, c) = coef(k);
        let p2 = (a * x + b) * p1 - c * p0;
        if !p2.is_finite() {
            return infinity(p1, k, n, x, &coef);
        }
        p0 = p1;
        p1 = p2;
    }
    p1
}

/// `(p_n(x), p_n'(x))`.
pub(crate) fn value_and_derivative<T: Float, F: Fn(usize) -> (T, T, T)>(
    n: usize,
    x: T,
    coef: F,
) -> (T, T) {
    let (mut p0, mut p1) = (T::ZERO, T::ONE);
    let (mut d0, mut d1) = (T::ZERO, T::ZERO);
    for k in 0..n {
        let (a, b, c) = coef(k);
        let g = a * x + b;
        let p2 = g * p1 - c * p0;
        let d2 = a * p1 + g * d1 - c * d0;
        if !(p2.is_finite() && d2.is_finite()) {
            let d = infinity(if d1 == T::ZERO { p1 } else { d1 }, k, n, x, &coef);
            let p = if p2.is_finite() {
                // Only the derivative overflowed: finish the value alone.
                let (mut q0, mut q1) = (p1, p2);
                let mut out = q1;
                for j in k + 1..n {
                    let (a, b, c) = coef(j);
                    let q2 = (a * x + b) * q1 - c * q0;
                    if !q2.is_finite() {
                        out = infinity(q1, j, n, x, &coef);
                        break;
                    }
                    q0 = q1;
                    q1 = q2;
                    out = q1;
                }
                out
            } else {
                infinity(p1, k, n, x, &coef)
            };
            return (p, d);
        }
        p0 = p1;
        p1 = p2;
        d0 = d1;
        d1 = d2;
    }
    (p1, d1)
}

/// `out[k] = p_k(x)` for `k < out.len()`.
pub(crate) fn fill<T: Float, F: Fn(usize) -> (T, T, T)>(x: T, out: &mut [T], coef: F) {
    let Some((first, rest)) = out.split_first_mut() else {
        return;
    };
    *first = T::ONE;
    let (mut p0, mut p1) = (T::ZERO, T::ONE);
    let mut slots = rest.iter_mut().enumerate();
    while let Some((k, slot)) = slots.next() {
        let (a, b, c) = coef(k);
        let p2 = (a * x + b) * p1 - c * p0;
        if !p2.is_finite() {
            *slot = infinity(p1, k, k + 1, x, &coef);
            for (j, slot) in slots {
                *slot = infinity(p1, k, j + 1, x, &coef);
            }
            return;
        }
        *slot = p2;
        p0 = p1;
        p1 = p2;
    }
}

#[cfg(test)]
mod tests {
    use super::{fill, value, value_and_derivative};

    /// Chebyshev T: `A_0` = 1, else `A_k` = 2; B = 0; C = 1.
    fn cheb(k: usize) -> (f64, f64, f64) {
        (if k == 0 { 1.0 } else { 2.0 }, 0.0, 1.0)
    }

    #[test]
    fn small_orders() {
        assert_eq!(value(0, 0.3, cheb), 1.0);
        assert_eq!(value(2, 0.5, cheb), -0.5);
        assert_eq!(value_and_derivative(3, 1.0, cheb), (1.0, 9.0));
        let mut out = [0.0; 4];
        fill(0.5, &mut out, cheb);
        assert_eq!(out, [1.0, 0.5, -0.5, -1.0]);
    }

    #[test]
    fn overflow_gives_signed_infinity() {
        assert_eq!(value(2000, 3.0, cheb), f64::INFINITY);
        assert_eq!(value(2001, -3.0, cheb), f64::NEG_INFINITY);
        assert_eq!(value(2000, -3.0, cheb), f64::INFINITY);
        let (p, d) = value_and_derivative(2001, -3.0, cheb);
        assert_eq!((p, d), (f64::NEG_INFINITY, f64::INFINITY));
        let mut out = [0.0_f32; 300];
        fill(-3.0, &mut out, |k| {
            (if k == 0 { 1.0 } else { 2.0 }, 0.0, 1.0)
        });
        assert_eq!(out[299], f32::NEG_INFINITY);
        assert_eq!(out[298], f32::INFINITY);
    }

    #[test]
    fn overflow_sign_uses_both_terms_of_each_step() {
        // p_2 overflows at step 1; one step is left, with A x + B = +-1e200.
        assert_eq!(value(2, 0.0, |_| (0.0, 1e200, 0.0)), f64::INFINITY);
        // The last finite term is -1e200 and the one step left has a negative factor.
        assert_eq!(value(2, 0.0, |_| (0.0, -1e200, 0.0)), f64::INFINITY);
        assert_eq!(value(2, 1.0, |_| (1.0, -1e200, 0.0)), f64::INFINITY);
    }

    #[test]
    fn derivative_overflow_still_finishes_value() {
        // p_k = k + 1 at x = 0; the derivative overflows at step 1, the value stays finite.
        let coef = |_: usize| (1e308, 2.0, 1.0);
        let (p, d) = value_and_derivative(5, 0.0, coef);
        assert_eq!(p, 6.0);
        assert_eq!(p, value(5, 0.0, coef));
        assert_eq!(d, f64::INFINITY);
    }

    #[test]
    fn fill_keeps_last_finite_term_before_overflow() {
        let mut out = [0.0_f32; 120];
        let mut reference = [0.0_f64; 120];
        fill(3.0_f32, &mut out, |k| {
            (if k == 0 { 1.0 } else { 2.0 }, 0.0, 1.0)
        });
        fill(3.0_f64, &mut reference, |k| {
            (if k == 0 { 1.0 } else { 2.0 }, 0.0, 1.0)
        });
        for k in 0..120 {
            if reference[k] < 3.0e38 {
                assert!(out[k].is_finite(), "k={k}");
            } else if reference[k] > 3.5e38 {
                assert_eq!(out[k], f32::INFINITY, "k={k}");
            }
        }
    }

    #[test]
    fn overflow_tail_sign_counts_every_later_coefficient() {
        // Given A_k = +2 for even k and -2 for odd k (B = C = 0) at x = 3, p_n has the sign
        // (-1)^(count of odd k < n); after the f32 values overflow, each later slot keeps that sign.
        let mut out = [0.0_f32; 80];
        fill(3.0, &mut out, |k| {
            (if k % 2 == 0 { 2.0 } else { -2.0 }, 0.0, 0.0)
        });
        let mut overflowed = 0;
        for (n, &got) in out.iter().enumerate() {
            let negative = (n / 2) % 2 == 1;
            assert_eq!(got.is_sign_negative(), negative, "n={n}");
            if got.is_infinite() {
                overflowed += 1;
            }
        }
        assert!(overflowed > 20, "overflowed={overflowed}");
    }
}
