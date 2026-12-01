//! Batch lanes preserve scalar bits and validate inputs before writing.
mod common;
use ricemath_orthopoly::batch::{
    BatchError, batch_kernel, chebyshev_series_batch, eval_batch, legendre_series_batch,
};
use ricemath_orthopoly::{self as p, Error, Family, Float, MAX_ORDER};
use std::collections::BTreeMap;

type Batch<T> = fn(&[T], &[T], &mut [T]) -> Result<(), BatchError>;
type Series<T> = fn(&[T], T) -> Result<T, Error>;
fn series_pair<T: Float>(cheb: bool) -> (Batch<T>, Series<T>) {
    if cheb {
        (chebyshev_series_batch::<T>, p::chebyshev_series::<T>)
    } else {
        (legendre_series_batch::<T>, p::legendre_series::<T>)
    }
}
fn scalar<T: Float>(f: Family<T>, n: usize, x: T) -> Result<T, Error> {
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
fn bits<T: Float>(a: T, b: T) {
    // Widening f32 is exact, including signed zero and infinities.
    assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
}
fn lanes<T: Float>(f: Family<T>, n: usize, xs: &[T]) {
    let mut out = vec![T::ZERO; xs.len()];
    eval_batch(f, n, xs, &mut out).unwrap();
    for (&x, y) in xs.iter().zip(out) {
        bits(y, scalar(f, n, x).unwrap());
    }
}
fn fixtures<T: Float>() {
    let t = common::Table::read::<T>("eval");
    let c = t.index();
    let mut groups = BTreeMap::<_, Vec<T>>::new();
    for r in &t.rows {
        if r[c["error"]] != "-" {
            continue;
        }
        let key = (
            r[c["function"]].clone(),
            r[c["n"]].clone(),
            r[c["a"]].clone(),
            r[c["b"]].clone(),
        );
        groups
            .entry(key)
            .or_default()
            .push(T::from_f64(common::num(&r[c["x"]])));
    }
    for ((name, n, a, b), xs) in groups {
        let name = if name == "gen_laguerre_l" || name == "laguerre_l" {
            "laguerre"
        } else {
            name.strip_suffix("_p")
                .or_else(|| name.strip_suffix("_c"))
                .unwrap_or(&name)
        };
        let f = common::family(
            name,
            common::opt(&a).unwrap_or(0.0),
            common::opt(&b).unwrap_or(0.0),
        );
        lanes(f, n.parse().unwrap(), &xs);
    }
}
#[test]
fn fixture_lanes_equal_scalar_f64() {
    fixtures::<f64>();
}
#[test]
fn fixture_lanes_equal_scalar_f32() {
    fixtures::<f32>();
}
fn series<T: Float>() {
    let t = common::Table::read::<T>("series");
    let c = t.index();
    let mut groups = BTreeMap::<_, Vec<T>>::new();
    for r in &t.rows {
        {
            groups
                .entry((r[c["function"]].clone(), r[c["coeffs"]].clone()))
                .or_default()
                .push(T::from_f64(common::num(&r[c["x"]])));
        }
    }
    for ((name, coeffs), xs) in groups {
        let coeffs: Vec<T> = coeffs
            .split(',')
            .map(|s| T::from_f64(common::num(s)))
            .collect();
        let (batch, scalar) = series_pair::<T>(name == "chebyshev_series");
        let mut out = vec![T::ZERO; xs.len()];
        batch(&coeffs, &xs, &mut out).unwrap();
        for (&x, y) in xs.iter().zip(out) {
            bits(y, scalar(&coeffs, x).unwrap());
        }
    }
}
#[test]
fn series_lanes_equal_scalar() {
    series::<f64>();
    series::<f32>();
}
#[test]
fn chunk_edges() {
    for len in [0, 1, 63, 64, 65, 200] {
        let xs: Vec<f64> = (0..len).map(|k| f64::from(k) / 200.0).collect();
        lanes(Family::Legendre, 16, &xs);
        for (batch, scalar) in [series_pair::<f64>(true), series_pair::<f64>(false)] {
            let mut out = vec![0.0; xs.len()];
            for coeffs in [&[1.0][..], &[1.0, -2.0, 3.0][..]] {
                batch(coeffs, &xs, &mut out).unwrap();
                for (&x, &y) in xs.iter().zip(&out) {
                    bits(y, scalar(coeffs, x).unwrap());
                }
            }
        }
    }
}
#[test]
fn overflow_lanes() {
    for n in [2000, 2001] {
        lanes(Family::ChebyshevT, n, &[0.0_f64, 3.0, -3.0, 0.5]);
    }
    lanes(Family::HermiteH, 400, &[0.0_f64, 40.0, -40.0]);
    lanes(Family::ChebyshevT, 100, &[0.0_f32, 3.0, -3.0, 0.5]);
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
        assert_eq!(
            eval_batch(f, n, &xs, &mut out),
            Err(BatchError::Input { lane, error })
        );
        assert_eq!(out, [7.0; 70]);
    }
    assert_eq!(
        eval_batch(Family::Legendre, MAX_ORDER + 1, &xs[..1], &mut out),
        Err(BatchError::LengthMismatch { xs: 1, out: 70 })
    );
    for (batch, scalar) in [series_pair::<f64>(true), series_pair::<f64>(false)] {
        for coeffs in [&[][..], &[f64::INFINITY][..], &[1.0][..]] {
            let lane = if coeffs == [1.0] { Some(5) } else { None };
            let error = scalar(coeffs, xs[5]).unwrap_err();
            assert_eq!(
                batch(coeffs, &xs, &mut out),
                Err(BatchError::Input { lane, error })
            );
            assert_eq!(out, [7.0; 70]);
        }
        assert_eq!(
            batch(&[], &[], &mut out),
            Err(BatchError::LengthMismatch { xs: 0, out: 70 })
        );
    }
    assert_eq!(out, [7.0; 70]);
}
#[test]
fn kernel_name() {
    assert_eq!(batch_kernel(), "scalar");
}
