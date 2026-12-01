//! Dispatch and lane boundaries preserve the scalar result bits.
#[path = "batch.rs"]
mod reference;
use p::batch::{batch_kernel, chebyshev_series_batch, eval_batch, legendre_series_batch};
use ricemath_orthopoly::{self as p, Family, Float};

#[test]
fn dispatch_matches_scalar_routines() {
    let mut expected = "scalar";
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    if std::env::var("RICEMATH_ORTHOPOLY_BATCH_KERNEL").as_deref() != Ok("scalar")
        && std::is_x86_feature_detected!("avx2")
        && std::is_x86_feature_detected!("fma")
    {
        expected = "x86-64-v3 avx2";
    }
    #[cfg(all(target_arch = "x86_64", not(feature = "std"), target_feature = "avx2"))]
    {
        expected = "x86-64-v3 avx2";
    }
    println!("{}", batch_kernel());
    assert_eq!(batch_kernel(), expected);
    check::<f64>(&[0.0, -0.5, 0.5, 1.0]);
    check::<f32>(&[0.0, -0.5, 0.5, 1.0]);
}
fn check<T: Float>(xs: &[T]) {
    let mut out = vec![T::ZERO; xs.len()];
    for n in [0, 1, 2, 17, 100] {
        eval_batch(Family::Legendre, n, xs, &mut out).unwrap();
        for (&x, &y) in xs.iter().zip(&out) {
            assert_eq!(
                y.to_f64().to_bits(),
                p::legendre_p(n, x).unwrap().to_f64().to_bits()
            );
        }
    }
    let coeffs = [T::ONE, -T::TWO, T::HALF, T::ONE];
    for (batch, scalar) in [chebyshev_series_batch::<T>, legendre_series_batch::<T>]
        .into_iter()
        .zip([p::chebyshev_series::<T>, p::legendre_series::<T>])
    {
        batch(&coeffs, xs, &mut out).unwrap();
        for (&x, &y) in xs.iter().zip(&out) {
            assert_eq!(
                y.to_f64().to_bits(),
                scalar(&coeffs, x).unwrap().to_f64().to_bits()
            );
        }
    }
}
#[test]
fn odd_lane_counts() {
    for n in 1..=17 {
        check::<f64>(&vec![0.25; n]);
        check::<f32>(&vec![0.25; n]);
    }
}
#[test]
fn special_values() {
    macro_rules! check_type {
        ($t:ty) => {
            let one: $t = 1.0;
            check::<$t>(&[
                -0.0,
                <$t>::from_bits(1),
                -<$t>::from_bits(1),
                <$t>::MAX,
                -<$t>::MAX,
                <$t>::from_bits(one.to_bits() - 1),
                <$t>::from_bits(one.to_bits() + 1),
                -<$t>::from_bits(one.to_bits() - 1),
                -<$t>::from_bits(one.to_bits() + 1),
                2.0,
                100.0,
                1.0e10,
            ]);
        };
    }
    check_type!(f64);
    check_type!(f32);
}
