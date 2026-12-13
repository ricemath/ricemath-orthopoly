//! Boundary tests for the batch evaluator and the kernel name.
use ricemath_orthopoly::{Family, batch::batch_kernel, batch::eval_batch};

#[test]
fn eval_batch_overflowing_lane_does_not_change_its_neighbours() {
    // Given one lane that overflows and exact lanes, when evaluating, then each lane is right.
    let xs = [0.5_f64, 1.0e10, -0.5, -1.0e10];
    let mut out = [0.0; 4];
    eval_batch(Family::Legendre, 301, &xs, &mut out).unwrap();
    assert_eq!(out[1], f64::INFINITY);
    assert_eq!(out[3], f64::NEG_INFINITY);
    assert_eq!(out[0].to_bits(), (-out[2]).to_bits());
    let mut small = [0.0; 4];
    eval_batch(Family::Legendre, 2, &xs[..1].repeat(4), &mut small).unwrap();
    assert_eq!(small, [-0.125; 4]);
}

#[test]
fn batch_kernel_is_a_known_name() {
    // Given the build, when asking the kernel, then the name is non-empty and known.
    let name = batch_kernel();
    assert!(matches!(name, "scalar" | "x86-64-v3 avx2" | "aarch64 neon"));
    #[cfg(not(feature = "simd"))]
    assert_eq!(name, "scalar");
}
