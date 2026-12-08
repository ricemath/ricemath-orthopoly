//! Replay the three Gauss rules through the independent O, X and P routes.

mod common;

use ricemath_orthopoly::gauss_chebyshev::{gauss_chebyshev_t, gauss_chebyshev_u};
use ricemath_orthopoly::gauss_legendre::gauss_legendre;

#[test]
fn gauss_legendre_f64_replay() {
    let report =
        common::gauss::replay::<f64, _>("gauss_legendre", |_, _, x, w| gauss_legendre(x, w));
    // Order 6 is an explicit oracle row (a denser grid reached it).
    assert_eq!(report.rules, 12);
    assert_eq!(report.nodes, 157);
}

#[test]
fn gauss_legendre_f32_replay() {
    let report =
        common::gauss::replay::<f32, _>("gauss_legendre", |_, _, x, w| gauss_legendre(x, w));
    assert_eq!(report.rules, 10);
    assert_eq!(report.nodes, 75);
}

#[test]
fn gauss_chebyshev_t_f64_replay() {
    let report =
        common::gauss::replay::<f64, _>("gauss_chebyshev_t", |_, _, x, w| gauss_chebyshev_t(x, w));
    assert_eq!(report.rules, 11);
    assert_eq!(report.nodes, 151);
}

#[test]
fn gauss_chebyshev_t_f32_replay() {
    let report =
        common::gauss::replay::<f32, _>("gauss_chebyshev_t", |_, _, x, w| gauss_chebyshev_t(x, w));
    assert_eq!(report.rules, 9);
    assert_eq!(report.nodes, 69);
}

#[test]
fn gauss_chebyshev_u_f64_replay() {
    let report =
        common::gauss::replay::<f64, _>("gauss_chebyshev_u", |_, _, x, w| gauss_chebyshev_u(x, w));
    assert_eq!(report.rules, 11);
    assert_eq!(report.nodes, 151);
}

#[test]
fn gauss_chebyshev_u_f32_replay() {
    let report =
        common::gauss::replay::<f32, _>("gauss_chebyshev_u", |_, _, x, w| gauss_chebyshev_u(x, w));
    assert_eq!(report.rules, 9);
    assert_eq!(report.nodes, 69);
}
