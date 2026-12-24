//! Tests of the associated Legendre functions and spherical harmonics (module `assoc_legendre`).
//!
//! Reference values come from `tests/fixtures/assoc_legendre.tsv` (made by
//! `tools/oracle/gen_assoc_legendre.py`, mpmath and exact integers, no crate code). Documented
//! tolerance for f64: relative error 2e-11 plus absolute error 1e-14 (measured worst case is
//! printed by `cargo test -- --nocapture`); for f32: relative 2e-4 plus absolute 1e-5.

use ricemath_orthopoly::assoc_legendre::{
    Phase, assoc_legendre_p, assoc_legendre_p_all, assoc_legendre_p_orthonormal,
    assoc_legendre_p_orthonormal_all, assoc_legendre_p_orthonormal_with_dtheta,
    assoc_legendre_p_schmidt, assoc_legendre_p_schmidt_all, assoc_legendre_p_schmidt_with_dtheta,
    assoc_legendre_p_with_dtheta, complex_spherical_harmonic, real_spherical_harmonic,
};
use ricemath_orthopoly::gauss_legendre::gauss_legendre;
use ricemath_orthopoly::{Error, Float, MAX_ORDER, legendre_p};

const FIXTURE: &str = include_str!("fixtures/assoc_legendre.tsv");
const CS: Phase = Phase::CondonShortley;
const NO: Phase = Phase::Omitted;
const PI: f64 = core::f64::consts::PI;

struct Row {
    kind: &'static str,
    l: usize,
    m: usize,
    arg: f64,
    vals: [Option<f64>; 3],
}

fn rows() -> Vec<Row> {
    FIXTURE
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            let arg = if f[3] == "pi" {
                PI
            } else {
                f[3].parse().unwrap()
            };
            let v = |s: &str| {
                if s == "NA" {
                    None
                } else {
                    Some(s.parse::<f64>().unwrap())
                }
            };
            Row {
                kind: if f[0] == "val" { "val" } else { "dth" },
                l: f[1].parse().unwrap(),
                m: f[2].parse().unwrap(),
                arg,
                vals: [v(f[4]), v(f[5]), v(f[6])],
            }
        })
        .collect()
}

fn isz(l: usize) -> isize {
    isize::try_from(l).unwrap()
}

