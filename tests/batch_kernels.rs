//! Dispatch and lane boundaries preserve the scalar result bits.
mod common;
use p::batch::{batch_kernel, chebyshev_series_batch, eval_batch, legendre_series_batch};
use ricemath_orthopoly::{self as p, Family, Float};
#[test]
fn dispatch_matches_scalar_routines() {
    println!("{}", batch_kernel());
    assert!(matches!(
        batch_kernel(),
        "scalar" | "x86-64-v3 avx2" | "aarch64 neon"
    ));
    check::<f64>(&fixture_points::<f64>());
    check::<f32>(&fixture_points::<f32>());
}
/// The points of every non-error fixture lane that `tests/batch.rs` reads.
fn fixture_points<T: Float>() -> Vec<T> {
    let mut points = Vec::new();
    for base in ["eval", "series"] {
        let table = common::Table::read::<T>(base);
        let columns = table.index();
        let x = table.col("x");
        for row in &table.rows {
            if columns.get("error").is_none_or(|&i| row[i] == "-") {
                points.push(T::from_f64(common::num(&row[x])));
            }
        }
    }
    assert_ne!(points.len(), 0);
    points
}
fn bits<T: Float>(x: T) -> u64 {
    x.to_f64().to_bits()
}
fn check<T: Float>(xs: &[T]) {
    let mut out = vec![T::ZERO; xs.len()];
    for n in [0, 1, 2, 17, 100] {
        eval_batch(Family::Legendre, n, xs, &mut out).unwrap();
        for (&x, &y) in xs.iter().zip(&out) {
            assert_eq!(bits(y), bits(p::legendre_p(n, x).unwrap()));
        }
    }
    let coeffs = [T::ONE, -T::TWO, T::HALF, T::ONE];
    for (batch, scalar) in [chebyshev_series_batch::<T>, legendre_series_batch::<T>]
        .into_iter()
        .zip([p::chebyshev_series::<T>, p::legendre_series::<T>])
    {
        batch(&coeffs, xs, &mut out).unwrap();
        for (&x, &y) in xs.iter().zip(&out) {
            assert_eq!(bits(y), bits(scalar(&coeffs, x).unwrap()));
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
