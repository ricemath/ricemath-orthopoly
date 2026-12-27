//! Tests of the Zernike polynomials (module `zernike`).
//!
//! Reference values come from `tests/fixtures/zernike.tsv` (made by `tools/oracle/gen_zernike.py`,
//! exact rational arithmetic and mpmath, no crate code). Documented tolerance for f64: relative
//! error 1e-10 plus absolute error 1e-12 for values and derivatives up to order 31; for f32:
//! relative 1e-3 plus absolute 1e-4 on orders up to 10.

use ricemath_orthopoly::gauss_legendre::gauss_legendre;
use ricemath_orthopoly::zernike::{
    IndexOrder, Normalisation, nm_to_noll, nm_to_osa, noll_to_nm, osa_to_nm, zernike, zernike_fit,
    zernike_fit_work_len, zernike_radial, zernike_radial_with_derivative, zernike_rms,
    zernike_rms_total, zernike_wavefront, zernike_wavefront_with_gradient, zernike_with_gradient,
};
use ricemath_orthopoly::{Error, Float, MAX_ORDER};

const FIXTURE: &str = include_str!("fixtures/zernike.tsv");
const UNIT: Normalisation = Normalisation::Unit;
const ORTHO: Normalisation = Normalisation::Orthonormal;

fn rows(kind: &str) -> Vec<Vec<String>> {
    FIXTURE
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').map(str::to_string).collect::<Vec<_>>())
        .filter(|f| f[0] == kind)
        .collect()
}

fn num(s: &str) -> f64 {
    s.parse().unwrap()
}

fn miss(got: f64, want: f64, rel: f64, abs: f64) -> f64 {
    (got - want).abs() / (want.abs() * rel + abs)
}

fn isz(n: usize) -> isize {
    isize::try_from(n).unwrap()
}

#[test]
fn radial_matches_exact_rational_reference() {
    let mut worst = 0.0_f64;
    for f in rows("rad") {
        let (n, a): (usize, isize) = (f[1].parse().unwrap(), f[2].parse().unwrap());
        let (rho, r, d) = (num(&f[3]), num(&f[4]), num(&f[5]));
        let (gr, gd) = zernike_radial_with_derivative(n, a, rho).unwrap();
        assert_eq!(gr, zernike_radial(n, a, rho).unwrap());
        worst = worst
            .max(miss(gr, r, 1e-10, 1e-12))
            .max(miss(gd, d, 1e-10, 1e-12));
        // a negative m has the same radial part
        assert_eq!(zernike_radial(n, -a, rho).unwrap(), gr);
    }
    println!("radial worst error ratio {worst}");
    assert!(worst < 1.0, "{worst}");
}

#[test]
fn full_polynomial_and_gradient_match_reference() {
    let mut worst = 0.0_f64;
    for f in rows("xy") {
        let (n, m): (usize, isize) = (f[1].parse().unwrap(), f[2].parse().unwrap());
        let (x, y) = (num(&f[3]), num(&f[4]));
        let v: Vec<f64> = f[5..11].iter().map(|s| num(s)).collect();
        for (k, norm) in [UNIT, ORTHO].into_iter().enumerate() {
            let (z, zx, zy) = zernike_with_gradient(n, m, x, y, norm).unwrap();
            for (g, w) in [z, zx, zy].into_iter().zip(&v[3 * k..3 * k + 3]) {
                worst = worst.max(miss(g, *w, 1e-10, 1e-12));
            }
            let polar = zernike(n, m, x.hypot(y), y.atan2(x), norm).unwrap();
            worst = worst.max(miss(polar, v[3 * k], 1e-10, 1e-12));
        }
    }
    println!("full polynomial worst error ratio {worst}");
    assert!(worst < 1.0, "{worst}");
}

#[test]
fn f32_agrees_with_reference_for_low_orders() {
    for f in rows("xy")
        .into_iter()
        .filter(|f| f[1].parse::<usize>().unwrap() <= 10)
    {
        let (n, m): (usize, isize) = (f[1].parse().unwrap(), f[2].parse().unwrap());
        let (x, y) = (f32::from_f64(num(&f[3])), f32::from_f64(num(&f[4])));
        let (z, zx, zy) = zernike_with_gradient(n, m, x, y, ORTHO).unwrap();
        for (g, w) in [z, zx, zy].into_iter().zip(&f[8..11]) {
            assert!(miss(f64::from(g), num(w), 1e-3, 1e-4) < 1.0, "{n} {m}");
        }
    }
}