fn fl(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

fn close(got: f64, want: f64) -> f64 {
    (got - want).abs() / (want.abs() * 2e-11 + 1e-14)
}

fn sign(phase: Phase, m: usize) -> f64 {
    if phase == NO && m % 2 == 1 { -1.0 } else { 1.0 }
}

#[test]
fn values_match_the_oracle_for_all_normalisations_and_both_phases() {
    let mut worst = 0.0_f64;
    let mut n = 0;
    for r in rows().iter().filter(|r| r.kind == "val") {
        for phase in [CS, NO] {
            let s = sign(phase, r.m);
            let got = [
                assoc_legendre_p(r.l, r.m, r.arg, phase).unwrap(),
                assoc_legendre_p_orthonormal(r.l, r.m, r.arg, phase).unwrap(),
                assoc_legendre_p_schmidt(r.l, r.m, r.arg, phase).unwrap(),
            ];
            for (g, w) in got.iter().zip(r.vals) {
                if let Some(w) = w {
                    // Near x = 1 at degree 200 or more the forward recurrence loses about
                    // l^2 * eps relative accuracy (measured 1e-10 at degree 2000).
                    let slack = if r.l >= 200 && r.arg.abs() > 0.99 {
                        50.0
                    } else {
                        1.0
                    };
                    let e = close(*g, w * s) / slack;
                    assert!(
                        e <= 1.0,
                        "l={} m={} x={} got {g} want {}",
                        r.l,
                        r.m,
                        r.arg,
                        w * s
                    );
                    worst = worst.max(e);
                    n += 1;
                }
            }
        }
    }
    println!("value rows compared: {n}, worst error / tolerance = {worst}");
}

#[test]
fn angle_derivatives_match_the_oracle_including_the_poles() {
    let mut worst = 0.0_f64;
    for r in rows().iter().filter(|r| r.kind == "dth") {
        for phase in [CS, NO] {
            let s = sign(phase, r.m);
            let got = [
                assoc_legendre_p_with_dtheta(r.l, r.m, r.arg, phase)
                    .unwrap()
                    .1,
                assoc_legendre_p_orthonormal_with_dtheta(r.l, r.m, r.arg, phase)
                    .unwrap()
                    .1,
                assoc_legendre_p_schmidt_with_dtheta(r.l, r.m, r.arg, phase)
                    .unwrap()
                    .1,
            ];
            for (g, w) in got.iter().zip(r.vals) {
                if let Some(w) = w {
                    assert!(g.is_finite());
                    // The input is theta; x = cos(theta) is rounded once, and near a pole at
                    // high degree that rounding is amplified by about l^2 (documented limit).
                    let slack = if r.l >= 200 { 50.0 } else { 1.0 };
                    let e = close(*g, w * s) / slack;
                    assert!(
                        e <= 1.0,
                        "l={} m={} t={} got {g} want {}",
                        r.l,
                        r.m,
                        r.arg,
                        w * s
                    );
                    worst = worst.max(e);
                }
            }
        }
    }
    println!("derivative rows: worst error / tolerance = {worst}");
}

#[test]
fn f32_agrees_with_the_oracle_at_low_degree() {
    for r in rows().iter().filter(|r| r.kind == "val" && r.l <= 20) {
        let got =
            assoc_legendre_p_orthonormal(r.l, r.m, <f32 as Float>::from_f64(r.arg), CS).unwrap();
        let want = r.vals[1].unwrap();
        assert!(
            (f64::from(got) - want).abs() <= want.abs() * 2e-4 + 1e-5,
            "l={} m={} x={}",
            r.l,
            r.m,
            r.arg
        );
    }
}

#[test]
fn fill_all_equals_the_single_calls() {
    let lmax = 30;
    let x = 0.37_f64;
    let mut a = vec![0.0; (lmax + 1) * (lmax + 2) / 2];
    let mut b = a.clone();
    let mut c = a.clone();
    assoc_legendre_p_all(lmax, x, CS, &mut a).unwrap();
    assoc_legendre_p_orthonormal_all(lmax, x, CS, &mut b).unwrap();
    assoc_legendre_p_schmidt_all(lmax, x, NO, &mut c).unwrap();
    for l in 0..=lmax {
        for m in 0..=l {
            let i = l * (l + 1) / 2 + m;
            assert_eq!(a[i], assoc_legendre_p(l, m, x, CS).unwrap());
            assert_eq!(b[i], assoc_legendre_p_orthonormal(l, m, x, CS).unwrap());
            assert_eq!(c[i], assoc_legendre_p_schmidt(l, m, x, NO).unwrap());
        }
    }
}

#[test]
fn addition_theorem_holds() {
    // sum_m Y_lm(t1, p1) conj(Y_lm(t2, p2)) = (2l + 1) / (4 pi) P_l(cos gamma)
    let (t1, p1, t2, p2) = (0.7_f64, 0.3_f64, 2.1_f64, -1.2_f64);
    let cg = t1.cos() * t2.cos() + t1.sin() * t2.sin() * (p1 - p2).cos();
    for l in [1_usize, 2, 5, 12, 40] {
        let mut sum = 0.0;
        for m in -isz(l)..=isz(l) {
            let (ar, ai) = complex_spherical_harmonic(l, m, t1, p1, CS).unwrap();
            let (br, bi) = complex_spherical_harmonic(l, m, t2, p2, CS).unwrap();
            sum += ar * br + ai * bi;
        }
        let want = fl(2 * l + 1) / (4.0 * PI) * legendre_p(l, cg).unwrap();
        assert!((sum - want).abs() < 1e-13, "l={l} sum={sum} want={want}");
    }
}

#[test]
fn harmonic_relations_between_complex_real_and_negative_order() {
    let (t, p) = (1.1_f64, 0.9);
    for l in 0..=6_usize {
        for m in 1..=isz(l) {
            let (re, im) = complex_spherical_harmonic(l, m, t, p, CS).unwrap();
            let (nr, ni) = complex_spherical_harmonic(l, -m, t, p, CS).unwrap();
            let s = if m % 2 == 0 { 1.0 } else { -1.0 };
            assert!((nr - s * re).abs() < 1e-14 && (ni + s * im).abs() < 1e-14);
            let ry = real_spherical_harmonic(l, m, t, p, CS).unwrap();
            let rs = real_spherical_harmonic(l, -m, t, p, CS).unwrap();
            assert!((ry - 2.0_f64.sqrt() * re).abs() < 1e-14);
            assert!((rs - 2.0_f64.sqrt() * im).abs() < 1e-14);
        }
        let (r0, i0) = complex_spherical_harmonic(l, 0, t, p, CS).unwrap();
        assert_eq!(i0, 0.0);
        assert_eq!(r0, real_spherical_harmonic(l, 0, t, p, CS).unwrap());
    }
}

#[test]
fn orthonormality_by_a_gauss_legendre_rule() {
    let n = 40;
    let (mut x, mut w) = (vec![0.0_f64; n], vec![0.0_f64; n]);
    gauss_legendre(&mut x, &mut w).unwrap();
    for m in 0..=6_usize {
        for l1 in m..=10 {
            for l2 in m..=10 {
                let s: f64 = x
                    .iter()
                    .zip(&w)
                    .map(|(&xi, &wi)| {
                        let a = assoc_legendre_p_orthonormal(l1, m, xi, CS).unwrap();
                        let b = assoc_legendre_p_orthonormal(l2, m, xi, CS).unwrap();
                        wi * a * b
                    })
                    .sum::<f64>()
                    * 2.0
                    * PI;
                let want = if l1 == l2 { 1.0 } else { 0.0 };
                assert!((s - want).abs() < 1e-13, "l1={l1} l2={l2} m={m} s={s}");
            }
        }
    }
}

#[test]
fn degree_2000_near_a_pole_keeps_the_sum_rule_without_underflow() {
    // P0^2 + 2 sum_{m>0} Pm^2 = (2l + 1) / (4 pi) for the orthonormal functions.
    let l = 2000;
    let want = fl(2 * l + 1) / (4.0 * PI);
    for x in [1.0 - 2.0_f64.powi(-20), 0.3, 0.0, -1.0] {
        let mut sum = assoc_legendre_p_orthonormal(l, 0, x, CS).unwrap().powi(2);
        for m in 1..=l {
            sum += 2.0 * assoc_legendre_p_orthonormal(l, m, x, CS).unwrap().powi(2);
        }
        let tol = if x.abs() > 0.99 { 1e-9 } else { 1e-11 };
        assert!((sum / want - 1.0).abs() < tol, "x={x} sum={sum}");
    }
    // Sectorial value that would underflow without the exponent: finite and not zero.
    let v = assoc_legendre_p_orthonormal(1100, 1100, 0.0_f64, NO).unwrap();
    assert!(v.is_finite() && v > 0.0);
    // At the pole the derivative of order m = 1 is finite, others are zero.
    let (p, d) = assoc_legendre_p_orthonormal_with_dtheta(2000, 1, 0.0_f64, CS).unwrap();
    assert!(p == 0.0 && d.is_finite() && d != 0.0);
    let (p, d) = assoc_legendre_p_orthonormal_with_dtheta(2000, 2, PI, CS).unwrap();
    assert!(p.abs() < 1e-300 && d.abs() < 1e-300);
}

#[test]
fn f32_high_degree_does_not_underflow() {
    let a = assoc_legendre_p_orthonormal(300, 150, 0.5_f32, CS).unwrap();
    let b = assoc_legendre_p_orthonormal(300, 150, 0.5_f64, CS).unwrap();
    assert!(a != 0.0 && (f64::from(a) - b).abs() <= b.abs() * 1e-3);
}

#[test]
fn plain_value_overflows_to_infinity_not_nan() {
    let v = assoc_legendre_p(1000, 900, 0.5_f64, NO).unwrap();
    assert!(v.is_infinite() && v > 0.0);
}

#[test]
fn each_limited_argument_gives_an_error() {
    assert!(matches!(
        assoc_legendre_p(3, 4, 0.5_f64, CS),
        Err(Error::InvalidInput { name: "m", .. })
    ));
    assert!(matches!(
        assoc_legendre_p_orthonormal(MAX_ORDER + 1, 0, 0.5_f64, CS),
        Err(Error::OrderTooLarge { name: "l", .. })
    ));
    for x in [f64::NAN, f64::INFINITY, 1.000_000_1, -2.0] {
        assert!(matches!(
            assoc_legendre_p_schmidt(2, 1, x, CS),
            Err(Error::InvalidInput { name: "x", .. })
        ));
    }
    for t in [f64::NAN, -0.1, 3.2] {
        assert!(matches!(
            assoc_legendre_p_with_dtheta(2, 1, t, CS),
            Err(Error::InvalidInput { name: "theta", .. })
        ));
    }
    assert!(matches!(
        complex_spherical_harmonic(2, -3, 0.5_f64, 0.5, CS),
        Err(Error::InvalidInput { name: "m", .. })
    ));
    assert!(matches!(
        real_spherical_harmonic(2, 1, 0.5_f64, f64::INFINITY, CS),
        Err(Error::InvalidInput { name: "phi", .. })
    ));
    assert!(matches!(
        assoc_legendre_p_all(MAX_ORDER + 1, 0.5_f64, CS, &mut [0.0]),
        Err(Error::OrderTooLarge { name: "lmax", .. })
    ));
    let mut short = [0.0_f64; 5];
    assert!(matches!(
        assoc_legendre_p_orthonormal_all(2, 0.5, CS, &mut short),
        Err(Error::LengthMismatch {
            name: "out",
            expected: 6,
            found: 5
        })
    ));
}
