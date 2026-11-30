mod common;

use ricemath_orthopoly::gauss_lobatto::{gauss_lobatto_legendre, gauss_radau_legendre};
use ricemath_orthopoly::Float;

fn replay<T: Float>(lobatto_counts: (usize, usize), radau_counts: (usize, usize)) {
    let report = common::gauss::replay::<T, _>("gauss_lobatto_legendre", |_, _, x, w| {
        gauss_lobatto_legendre(x, w)
    });
    assert_eq!((report.rules, report.nodes), lobatto_counts);
    assert!(report.moments > 0);
    let report = common::gauss::replay::<T, _>("gauss_radau_legendre", |_, _, x, w| {
        gauss_radau_legendre(x, w)
    });
    assert_eq!((report.rules, report.nodes), radau_counts);
    assert!(report.moments > 0);
}

#[test]
fn rules_replay_f64() {
    replay::<f64>((10, 150), (11, 151));
}

#[test]
fn rules_replay_f32() {
    replay::<f32>((8, 68), (9, 69));
}
