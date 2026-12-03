//! Exact small Jacobi matrices and representability boundaries.

use ricemath_orthopoly::{Error, gauss_from_recurrence};

#[test]
fn rank_one_matrix_has_exact_nodes_and_masses() {
    // [[1, 2], [2, 4]] has roots 0 and 5 and spectral masses 4 and 1.
    for (alpha, expected) in [([1.0, 4.0], [4.0, 1.0]), ([4.0, 1.0], [1.0, 4.0])] {
        let (mut x, mut w, mut work) = ([0.0; 2], [0.0; 2], [0.0; 2]);
        gauss_from_recurrence(&alpha, &[5.0, 4.0], &mut x, &mut w, &mut work).unwrap();
        for (actual, reference) in x.into_iter().zip([0.0_f64, 5.0]) {
            assert!((actual - reference).abs() <= 8.0 * f64::EPSILON);
        }
        for (actual, reference) in w.into_iter().zip(expected) {
            assert!((actual - reference).abs() <= 16.0 * f64::EPSILON);
        }
    }
}

#[test]
fn largest_finite_singleton_node_and_weight_are_preserved() {
    let (mut x, mut w, mut work) = ([0.0_f32], [0.0], [0.0]);
    // An order-one rule has exactly its diagonal as node and mass as weight.
    let result = gauss_from_recurrence(&[f32::MAX], &[f32::MAX], &mut x, &mut w, &mut work);
    assert_eq!(result, Ok(()));
    assert_eq!(x[0].to_bits(), f32::MAX.to_bits());
    assert_eq!(w[0].to_bits(), f32::MAX.to_bits());
}

#[test]
fn unrepresentable_positive_weight_returns_specific_error() {
    let (mut x, mut w, mut work) = ([0.0; 2], [0.0; 2], [0.0; 2]);
    assert_eq!(
        gauss_from_recurrence(
            &[0.0, 1.0],
            &[f64::from_bits(1), 1.0],
            &mut x,
            &mut w,
            &mut work,
        ),
        Err(Error::NoConvergence {
            reason: "Christoffel weight overflow or underflow"
        })
    );
}
