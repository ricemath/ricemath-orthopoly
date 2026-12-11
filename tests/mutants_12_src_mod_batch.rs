//! Tests for the dispatch flags behind `batch_kernel` (the `simd` feature builds them).
use ricemath_orthopoly::{Family, batch::batch_kernel, batch::eval_batch};

#[test]
fn batch_kernel_name_matches_the_machine() {
    // Given the build and the machine, when asking the kernel name, then it is the expected one.
    let name = batch_kernel();
    #[cfg(not(feature = "simd"))]
    assert_eq!(name, "scalar");
    #[cfg(feature = "simd")]
    {
        let scalar = std::env::var("RICEMATH_ORTHOPOLY_BATCH_KERNEL").as_deref() == Ok("scalar");
        #[cfg(target_arch = "x86_64")]
        let avx2 = !scalar
            && std::is_x86_feature_detected!("avx2")
            && std::is_x86_feature_detected!("fma");
        #[cfg(not(target_arch = "x86_64"))]
        let avx2 = false;
        let neon = cfg!(all(target_arch = "aarch64", target_feature = "neon")) && !scalar;
        let want = if neon {
            "aarch64 neon"
        } else if avx2 {
            "x86-64-v3 avx2"
        } else {
            "scalar"
        };
        assert_eq!(name, want);
    }
}

#[test]
fn eval_batch_legendre_exact_values_across_lanes() {
    // Given exact Legendre values, when evaluating a batch, then the bits match exact maths.
    let xs = [-1.0_f64, -0.5, 0.0, 0.5, 1.0];
    let mut out = [9.0; 5];
    eval_batch(Family::Legendre, 2, &xs, &mut out).unwrap();
    // P2(x) = (3x^2 - 1) / 2 is exact at these dyadic points.
    assert_eq!(out, [1.0, -0.125, -0.5, -0.125, 1.0]);
}