#[test]
fn mean_square_equals_exact_integral_and_rms_rule() {
    for f in rows("ms") {
        let (n, m): (usize, isize) = (f[1].parse().unwrap(), f[2].parse().unwrap());
        let want = num(&f[4]);
        // a one-term wavefront: its total mean square is the integral of the exact reference
        let osa = nm_to_osa(n, m).unwrap();
        let mut c = vec![0.0_f64; osa + 1];
        c[osa] = 1.0;
        let got = zernike_rms_total(&c, IndexOrder::Osa, UNIT)
            .unwrap()
            .powi(2);
        assert!(miss(got, want, 1e-12, 0.0) < 1.0, "{n} {m} {got} {want}");
        // orthonormal terms have mean square 1
        let o = zernike_rms_total(&c, IndexOrder::Osa, ORTHO).unwrap();
        assert!((o - 1.0).abs() < 1e-15);
    }
}

/// The inner products of the first 36 terms, by Gauss-Legendre in rho and a uniform sum in theta.
#[test]
fn orthogonality_on_the_disc() {
    let (mut nodes, mut weights) = ([0.0_f64; 24], [0.0_f64; 24]);
    gauss_legendre(&mut nodes, &mut weights).unwrap();
    let nth = 64;
    let terms: Vec<(usize, isize)> = (0..36).map(|j| osa_to_nm(j).unwrap()).collect();
    let mut worst = 0.0_f64;
    for (a, &(n1, m1)) in terms.iter().enumerate() {
        for (b, &(n2, m2)) in terms.iter().enumerate().skip(a) {
            let mut sum = 0.0;
            for (xn, wn) in nodes.iter().zip(&weights) {
                let rho = 0.5 * (xn + 1.0);
                for k in 0..nth {
                    let th = 2.0 * core::f64::consts::PI * f64::from(k) / f64::from(nth);
                    let z1 = zernike(n1, m1, rho, th, ORTHO).unwrap();
                    let z2 = zernike(n2, m2, rho, th, ORTHO).unwrap();
                    sum += 0.5 * wn * rho * z1 * z2 / f64::from(nth);
                }
            }
            // the mean over the disc is (1 / pi) times the integral: area weight 2 rho d rho
            let want = if a == b { 1.0 } else { 0.0 };
            worst = worst.max((2.0 * sum - want).abs());
        }
    }
    println!("orthogonality worst deviation {worst}");
    assert!(worst < 1e-12, "{worst}");
}

/// Both index maps are one-to-one for the first 1000 terms; the Noll order is rebuilt here from
/// its definition by a sort, not from the formulas of the crate.
#[test]
fn index_conversions_are_one_to_one_for_1000_terms() {
    let mut seen = std::collections::HashSet::new();
    for j in 0..1000 {
        let (n, m) = osa_to_nm(j).unwrap();
        assert_eq!(nm_to_osa(n, m).unwrap(), j);
        assert!(m.unsigned_abs() <= n && (n - m.unsigned_abs()) % 2 == 0);
        assert!(seen.insert((n, m)));
        assert_eq!(isz(2 * j), isz(n * (n + 2)) + m);
    }
    let mut seen = std::collections::HashSet::new();
    for j in 1..=1000 {
        let (n, m) = noll_to_nm(j).unwrap();
        assert_eq!(nm_to_noll(n, m).unwrap(), j);
        assert!(seen.insert((n, m)));
    }
    // definition: sort by n, then |m|, then cosine (m >= 0) after sine; piston is j = 1
    let mut all: Vec<(usize, isize)> = Vec::new();
    for n in 0..45 {
        for m in (-isz(n)..=isz(n)).step_by(2) {
            all.push((n, m));
        }
    }
    all.sort_by_key(|&(n, m)| (n, m.unsigned_abs(), m >= 0));
    for (i, &(n, m)) in all.iter().take(1000).enumerate() {
        // the Noll rule: for m != 0 an even j is a cosine term; the sort puts sine first, so
        // the pair (sine, cosine) is (odd j, even j) when the block starts at an odd position
        let j = i + 1;
        let got = noll_to_nm(j).unwrap();
        assert_eq!(got.0, n, "n of j={j}");
        assert_eq!(got.1.unsigned_abs(), m.unsigned_abs(), "|m| of j={j}");
        if m != 0 {
            assert_eq!(got.1 > 0, j % 2 == 0, "sign of j={j}");
        }
    }
}

