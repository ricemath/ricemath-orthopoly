//! Legendre endpoint quadrature replay, moments and input validation.

mod common;

use ricemath_orthopoly::Float;
use ricemath_orthopoly::gauss_lobatto::{gauss_lobatto_legendre, gauss_radau_legendre};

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
    // Lobatto order 7 is an explicit oracle row (a denser grid reached it).
    replay::<f64>((11, 157), (11, 151));
}

#[test]
fn rules_replay_f32() {
    replay::<f32>((9, 75), (9, 69));
}

fn invalid_inputs_preserve_outputs<T: Float>() {
    for rule in [gauss_lobatto_legendre::<T>, gauss_radau_legendre::<T>] {
        let mut nodes = [T::from_f64(9.0); 2];
        let mut weights = [T::from_f64(7.0); 1];
        assert_eq!(
            rule(&mut nodes, &mut weights),
            Err(ricemath_orthopoly::Error::LengthMismatch {
                name: "weights",
                expected: 2,
                found: 1,
            })
        );
        assert_eq!(nodes, [T::from_f64(9.0); 2]);
        assert_eq!(weights, [T::from_f64(7.0); 1]);
        assert_eq!(
            rule(&mut [], &mut weights),
            Err(ricemath_orthopoly::Error::EmptySlice { name: "nodes" })
        );
        assert_eq!(weights, [T::from_f64(7.0); 1]);
    }
    let (mut nodes, mut weights) = ([T::from_f64(9.0)], [T::from_f64(7.0)]);
    assert!(matches!(
        gauss_lobatto_legendre(&mut nodes, &mut weights),
        Err(ricemath_orthopoly::Error::InvalidInput { name: "nodes", .. })
    ));
    assert_eq!(nodes, [T::from_f64(9.0)]);
    assert_eq!(weights, [T::from_f64(7.0)]);
}

#[test]
fn invalid_inputs_leave_outputs_unchanged() {
    invalid_inputs_preserve_outputs::<f64>();
    invalid_inputs_preserve_outputs::<f32>();
}
