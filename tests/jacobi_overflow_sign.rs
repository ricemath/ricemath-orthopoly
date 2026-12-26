//! Overflow sign of the recurrence (design point O5 of PLAN.md).
//!
//! With alpha = beta = 1e200 the Jacobi coefficient `B_1` is inf - inf = NaN, so order 2
//! overflows at the step that uses it. The documented answer is a signed infinity whose
//! sign does not come from the sign bit of a NaN; on every platform the answer is the same.

use ricemath_orthopoly::{jacobi_p_all, jacobi_p_with_derivative};

#[test]
fn jacobi_p_with_derivative_overflow_sign_is_documented_and_platform_free() {
    // Order 1 is finite (0.5e200); order 2 overflows. The true sign is positive.
    let (p, d) = jacobi_p_with_derivative(2, 1e200_f64, 1e200_f64, 0.5).unwrap();
    assert_eq!(p, f64::INFINITY);
    assert_eq!(d, f64::INFINITY);
    assert_eq!(p.to_bits(), 0x7ff0_0000_0000_0000);
}

#[test]
fn jacobi_p_all_overflow_sign_is_documented_and_platform_free() {
    let mut out = [0.0_f64; 3];
    jacobi_p_all(1e200_f64, 1e200_f64, 0.5, &mut out).unwrap();
    assert_eq!(out[1].to_bits(), (0.5e200_f64).to_bits());
    assert_eq!(out[2].to_bits(), 0x7ff0_0000_0000_0000);
}

#[test]
fn jacobi_p_all_f32_overflow_sign_is_documented_and_platform_free() {
    let mut out = [0.0_f32; 3];
    jacobi_p_all(1e30_f32, 1e30_f32, 0.5, &mut out).unwrap();
    assert_eq!(out[2].to_bits(), 0x7f80_0000);
}
