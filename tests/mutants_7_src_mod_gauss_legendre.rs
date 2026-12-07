//! Witness tests for the row 7 mutants listed as equivalent in docs/mutants/7-src-mod-gauss-legendre.md.
use ricemath_orthopoly::{gauss_from_recurrence, lanczos};

#[test]
fn lanczos_full_length_matches_the_exact_three_point_recurrence() {
    // Given nodes -1, 0, 1 with unit weights, when alpha and beta have length N = 3, then
    // alpha = 0 and beta = [3, 2/3, 1/3] (monic p2 = x^2 - 2/3, |p1|^2 = 2, |p2|^2 = 2/3).
    let (mut alpha, mut beta, mut work) = ([9.0_f64; 3], [9.0; 3], [0.0; 6]);
    lanczos(&[-1.0, 0.0, 1.0], &[1.0, 1.0, 1.0], &mut alpha, &mut beta, &mut work).unwrap();
    for a in alpha {
        assert!(a.abs() < 1e-15, "alpha={alpha:?}");
    }
    let exact = [3.0, 2.0 / 3.0, 1.0 / 3.0];
    for (b, e) in beta.iter().zip(exact) {
        assert!((b - e).abs() < 1e-15, "beta={beta:?}");
    }
}

#[test]
fn equal_nodes_have_equal_weight_bits() {
    // Given a Jacobi matrix whose off-diagonal is far below the rounding of the diagonal,
    // when the rule is built, then nodes with equal bits also have weights with equal bits,
    // so the order of equal nodes in the insertion sort cannot be seen.
    let alpha = [1.0_f64; 4];
    let beta = [1.0, 1e-300, 1e-300, 1e-300];
    let (mut x, mut w, mut work) = ([0.0; 4], [0.0; 4], [0.0; 4]);
    let result = gauss_from_recurrence(&alpha, &beta, &mut x, &mut w, &mut work);
    assert!(result.is_ok(), "{result:?}");
    for i in 0..4 {
        for j in 0..4 {
            if x[i].to_bits() == x[j].to_bits() {
                assert_eq!(w[i].to_bits(), w[j].to_bits(), "x={x:?} w={w:?}");
            }
        }
    }
}
