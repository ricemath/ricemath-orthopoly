//! Analytic checks for independent measured series inputs.
#![cfg(test)]

use ricemath_orthopoly::series::{chebyshev_series, legendre_series};
use ricemath_orthopoly::uncertain::{Measured, UncertainError};
use ricemath_orthopoly::uncertain::{chebyshev_series_u, legendre_series_u};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn series_values_match_bits_and_analytic_variance() {
    let coeffs = [m(1.0, 0.01), m(2.0, 0.02), m(3.0, 0.03)];
    let x = m(0.25, 0.004);
    let mut work = [0.0; 3];
    let t = chebyshev_series_u(&coeffs, x, &mut work).unwrap();
    assert_eq!(
        t.value.to_bits(),
        chebyshev_series(&work, x.value()).unwrap().to_bits()
    );
    // d/dc = [1, x, 2x²-1]; d/dx = c1 + 4 c2 x.
    let expected = libm::sqrt(
        0.01_f64.powi(2)
            + (0.25_f64 * 0.02).powi(2)
            + ((2.0 * 0.25_f64.powi(2) - 1.0) * 0.03).powi(2)
            + (5.0_f64 * 0.004).powi(2),
    );
    assert!((t.std_dev / expected - 1.0).abs() < 1e-6);
    let p = legendre_series_u(&coeffs, x, &mut work).unwrap();
    assert_eq!(
        p.value.to_bits(),
        legendre_series(&work, x.value()).unwrap().to_bits()
    );
    // d/dc = [1, x, (3x²-1)/2]; d/dx = c1 + 3 c2 x.
    let expected = libm::sqrt(
        0.01_f64.powi(2)
            + (0.25_f64 * 0.02).powi(2)
            + (((3.0 * 0.25_f64.powi(2) - 1.0) / 2.0) * 0.03).powi(2)
            + (4.25_f64 * 0.004).powi(2),
    );
    assert!((p.std_dev / expected - 1.0).abs() < 1e-6);
}

#[test]
fn exact_inputs_constant_series_and_endpoints() {
    for x in [-1.0, 0.0, 1.0, 2.0] {
        let coeffs = [m(2.0, 0.0)];
        assert_eq!(
            chebyshev_series_u(&coeffs, m(x, 1.0), &mut [0.0])
                .unwrap()
                .std_dev,
            0.0
        );
        assert_eq!(
            legendre_series_u(&coeffs, m(x, 1.0), &mut [0.0])
                .unwrap()
                .std_dev,
            0.0
        );
        let coeffs = [m(1.0, 0.0), m(2.0, 0.0)];
        for r in [
            chebyshev_series_u(&coeffs, m(x, 0.0), &mut [0.0; 2]),
            legendre_series_u(&coeffs, m(x, 0.0), &mut [0.0; 2]),
        ] {
            assert_eq!(r.unwrap().std_dev, 0.0);
        }
    }
}

#[test]
fn invalid_buffers_inputs_and_overflow_are_errors() {
    let c = [m(1.0, 0.1)];
    for r in [
        chebyshev_series_u(&c, m(0.0, 0.1), &mut []),
        legendre_series_u(&c, m(0.0, 0.1), &mut []),
    ] {
        assert!(matches!(r, Err(UncertainError::Plain(_))));
    }
    assert!(chebyshev_series_u(&[], m(0.0, 0.1), &mut []).is_err());
    assert!(legendre_series_u(&[], m(0.0, 0.1), &mut []).is_err());
    let c = [m(1.0, 0.0), m(1.0, 0.0), m(1.0, 0.0)];
    assert!(chebyshev_series_u(&c, m(f64::MAX, 0.1), &mut [0.0; 3]).is_err());
    assert!(legendre_series_u(&c, m(f64::MAX, 0.1), &mut [0.0; 3]).is_err());
}

#[test]
fn f32_plain_values_are_preserved() {
    let c = [
        Measured::new(1.0_f32, 0.01).unwrap(),
        Measured::new(2.0_f32, 0.02).unwrap(),
    ];
    let x = Measured::new(0.3_f32, 0.001).unwrap();
    let mut work = [0.0_f32; 2];
    let t = chebyshev_series_u(&c, x, &mut work).unwrap();
    let p = legendre_series_u(&c, x, &mut work).unwrap();
    assert_eq!(
        t.value.to_bits(),
        chebyshev_series(&work, x.value()).unwrap().to_bits()
    );
    assert_eq!(
        p.value.to_bits(),
        legendre_series(&work, x.value()).unwrap().to_bits()
    );
    assert!(t.std_dev.is_finite() && p.std_dev.is_finite());
}
