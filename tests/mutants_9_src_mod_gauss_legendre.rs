//! Observable checks for the middle Gauss-Legendre node and the Lanczos bulge rotation.
use ricemath_orthopoly::{gauss_legendre, lanczos};

#[test]
fn every_odd_order_middle_node_is_positive_zero_with_mirrored_weights() {
    // Given each odd order up to 151, when building the rule in f64 and f32,
    // then the middle node has the bits of +0 and the rule is mirror-symmetric.
    for n in (1_usize..=151).step_by(2) {
        let (mut x, mut w) = (vec![9.0_f64; n], vec![7.0; n]);
        gauss_legendre(&mut x, &mut w).unwrap();
        assert_eq!(x[n / 2].to_bits(), 0, "f64 n = {n}");
        for i in 0..n {
            assert!(
                i == n / 2 || x[i].to_bits() == (-x[n - 1 - i]).to_bits(),
                "f64 n = {n}, i = {i}"
            );
            assert_eq!(
                w[i].to_bits(),
                w[n - 1 - i].to_bits(),
                "f64 n = {n}, i = {i}"
            );
        }
        let (mut x, mut w) = (vec![9.0_f32; n], vec![7.0; n]);
        gauss_legendre(&mut x, &mut w).unwrap();
        assert_eq!(x[n / 2].to_bits(), 0, "f32 n = {n}");
        for i in 0..n {
            assert!(
                i == n / 2 || x[i].to_bits() == (-x[n - 1 - i]).to_bits(),
                "f32 n = {n}, i = {i}"
            );
            assert_eq!(
                w[i].to_bits(),
                w[n - 1 - i].to_bits(),
                "f32 n = {n}, i = {i}"
            );
        }
    }
}

#[test]
fn lanczos_of_a_mirror_rule_has_zero_alpha_and_positive_beta() {
    // Given a Gauss-Legendre rule (symmetric about 0), when running Lanczos to full length,
    // then every alpha is near zero and every beta is positive and finite.
    for n in [2_usize, 3, 4, 7, 10] {
        let (mut x, mut w) = (vec![0.0_f64; n], vec![0.0; n]);
        gauss_legendre(&mut x, &mut w).unwrap();
        let (mut alpha, mut beta, mut work) = (vec![0.0; n], vec![0.0; n], vec![0.0; 2 * n]);
        lanczos(&x, &w, &mut alpha, &mut beta, &mut work).unwrap();
        for k in 0..n {
            assert!(
                alpha[k].abs() < 1e-12,
                "n = {n}, k = {k}, alpha = {}",
                alpha[k]
            );
            assert!(beta[k] > 0.0 && beta[k].is_finite(), "n = {n}, k = {k}");
        }
        // beta_0 is the total mass of the rule: the integral of 1 over [-1, 1] is 2.
        assert!((beta[0] - 2.0).abs() < 1e-13, "n = {n}");
    }
}
