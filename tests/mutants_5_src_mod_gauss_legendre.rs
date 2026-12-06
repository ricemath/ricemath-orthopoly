//! Observable regressions for the Gauss-Legendre rule and the Lanczos reconstruction.
use ricemath_orthopoly::{gauss_legendre, lanczos};

#[test]
fn legendre_middle_node_is_exactly_positive_zero() {
    // Given odd orders, when building the rule, then the middle node has the bits of +0.
    for n in [1_usize, 3, 5, 7, 9, 21] {
        let (mut x, mut w) = (vec![9.0_f64; n], vec![7.0; n]);
        gauss_legendre(&mut x, &mut w).unwrap();
        assert_eq!(x[n / 2].to_bits(), 0, "n = {n}");
        let (mut x, mut w) = (vec![9.0_f32; n], vec![7.0; n]);
        gauss_legendre(&mut x, &mut w).unwrap();
        assert_eq!(x[n / 2].to_bits(), 0, "n = {n}");
    }
}

#[test]
fn lanczos_of_a_legendre_rule_gives_the_legendre_recurrence() {
    // Given an exact Gauss-Legendre rule, when reconstructing, then alpha = 0, beta0 = 2,
    // and beta_k = k^2 / (4 k^2 - 1).
    for n in [2_usize, 3, 4, 5, 8, 12] {
        let (mut x, mut w) = (vec![0.0_f64; n], vec![0.0; n]);
        gauss_legendre(&mut x, &mut w).unwrap();
        let (mut alpha, mut beta, mut work) = (vec![0.0; n], vec![0.0; n], vec![0.0; 2 * n]);
        lanczos(&x, &w, &mut alpha, &mut beta, &mut work).unwrap();
        assert!(alpha.iter().all(|a| a.abs() < 1e-13), "n = {n}: {alpha:?}");
        assert!((beta[0] - 2.0).abs() < 1e-13);
        let mut k = 0.0_f64;
        for b in beta.iter().skip(1) {
            k += 1.0;
            assert!(
                (b - k * k / (4.0 * k * k - 1.0)).abs() < 1e-13,
                "n = {n}, k = {k}"
            );
        }
    }
}