#[test]
fn first_terms_of_both_orders() {
    let osa: Vec<(usize, isize)> = (0..6).map(|j| osa_to_nm(j).unwrap()).collect();
    assert_eq!(osa, [(0, 0), (1, -1), (1, 1), (2, -2), (2, 0), (2, 2)]);
    let noll: Vec<(usize, isize)> = (1..=10).map(|j| noll_to_nm(j).unwrap()).collect();
    assert_eq!(
        noll,
        [
            (0, 0),
            (1, 1),
            (1, -1),
            (2, 0),
            (2, -2),
            (2, 2),
            (3, -1),
            (3, 1),
            (3, -3),
            (3, 3)
        ]
    );
}

fn grid(count: i32) -> (Vec<f64>, Vec<f64>) {
    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    for i in -count..=count {
        for j in -count..=count {
            let (x, y) = (
                f64::from(i) / f64::from(count),
                f64::from(j) / f64::from(count),
            );
            if x.hypot(y) <= 1.0 {
                xs.push(x);
                ys.push(y);
            }
        }
    }
    (xs, ys)
}

#[test]
fn fit_returns_known_coefficients() {
    let (xs, ys) = grid(12);
    for order in [IndexOrder::Osa, IndexOrder::Noll] {
        for norm in [UNIT, ORTHO] {
            let known: Vec<f64> = (0..28_i32)
                .map(|i| (f64::from(i * 7 % 11) - 5.0) * 0.125)
                .collect();
            let values: Vec<f64> = xs
                .iter()
                .zip(&ys)
                .map(|(&x, &y)| {
                    zernike_wavefront_with_gradient(&known, order, norm, x, y)
                        .unwrap()
                        .0
                })
                .collect();
            let mut got = vec![0.0; 28];
            let mut work = vec![0.0; zernike_fit_work_len(28)];
            zernike_fit(order, norm, &xs, &ys, &values, &mut got, &mut work).unwrap();
            for (g, k) in got.iter().zip(&known) {
                assert!((g - k).abs() < 1e-10, "{g} {k}");
            }
        }
    }
}

