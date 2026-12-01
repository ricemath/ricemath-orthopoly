//! Tests that pin the observable behaviour of the Golub-Welsch solver.
#![expect(
    clippy::cast_precision_loss,
    reason = "lint standard v1 baseline: refactory clears it"
)]

use ricemath_orthopoly::Error;
use ricemath_orthopoly::golub_welsch::gauss_from_recurrence;

fn solve(alpha: &[f64], beta: &[f64]) -> Result<(Vec<f64>, Vec<f64>), Error> {
    let n = alpha.len();
    let (mut x, mut w, mut work) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    gauss_from_recurrence(alpha, beta, &mut x, &mut w, &mut work)?;
    Ok((x, w))
}

// Monic Legendre: alpha = 0, beta[0] = 2, beta[k] = k^2 / (4 k^2 - 1).
fn legendre(n: usize) -> (Vec<f64>, Vec<f64>) {
    let beta = (0..n)
        .map(|k| {
            if k == 0 {
                2.0
            } else {
                (k * k) as f64 / (4 * k * k - 1) as f64
            }
        })
        .collect();
    (vec![0.0; n], beta)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 8.0 * f64::EPSILON * b.abs().max(1.0)
}

#[test]
fn legendre_rules_match_closed_forms() {
    let s35 = libm::sqrt(3.0 / 5.0);
    let s13 = libm::sqrt(1.0 / 3.0);
    let cases: [(usize, Vec<f64>, Vec<f64>); 3] = [
        (1, vec![0.0], vec![2.0]),
        (2, vec![-s13, s13], vec![1.0, 1.0]),
        (
            3,
            vec![-s35, 0.0, s35],
            vec![5.0 / 9.0, 8.0 / 9.0, 5.0 / 9.0],
        ),
    ];
    for (n, nodes, weights) in cases {
        let (a, b) = legendre(n);
        let (x, w) = solve(&a, &b).unwrap();
        for k in 0..n {
            assert!(
                close(x[k], nodes[k]),
                "n={n} node {k}: {} vs {}",
                x[k],
                nodes[k]
            );
            assert!(
                close(w[k], weights[k]),
                "n={n} weight {k}: {} vs {}",
                w[k],
                weights[k]
            );
        }
    }
}

#[test]
fn weights_sum_to_mass_for_larger_rules() {
    for n in [4, 7, 16, 40] {
        let (a, b) = legendre(n);
        let (x, w) = solve(&a, &b).unwrap();
        let sum: f64 = w.iter().sum();
        assert!(
            (sum - b[0]).abs() <= 64.0 * f64::EPSILON * b[0],
            "n={n} sum {sum}"
        );
        assert!(x.windows(2).all(|p| p[0] < p[1]));
        for k in 0..n {
            assert!(close(x[k], -x[n - 1 - k]) && close(w[k], w[n - 1 - k]));
        }
    }
}

#[test]
fn mass_scales_the_weights_only() {
    let (a, mut b) = legendre(5);
    let (x1, w1) = solve(&a, &b).unwrap();
    b[0] = 6.0;
    let (x2, w2) = solve(&a, &b).unwrap();
    for k in 0..5 {
        assert_eq!(x1[k].to_bits(), x2[k].to_bits());
        assert!(close(w2[k], 3.0 * w1[k]));
    }
}

#[test]
fn unsorted_diagonal_gives_increasing_nodes_with_their_weights() {
    // Weakly coupled diagonal 3, -2, 0, 5, 1: nodes stay near the diagonal.
    let alpha = [3.0, -2.0, 0.0, 5.0, 1.0];
    let beta = [1.0, 1e-4, 1e-4, 1e-4, 1e-4];
    let (x, w) = solve(&alpha, &beta).unwrap();
    assert!(x.windows(2).all(|p| p[0] < p[1]));
    for (k, want) in [-2.0, 0.0, 1.0, 3.0, 5.0].iter().enumerate() {
        assert!((x[k] - want).abs() < 1e-3, "node {k} = {}", x[k]);
    }
    // The first basis vector sits on the diagonal entry 3: it carries the mass.
    assert!(w[3] > 0.99 && w[0] < 1e-3 && w[1] < 1e-3 && w[2] < 1e-3 && w[4] < 1e-3);
    let sum: f64 = w.iter().sum();
    assert!((sum - 1.0).abs() < 1e-12);
}

#[test]
fn equal_diagonal_with_coupling_is_sorted() {
    let (x, w) = solve(&[1.0, 1.0, 1.0], &[2.0, 1.0, 1.0]).unwrap();
    assert!(x.windows(2).all(|p| p[0] < p[1]));
    assert!(close(x[1], 1.0));
    let sum: f64 = w.iter().sum();
    assert!(close(sum, 2.0));
}

#[test]
fn tiny_coupling_deflates() {
    let (x, w) = solve(&[0.0, 1.0], &[1.0, 1e-40]).unwrap();
    assert!(close(x[0], 0.0) && close(x[1], 1.0));
    assert!(w[0] > 0.0 && w[1] > 0.0);
}

#[test]
fn unrepresentable_weight_is_reported() {
    let r = solve(&[0.0, 0.0], &[5e-324, 1.0]);
    assert!(matches!(r, Err(Error::NoConvergence { .. })), "{r:?}");
}

#[test]
fn overflow_is_reported() {
    let big = f64::MAX;
    for alpha in [[big, -big], [-big, big], [big, big]] {
        let r = solve(&alpha, &[1.0, big]);
        assert!(
            matches!(r, Err(Error::NoConvergence { .. })),
            "{alpha:?}: {r:?}"
        );
    }
}
