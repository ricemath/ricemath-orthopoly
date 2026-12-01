//! Classical Gauss replay, input validation, and shared-solver equivalence checks.
#![expect(
    clippy::unreachable,
    reason = "lint standard v1 baseline: refactory clears it"
)]

mod common;

use ricemath_orthopoly::Float;
use ricemath_orthopoly::gauss_classical;

macro_rules! replay_test {
    ($name:ident, $count64:expr, $count32:expr, |$a:ident, $b:ident, $x:ident, $w:ident, $work:ident| $call:expr) => {
        #[test]
        fn $name() {
            fn replay<T: Float>(expected: usize) {
                let report = common::gauss::replay::<T, _>(stringify!($name), |$a, $b, $x, $w| {
                    let mut $work = vec![T::ZERO; $x.len()];
                    $call
                });
                assert_eq!(report.rules, expected);
            }
            replay::<f64>($count64);
            replay::<f32>($count32);
        }
    };
}

replay_test!(gauss_hermite, 11, 9, |_a, _b, x, w, work| {
    gauss_classical::gauss_hermite(x, w, &mut work)
});
replay_test!(gauss_hermite_e, 11, 9, |_a, _b, x, w, work| {
    gauss_classical::gauss_hermite_e(x, w, &mut work)
});
replay_test!(gauss_laguerre, 11, 9, |_a, _b, x, w, work| {
    gauss_classical::gauss_laguerre(x, w, &mut work)
});
replay_test!(gauss_gen_laguerre, 44, 36, |a, _b, x, w, work| {
    gauss_classical::gauss_gen_laguerre(a, x, w, &mut work)
});
replay_test!(gauss_gegenbauer, 44, 36, |a, _b, x, w, work| {
    gauss_classical::gauss_gegenbauer(a, x, w, &mut work)
});
replay_test!(gauss_jacobi, 66, 54, |a, b, x, w, work| {
    gauss_classical::gauss_jacobi(a, b, x, w, &mut work)
});

#[test]
fn slice_errors_preserve_outputs() {
    use ricemath_orthopoly::Error;
    fn check(f: impl Fn(&mut [f64], &mut [f64], &mut [f64]) -> Result<(), Error>) {
        for (nl, wl, sl, name) in [(0, 0, 0, "nodes"), (2, 1, 1, "weights"), (2, 2, 1, "work")] {
            let (mut x, mut w, mut work) = ([7.0; 2], [8.0; 2], [9.0; 2]);
            let result = f(&mut x[..nl], &mut w[..wl], &mut work[..sl]);
            if nl == 0 {
                assert!(matches!(result, Err(Error::EmptySlice { name: "nodes" })));
            } else {
                assert!(matches!(result, Err(Error::LengthMismatch { name: n, .. }) if n == name));
            }
            assert_eq!((x, w, work), ([7.0; 2], [8.0; 2], [9.0; 2]));
        }
    }
    check(gauss_classical::gauss_hermite);
    check(gauss_classical::gauss_hermite_e);
    check(gauss_classical::gauss_laguerre);
    check(|x, w, s| gauss_classical::gauss_gen_laguerre(f64::NAN, x, w, s));
    check(|x, w, s| gauss_classical::gauss_gegenbauer(f64::NAN, x, w, s));
    check(|x, w, s| gauss_classical::gauss_jacobi(f64::NAN, f64::NAN, x, w, s));
}

#[test]
fn parameter_errors_preserve_outputs() {
    use ricemath_orthopoly::Error;
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0] {
        let (mut x, mut w, mut s) = ([7.0; 2], [8.0; 2], [9.0; 2]);
        for (result, expected) in [
            (
                gauss_classical::gauss_gen_laguerre(value, &mut x, &mut w, &mut s),
                "alpha",
            ),
            (
                gauss_classical::gauss_jacobi(value, 0.0, &mut x, &mut w, &mut s),
                "alpha",
            ),
            (
                gauss_classical::gauss_jacobi(0.0, value, &mut x, &mut w, &mut s),
                "beta",
            ),
            (
                gauss_classical::gauss_gegenbauer(value, &mut x, &mut w, &mut s),
                "lambda",
            ),
        ] {
            assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
        }
        assert_eq!((x, w, s), ([7.0; 2], [8.0; 2], [9.0; 2]));
    }
    for lambda in [-0.5, 0.0] {
        let (mut x, mut w, mut s) = ([7.0; 2], [8.0; 2], [9.0; 2]);
        assert!(matches!(
            gauss_classical::gauss_gegenbauer(lambda, &mut x, &mut w, &mut s),
            Err(Error::InvalidInput { name: "lambda", .. })
        ));
        assert_eq!((x, w, s), ([7.0; 2], [8.0; 2], [9.0; 2]));
    }
}

#[test]
fn wrappers_match_public_solver_bitwise() {
    use ricemath_orthopoly::{
        Family, golub_welsch::gauss_from_recurrence, recurrence::recurrence_table,
    };
    fn check<T: Float>() {
        for family in [
            Family::HermiteH,
            Family::HermiteHe,
            Family::Laguerre { alpha: T::ZERO },
            Family::Laguerre { alpha: -T::HALF },
            Family::Gegenbauer {
                lambda: -T::ONE / T::from_usize(4),
            },
            Family::Jacobi {
                alpha: -T::HALF,
                beta: T::HALF,
            },
        ] {
            for n in [1, 2, 5, 16] {
                let (mut x, mut w, mut work) =
                    (vec![T::ZERO; n], vec![T::ZERO; n], vec![T::ZERO; n]);
                match family {
                    Family::HermiteH => gauss_classical::gauss_hermite(&mut x, &mut w, &mut work),
                    Family::HermiteHe => {
                        gauss_classical::gauss_hermite_e(&mut x, &mut w, &mut work)
                    }
                    Family::Laguerre { alpha } if alpha == T::ZERO => {
                        gauss_classical::gauss_laguerre(&mut x, &mut w, &mut work)
                    }
                    Family::Laguerre { alpha } => {
                        gauss_classical::gauss_gen_laguerre(alpha, &mut x, &mut w, &mut work)
                    }
                    Family::Gegenbauer { lambda } => {
                        gauss_classical::gauss_gegenbauer(lambda, &mut x, &mut w, &mut work)
                    }
                    Family::Jacobi { alpha, beta } => {
                        gauss_classical::gauss_jacobi(alpha, beta, &mut x, &mut w, &mut work)
                    }
                    _ => unreachable!(),
                }
                .unwrap();
                let (mut alpha, mut beta) = (vec![T::ZERO; n], vec![T::ZERO; n]);
                recurrence_table(family, &mut alpha, &mut beta).unwrap();
                let (mut rx, mut rw) = (vec![T::ZERO; n], vec![T::ZERO; n]);
                gauss_from_recurrence(&alpha, &beta, &mut rx, &mut rw, &mut work).unwrap();
                for (a, b) in x.iter().chain(&w).zip(rx.iter().chain(&rw)) {
                    assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
                }
            }
        }
    }
    check::<f64>();
    check::<f32>();
}
