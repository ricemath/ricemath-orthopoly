//! Batch lanes preserve scalar bits and validate inputs before writing.
mod common;
use ricemath_orthopoly::batch::{
    BatchError, batch_kernel, chebyshev_series_batch, eval_batch, legendre_series_batch,
};
use ricemath_orthopoly::{self as p, Family, Float, MAX_ORDER};
use std::collections::BTreeMap;

fn scalar<T: Float>(f: Family<T>, n: usize, x: T) -> Result<T, p::Error> {
    match f {
        Family::Legendre => p::legendre_p(n, x),
        Family::ChebyshevT => p::chebyshev_t(n, x),
        Family::ChebyshevU => p::chebyshev_u(n, x),
        Family::HermiteH => p::hermite_h(n, x),
        Family::HermiteHe => p::hermite_he(n, x),
        Family::Laguerre { alpha } => p::gen_laguerre_l(n, alpha, x),
        Family::Gegenbauer { lambda } => p::gegenbauer_c(n, lambda, x),
        Family::Jacobi { alpha, beta } => p::jacobi_p(n, alpha, beta, x),
        _ => panic!("unknown family"),
    }
}
fn fixtures<T: Float>(base: &str) {
    let t = common::Table::read::<T>(base);
    let c = t.index();
    let keys = if base == "eval" {
        &["function", "n", "a", "b"][..]
    } else {
        &["function", "coeffs"][..]
    };
    let mut groups = BTreeMap::<Vec<String>, Vec<T>>::new();
    for r in &t.rows {
        if c.get("error").is_some_and(|&i| r[i] != "-") {
            continue;
        }
        let key = keys.iter().map(|s| r[c[*s]].clone()).collect();
        groups
            .entry(key)
            .or_default()
            .push(T::from_f64(common::num(&r[c["x"]])));
    }
    for (key, xs) in groups {
        let mut out = vec![T::ZERO; xs.len()];
        if base == "eval" {
            let name = key[0]
                .trim_start_matches("gen_")
                .trim_end_matches("_l")
                .trim_end_matches("_p")
                .trim_end_matches("_c");
            let a = common::opt(&key[2]).unwrap_or(0.0);
            let b = common::opt(&key[3]).unwrap_or(0.0);
            let f = common::family(name, a, b);
            let n = key[1].parse().unwrap();
            eval_batch(f, n, &xs, &mut out).unwrap();
            for (&x, y) in xs.iter().zip(out) {
                let scalar = scalar(f, n, x).unwrap();
                assert_eq!(y.to_f64().to_bits(), scalar.to_f64().to_bits());
            }
        } else {
            let coeffs: Vec<T> = key[1]
                .split(',')
                .map(|s| T::from_f64(common::num(s)))
                .collect();
            let i = usize::from(key[0] != "chebyshev_series");
            let batch = [chebyshev_series_batch::<T>, legendre_series_batch::<T>][i];
            let scalar = [p::chebyshev_series::<T>, p::legendre_series::<T>][i];
            batch(&coeffs, &xs, &mut out).unwrap();
            for (&x, y) in xs.iter().zip(out) {
                let expected = scalar(&coeffs, x).unwrap().to_f64().to_bits();
                assert_eq!(y.to_f64().to_bits(), expected);
            }
        }
    }
}
#[test]
fn fixture_lanes_equal_scalar_f64() {
    fixtures::<f64>("eval");
}
#[test]
fn fixture_lanes_equal_scalar_f32() {
    fixtures::<f32>("eval");
}
#[test]
fn series_lanes_equal_scalar() {
    fixtures::<f64>("series");
    fixtures::<f32>("series");
}
#[test]
fn chunk_edges() {
    for len in [0, 1, 63, 64, 65, 200] {
        let xs: Vec<f64> = (0..len).map(|k| f64::from(k) / 200.0).collect();
        let mut out = vec![0.0; xs.len()];
        eval_batch(Family::Legendre, 16, &xs, &mut out).unwrap();
        for (&x, &y) in xs.iter().zip(&out) {
            assert_eq!(y.to_bits(), p::legendre_p(16, x).unwrap().to_bits());
        }
        let batches = [chebyshev_series_batch::<f64>, legendre_series_batch::<f64>];
        let scalars = [p::chebyshev_series::<f64>, p::legendre_series::<f64>];
        for (batch, scalar) in batches.into_iter().zip(scalars) {
            for coeffs in [&[1.0][..], &[1.0, -2.0, 3.0][..]] {
                batch(coeffs, &xs, &mut out).unwrap();
                for (&x, &y) in xs.iter().zip(&out) {
                    assert_eq!(y.to_bits(), scalar(coeffs, x).unwrap().to_bits());
                }
            }
        }
    }
}
#[test]
fn overflow_lanes() {
    for (f, n, xs) in [
        (Family::ChebyshevT, 2000, [0.0_f64, 3.0, -3.0, 0.5]),
        (Family::ChebyshevT, 2001, [0.0, 3.0, -3.0, 0.5]),
        (Family::HermiteH, 400, [0.0, 40.0, -40.0, 0.5]),
    ] {
        let mut out = [0.0; 4];
        eval_batch(f, n, &xs, &mut out).unwrap();
        for (&x, y) in xs.iter().zip(out) {
            let scalar = scalar(f, n, x).unwrap();
            assert_eq!(y.to_bits(), scalar.to_bits());
        }
    }
    let xs = [0.0_f32, 3.0, -3.0, 0.5];
    let mut out = [0.0; 4];
    eval_batch(Family::ChebyshevT, 100, &xs, &mut out).unwrap();
    for (&x, y) in xs.iter().zip(out) {
        assert_eq!(y.to_bits(), p::chebyshev_t(100, x).unwrap().to_bits());
    }
    assert!(p::chebyshev_t(100, 3.0_f64).unwrap().is_finite());
}
#[test]
fn errors() {
    let mut xs = [0.0; 70];
    xs[5] = f64::NAN;
    let mut out = [7.0; 70];
    for (f, n, lane) in [
        (Family::Legendre, MAX_ORDER + 1, None),
        (Family::Laguerre { alpha: -1.0 }, 2, None),
        (Family::Legendre, 2, Some(5)),
    ] {
        let error = scalar(f, n, xs[5]).unwrap_err();
        let expected = Err(BatchError::Input { lane, error });
        assert_eq!(eval_batch(f, n, &xs, &mut out), expected);
        assert_eq!(out, [7.0; 70]);
    }
    assert_eq!(
        eval_batch(Family::Legendre, MAX_ORDER + 1, &xs[..1], &mut out),
        Err(BatchError::LengthMismatch { xs: 1, out: 70 })
    );
    let batches = [chebyshev_series_batch::<f64>, legendre_series_batch::<f64>];
    let scalars = [p::chebyshev_series::<f64>, p::legendre_series::<f64>];
    for (batch, scalar) in batches.into_iter().zip(scalars) {
        for coeffs in [&[][..], &[f64::INFINITY][..], &[1.0][..]] {
            let lane = if coeffs == [1.0] { Some(5) } else { None };
            let error = scalar(coeffs, xs[5]).unwrap_err();
            let result = batch(coeffs, &xs, &mut out);
            assert_eq!(result, Err(BatchError::Input { lane, error }));
            assert_eq!(out, [7.0; 70]);
        }
        let result = batch(&[], &[], &mut out);
        assert_eq!(result, Err(BatchError::LengthMismatch { xs: 0, out: 70 }));
    }
    assert_eq!(out, [7.0; 70]);
}
#[cfg(feature = "simd")]
#[test]
fn kernel_name() {
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    let avx2 = std::env::var("RICEMATH_ORTHOPOLY_BATCH_KERNEL").as_deref() != Ok("scalar")
        && std::is_x86_feature_detected!("avx2")
        && std::is_x86_feature_detected!("fma");
    #[cfg(not(all(target_arch = "x86_64", feature = "std")))]
    let avx2 = cfg!(all(target_arch = "x86_64", target_feature = "avx2"));
    let neon = cfg!(all(target_arch = "aarch64", target_feature = "neon"));
    #[cfg(feature = "std")]
    let neon = neon && std::env::var("RICEMATH_ORTHOPOLY_BATCH_KERNEL").as_deref() != Ok("scalar");
    assert_eq!(
        batch_kernel(),
        if neon {
            "aarch64 neon"
        } else if avx2 {
            "x86-64-v3 avx2"
        } else {
            "scalar"
        }
    );
}

#[cfg(not(feature = "simd"))]
#[test]
fn default_kernel_is_scalar() {
    assert_eq!(batch_kernel(), "scalar");
}
