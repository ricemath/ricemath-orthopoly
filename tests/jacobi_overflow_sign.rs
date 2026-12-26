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

/// Every other family that fills through `recur::fill` gives, in its `_all` routine, the same
/// signed infinity as its single-order routine at the first order that overflows.
#[test]
fn every_fill_family_matches_its_single_order_overflow() {
    use ricemath_orthopoly::chebyshev::{chebyshev_t, chebyshev_t_all};
    use ricemath_orthopoly::hermite::{hermite_h, hermite_h_all, hermite_he, hermite_he_all};
    use ricemath_orthopoly::laguerre::{laguerre_l, laguerre_l_all};
    use ricemath_orthopoly::legendre::{legendre_p, legendre_p_all};

    // Each case: (order, value of the last slot from `_all`, value from the single-order routine).
    let n = 1000;
    let mut t = vec![0.0_f64; n + 1];
    chebyshev_t_all(3.0_f64, &mut t).unwrap();
    assert!(t[n].is_infinite());
    assert_eq!(t[n].to_bits(), chebyshev_t(n, 3.0_f64).unwrap().to_bits());

    let mut h = vec![0.0_f64; n + 1];
    hermite_h_all(-3.0_f64, &mut h).unwrap();
    assert!(h[n].is_infinite());
    assert_eq!(h[n].to_bits(), hermite_h(n, -3.0_f64).unwrap().to_bits());

    let mut he = vec![0.0_f64; n + 1];
    hermite_he_all(3.0_f64, &mut he).unwrap();
    assert!(he[n].is_infinite());
    assert_eq!(he[n].to_bits(), hermite_he(n, 3.0_f64).unwrap().to_bits());

    let mut l = vec![0.0_f64; n + 1];
    laguerre_l_all(-300.0_f64, &mut l).unwrap();
    assert!(l[n].is_infinite());
    assert_eq!(l[n].to_bits(), laguerre_l(n, -300.0_f64).unwrap().to_bits());

    let mut p = vec![0.0_f64; n + 1];
    legendre_p_all(3.0_f64, &mut p).unwrap();
    assert!(p[n].is_infinite());
    assert_eq!(p[n].to_bits(), legendre_p(n, 3.0_f64).unwrap().to_bits());
}
