//! Replay of recurrence-derived Gauss rules and checks of solver inputs.

mod common;

use ricemath_orthopoly::golub_welsch::gauss_from_recurrence;
use ricemath_orthopoly::{Error, Float};

fn replay<T: Float>(rule: &str) {
    common::gauss::replay::<T, _>(rule, |a, b, x, w| {
        let mut work = vec![T::ZERO; x.len()];
        if x.is_empty() || x.len() != w.len() || x.len() > ricemath_orthopoly::MAX_ORDER {
            return gauss_from_recurrence(&[], &[], x, w, &mut work);
        }
        let family = common::rule_family(rule);
        common::family::<T>(family, a.to_f64(), b.to_f64()).check()?;
        let pa = match rule {
            "gauss_laguerre" => Some(0.0),
            "gauss_gen_laguerre" | "gauss_gegenbauer" | "gauss_jacobi" => Some(a.to_f64()),
            _ => None,
        };
        let pb = (rule == "gauss_jacobi").then(|| b.to_f64());
        let (alpha, beta) = common::tables::coefficients::<T>(family, pa, pb, x.len());
        gauss_from_recurrence(&alpha, &beta, x, w, &mut work)
    });
}

macro_rules! replay_tests {
    ($($name:ident),+ $(,)?) => {$(
        #[test]
        fn $name() {
            replay::<f64>(stringify!($name));
            replay::<f32>(stringify!($name));
        }
    )+};
}

replay_tests!(
    gauss_legendre,
    gauss_chebyshev_t,
    gauss_chebyshev_u,
    gauss_hermite,
    gauss_hermite_e,
    gauss_laguerre,
    gauss_gen_laguerre,
    gauss_gegenbauer,
    gauss_jacobi,
);

#[test]
fn validates_all_coefficients_before_writing() {
    let (mut x, mut w, mut work) = ([7.0; 2], [8.0; 2], [9.0; 2]);
    for (alpha, beta, name) in [
        ([0.0, f64::NAN], [2.0, 1.0], "alpha"),
        ([f64::INFINITY, 0.0], [2.0, 1.0], "alpha"),
        ([0.0; 2], [0.0, 1.0], "beta"),
        ([0.0; 2], [2.0, -1.0], "beta"),
        ([0.0; 2], [2.0, f64::INFINITY], "beta"),
        ([0.0; 2], [2.0, f64::NAN], "beta"),
    ] {
        let err = gauss_from_recurrence(&alpha, &beta, &mut x, &mut w, &mut work);
        assert!(matches!(err, Err(Error::InvalidInput { name: n, .. }) if n == name));
        assert_eq!((x, w, work), ([7.0; 2], [8.0; 2], [9.0; 2]));
    }
}

#[test]
fn validates_lengths_in_spec_order() {
    let (mut x, mut w, mut work) = ([0.0; 2], [0.0; 2], [0.0; 2]);
    for (wl, sl, al, bl, name) in [
        (1, 1, 1, 1, "weights"),
        (2, 1, 1, 1, "work"),
        (2, 2, 1, 1, "alpha"),
        (2, 2, 2, 1, "beta"),
    ] {
        let err = gauss_from_recurrence(
            &[0.0; 2][..al],
            &[1.0; 2][..bl],
            &mut x,
            &mut w[..wl],
            &mut work[..sl],
        );
        assert!(matches!(err, Err(Error::LengthMismatch { name: n, .. }) if n == name));
    }
}
