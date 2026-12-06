//! Tests that pin the observable behaviour of the Gauss rules, `Family::support`, the
//! Stieltjes and Lanczos routines and the recurrence helpers.

use ricemath_orthopoly::{
    Error, Family, gauss_chebyshev_t, gauss_chebyshev_u, gauss_legendre, gauss_lobatto_legendre,
    gauss_radau_legendre, lanczos, stieltjes,
};

type Rule = fn(&mut [f64], &mut [f64]) -> Result<(), Error>;

fn rule(f: Rule, n: usize) -> (Vec<f64>, Vec<f64>) {
    let (mut x, mut w) = (vec![0.0; n], vec![0.0; n]);
    f(&mut x, &mut w).unwrap();
    (x, w)
}

#[test]
fn middle_node_of_odd_rules_is_exactly_zero() {
    let rules: [Rule; 3] = [gauss_chebyshev_t, gauss_chebyshev_u, gauss_legendre];
    for f in rules {
        for n in [1, 3, 5, 7] {
            let (x, _) = rule(f, n);
            assert_eq!(x[n / 2], 0.0, "n={n}");
        }
    }
    for n in [3, 5, 7, 9] {
        let (x, _) = rule(gauss_lobatto_legendre, n);
        assert_eq!(x[n / 2], 0.0, "lobatto n={n}");
    }
}

#[test]
fn chebyshev_rules_are_symmetric_in_closed_form() {
    let pi = core::f64::consts::PI;
    for n in 1..=9 {
        let (x, w) = rule(gauss_chebyshev_t, n);
        let (y, v) = rule(gauss_chebyshev_u, n);
        for i in 0..n {
            assert_eq!(x[i], -x[n - 1 - i]);
            assert_eq!(y[i], -y[n - 1 - i]);
            assert_eq!(w[i].to_bits(), w[n - 1 - i].to_bits());
            assert_eq!(v[i].to_bits(), v[n - 1 - i].to_bits());
            let t = libm::cos(
                pi * f64::from(u32::try_from(2 * i + 1).unwrap())
                    / f64::from(u32::try_from(2 * n).unwrap()),
            );
            assert!((x[n - 1 - i] - t).abs() < 1e-15);
            let s = libm::sin(
                pi * f64::from(u32::try_from(i + 1).unwrap())
                    / f64::from(u32::try_from(n + 1).unwrap()),
            );
            assert!((v[i] - pi / f64::from(u32::try_from(n + 1).unwrap()) * s * s).abs() < 1e-15);
        }
        assert!(x.windows(2).all(|p| p[0] < p[1]));
        assert!(y.windows(2).all(|p| p[0] < p[1]));
    }
}

fn moment(k: usize) -> f64 {
    if k % 2 == 1 {
        0.0
    } else {
        2.0 / f64::from(u32::try_from(k + 1).unwrap())
    }
}

fn exact_through(x: &[f64], w: &[f64], degree: usize) {
    for k in 0..=degree {
        let q: f64 = x
            .iter()
            .zip(w)
            .map(|(x, w)| w * libm::pow(*x, f64::from(u32::try_from(k).unwrap())))
            .sum();
        assert!((q - moment(k)).abs() < 1e-12, "n={} k={k}: {q}", x.len());
    }
}

#[test]
fn legendre_lobatto_radau_are_exact_and_ordered() {
    for n in 2..=40 {
        let (x, w) = rule(gauss_legendre, n);
        exact_through(&x, &w, 2 * n - 1);
        assert!(x.windows(2).all(|p| p[0] < p[1]));
        let (x, w) = rule(gauss_lobatto_legendre, n);
        exact_through(&x, &w, 2 * n - 3);
        assert_eq!((x[0], x[n - 1]), (-1.0, 1.0));
        assert!(x.windows(2).all(|p| p[0] < p[1]));
        for i in 0..n {
            assert_eq!(x[i], -x[n - 1 - i]);
            assert_eq!(w[i].to_bits(), w[n - 1 - i].to_bits());
        }
        let (x, w) = rule(gauss_radau_legendre, n);
        exact_through(&x, &w, 2 * n - 2);
        assert_eq!(x[0], -1.0);
        assert!(x.windows(2).all(|p| p[0] < p[1]) && w.iter().all(|w| *w > 0.0));
    }
    let (x, w) = rule(gauss_radau_legendre, 2);
    assert!((x[1] - 1.0 / 3.0).abs() < 1e-14 && (w[1] - 1.5).abs() < 1e-14);
    assert_eq!(w[0], 0.5);
    let (x, w) = rule(gauss_lobatto_legendre, 3);
    assert_eq!(
        (x, w),
        (vec![-1.0, 0.0, 1.0], vec![1.0 / 3.0, 4.0 / 3.0, 1.0 / 3.0])
    );
}

#[test]
fn legendre_nodes_are_accurate_near_zero() {
    // The zeros of P_4 are known in closed form.
    let a = libm::sqrt(3.0 / 7.0 - 2.0 / 7.0 * libm::sqrt(6.0 / 5.0));
    let (x, _) = rule(gauss_legendre, 4);
    assert!((x[2] - a).abs() <= 2.0 * f64::EPSILON * a);
}

#[test]
fn family_support_per_family() {
    let inf = f64::INFINITY;
    assert_eq!(Family::<f64>::HermiteH.support(), (-inf, inf));
    assert_eq!(Family::<f64>::HermiteHe.support(), (-inf, inf));
    assert_eq!(Family::Laguerre { alpha: 0.5_f64 }.support(), (0.0, inf));
    assert_eq!(Family::<f64>::Legendre.support(), (-1.0, 1.0));
    assert_eq!(
        Family::Jacobi {
            alpha: 0.5_f64,
            beta: 1.5
        }
        .support(),
        (-1.0, 1.0)
    );
}

#[test]
fn stieltjes_rejects_overflowing_norm() {
    let (mut a, mut b, mut work) = ([0.0; 2], [0.0; 2], [0.0; 4]);
    let r = stieltjes(&[-1e200, 1e200], &[1.0, 1.0], &mut a, &mut b, &mut work);
    assert!(matches!(r, Err(Error::NoConvergence { .. })), "{r:?}");
}

#[test]
fn lanczos_matches_stieltjes_on_uneven_measure() {
    let nodes = [-2.0, -0.3, 0.1, 0.9, 1.7, 3.1];
    let weights = [0.5, 1.5, 0.25, 2.0, 0.75, 1.0];
    let n = nodes.len();
    let (mut a1, mut b1, mut w1) = (vec![0.0_f64; n], vec![0.0; n], vec![0.0; 2 * n]);
    let (mut a2, mut b2, mut w2) = (vec![0.0_f64; n], vec![0.0; n], vec![0.0; 2 * n]);
    stieltjes(&nodes, &weights, &mut a1, &mut b1, &mut w1).unwrap();
    lanczos(&nodes, &weights, &mut a2, &mut b2, &mut w2).unwrap();
    for k in 0..n {
        assert!(
            (a1[k] - a2[k]).abs() < 1e-12,
            "alpha {k}: {} {}",
            a1[k],
            a2[k]
        );
        assert!(
            (b1[k] - b2[k]).abs() < 1e-12,
            "beta {k}: {} {}",
            b1[k],
            b2[k]
        );
    }
}