#[test]
fn fit_errors() {
    let (xs, ys) = grid(4);
    let values = vec![1.0; xs.len()];
    let mut c = vec![0.0; 10];
    let mut work = vec![0.0; zernike_fit_work_len(10)];
    let fit = |xs: &[f64], ys: &[f64], v: &[f64], c: &mut [f64], w: &mut [f64]| {
        zernike_fit(IndexOrder::Osa, ORTHO, xs, ys, v, c, w)
    };
    assert!(fit(&xs, &ys, &values, &mut c, &mut work).is_ok());
    // too few points
    assert!(matches!(
        fit(&xs[..9], &ys[..9], &values[..9], &mut c, &mut work),
        Err(Error::InvalidInput { name: "points", .. })
    ));
    // a point outside the disc
    let mut bx = xs.clone();
    bx[3] = 2.0;
    assert!(matches!(
        fit(&bx, &ys, &values, &mut c, &mut work),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    // a NaN value, a length mismatch, a short work slice, an empty slice
    let mut bv = values.clone();
    bv[0] = f64::NAN;
    assert!(fit(&xs, &ys, &bv, &mut c, &mut work).is_err());
    assert!(matches!(
        fit(&xs, &ys[1..], &values, &mut c, &mut work),
        Err(Error::LengthMismatch { name: "ys", .. })
    ));
    assert!(matches!(
        fit(&xs, &ys, &values, &mut c, &mut work[..50]),
        Err(Error::LengthMismatch { name: "work", .. })
    ));
    assert!(matches!(
        fit(&xs, &ys, &values, &mut [], &mut work),
        Err(Error::EmptySlice { name: "coeffs" })
    ));
    // enough points that all lie at one place: rank deficient
    let same = vec![0.25; 12];
    assert!(matches!(
        fit(&same, &same, &values[..12], &mut c, &mut work),
        Err(Error::InvalidInput { name: "points", .. })
    ));
}

#[test]
fn wavefront_gradient_matches_finite_difference_and_sum() {
    let coeffs: Vec<f64> = (0..21).map(|i| 0.3 - 0.07 * f64::from(i)).collect();
    let (x, y) = (0.31_f64, -0.42_f64);
    for order in [IndexOrder::Osa, IndexOrder::Noll] {
        let (w, wx, wy) = zernike_wavefront_with_gradient(&coeffs, order, ORTHO, x, y).unwrap();
        let polar = zernike_wavefront(&coeffs, order, ORTHO, x.hypot(y), y.atan2(x)).unwrap();
        assert!((w - polar).abs() < 1e-13);
        let h = 1e-6;
        let at = |x: f64, y: f64| {
            zernike_wavefront_with_gradient(&coeffs, order, ORTHO, x, y)
                .unwrap()
                .0
        };
        assert!((wx - (at(x + h, y) - at(x - h, y)) / (2.0 * h)).abs() < 1e-7);
        assert!((wy - (at(x, y + h) - at(x, y - h)) / (2.0 * h)).abs() < 1e-7);
    }
    // finite at the centre
    let (z, zx, zy) = zernike_with_gradient(1, 1, 0.0_f64, 0.0, UNIT).unwrap();
    assert_eq!((z, zx, zy), (0.0, 1.0, 0.0));
    let (_, zx, zy) = zernike_with_gradient(3, -3, 0.0_f64, 0.0, UNIT).unwrap();
    assert_eq!((zx, zy), (0.0, 0.0));
}

/// The rms by the orthogonality rule against a direct quadrature of the wavefront.
#[test]
fn rms_agrees_with_quadrature() {
    let coeffs: Vec<f64> = (0..15).map(|i| 0.5 - 0.11 * f64::from(i)).collect();
    let (mut nodes, mut weights) = ([0.0_f64; 16], [0.0_f64; 16]);
    gauss_legendre(&mut nodes, &mut weights).unwrap();
    let (mut s1, mut s2) = (0.0, 0.0);
    let nth = 48;
    for (xn, wn) in nodes.iter().zip(&weights) {
        let rho = 0.5 * (xn + 1.0);
        for k in 0..nth {
            let th = 2.0 * core::f64::consts::PI * f64::from(k) / f64::from(nth);
            let w = zernike_wavefront(&coeffs, IndexOrder::Noll, UNIT, rho, th).unwrap();
            let a = wn * rho / f64::from(nth);
            s1 += a * w;
            s2 += a * w * w;
        }
    }
    // mean over the disc = 2 * int rho d rho * average over theta; the nodes give 0.5 * sum
    let (mean, mean_sq) = (s1, s2);
    let rms = zernike_rms(&coeffs, IndexOrder::Noll, UNIT).unwrap();
    let total = zernike_rms_total(&coeffs, IndexOrder::Noll, UNIT).unwrap();
    assert!((total * total - mean_sq).abs() < 1e-12);
    assert!((rms * rms - (mean_sq - mean * mean)).abs() < 1e-12);
    assert!((mean - coeffs[0]).abs() < 1e-13);
}

#[test]
fn invalid_inputs_give_errors() {
    assert!(matches!(
        zernike_radial(MAX_ORDER + 1, 0, 0.5_f64),
        Err(Error::OrderTooLarge { name: "n", .. })
    ));
    assert!(matches!(
        zernike_radial(2, 4, 0.5_f64),
        Err(Error::InvalidInput { name: "m", .. })
    ));
    assert!(matches!(
        zernike_radial(3, 0, 0.5_f64),
        Err(Error::InvalidInput { name: "m", .. })
    ));
    for rho in [-0.1, 1.1, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            zernike_radial(2, 0, rho),
            Err(Error::InvalidInput { name: "rho", .. })
        ));
        assert!(zernike_radial_with_derivative(2, 0, rho).is_err());
    }
    assert!(matches!(
        zernike(2, 0, 0.5_f64, f64::NAN, UNIT),
        Err(Error::InvalidInput { name: "theta", .. })
    ));
    assert!(matches!(
        zernike_with_gradient(2, 0, 0.8_f64, 0.8, UNIT),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        zernike_with_gradient(2, 0, 0.1_f64, f64::NAN, UNIT),
        Err(Error::InvalidInput { name: "y", .. })
    ));
}

/// Expected OSA order `n` and `m` of index `j` (from 0), with u64 arithmetic only:
/// `n` is the largest with `n (n + 1) / 2 <= j`, and `m = 2 j - n (n + 2)`.
fn expected_osa_nm_u64(j: u64) -> (u64, i64) {
    let mut n = 0u64;
    while (n + 1) * (n + 2) / 2 <= j {
        n += 1;
    }
    let m = i64::try_from(2 * j).expect("2 j fits in i64")
        - i64::try_from(n * (n + 2)).expect("n (n + 2) fits in i64");
    (n, m)
}

/// The index `j = 2^40` has order about 1.5e6, above `MAX_ORDER`. It fits in `usize`
/// only on a 64-bit system, so the error is checked there only.
#[cfg(target_pointer_width = "64")]
#[test]
fn index_above_max_order_gives_order_too_large() {
    let big = usize::try_from(1u64 << 40).expect("64-bit usize holds 2^40");
    assert!(matches!(
        osa_to_nm(big),
        Err(Error::OrderTooLarge { name: "j", .. })
    ));
    assert!(matches!(
        noll_to_nm(big),
        Err(Error::OrderTooLarge { name: "j", .. })
    ));
    assert!(matches!(
        osa_to_nm(usize::MAX / 4),
        Err(Error::OrderTooLarge { name: "j", .. })
    ));
    assert!(matches!(
        noll_to_nm(usize::MAX / 4),
        Err(Error::OrderTooLarge { name: "j", .. })
    ));
}

/// The index `u32::MAX` has order 92681, below `MAX_ORDER`, so the library accepts it on
/// every width of `usize`. On a 32-bit system this is the largest index, `usize::MAX`.
/// The (n, m) of the OSA index is computed here with u64 arithmetic, and each index gives
/// back the same index.
#[test]
fn largest_32_bit_index_gives_index_back() {
    let j64 = u64::from(u32::MAX);
    let j = usize::try_from(j64).expect("usize holds u32::MAX");
    let (en, em) = expected_osa_nm_u64(j64);
    let (n, m) = osa_to_nm(j).expect("the order of u32::MAX is below MAX_ORDER");
    assert_eq!((n as u64, m as i64), (en, em));
    assert_eq!(nm_to_osa(n, m).expect("valid (n, m)"), j);
    let (nn, mm) = noll_to_nm(j).expect("the order of u32::MAX is below MAX_ORDER");
    assert_eq!(nm_to_noll(nn, mm).expect("valid (n, m)"), j);
}

#[test]
fn invalid_index_inputs_give_errors() {
    assert!(matches!(
        noll_to_nm(0),
        Err(Error::InvalidInput { name: "j", .. })
    ));
    assert!(matches!(
        nm_to_osa(2, 1),
        Err(Error::InvalidInput { name: "m", .. })
    ));
    assert!(matches!(
        nm_to_noll(2, 4),
        Err(Error::InvalidInput { name: "m", .. })
    ));
    assert!(matches!(
        nm_to_noll(MAX_ORDER + 1, 0),
        Err(Error::OrderTooLarge { name: "n", .. })
    ));
}

#[test]
fn invalid_coefficients_give_errors() {
    let empty: [f64; 0] = [];
    assert!(matches!(
        zernike_wavefront(&empty, IndexOrder::Osa, UNIT, 0.5, 0.0),
        Err(Error::EmptySlice { name: "coeffs" })
    ));
    assert!(matches!(
        zernike_wavefront(&[f64::NAN], IndexOrder::Osa, UNIT, 0.5, 0.0),
        Err(Error::InvalidInput { name: "coeffs", .. })
    ));
    assert!(zernike_wavefront(&[1.0], IndexOrder::Osa, UNIT, 1.5, 0.0).is_err());
    assert!(zernike_rms(&empty, IndexOrder::Osa, UNIT).is_err());
    assert!(zernike_rms_total(&[f64::INFINITY], IndexOrder::Noll, UNIT).is_err());
}
