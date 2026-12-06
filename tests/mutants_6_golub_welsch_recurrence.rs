//! Boundary checks for `gauss_from_recurrence` and `recurrence_table`.
//! Reference values come from exact mathematics: the Legendre rule is symmetric,
//! its weights sum to 2 and its nodes are strictly increasing.

use ricemath_orthopoly::{Family, gauss_from_recurrence, recurrence_table};

#[test]
fn legendre_rule_is_sorted_symmetric_and_has_mass_two() {
    const N: usize = 7;
    let (mut alpha, mut beta) = ([0.0_f64; N], [0.0_f64; N]);
    recurrence_table(Family::Legendre, &mut alpha, &mut beta).unwrap();
    let (mut x, mut w, mut work) = ([0.0_f64; N], [0.0_f64; N], [0.0_f64; N]);
    gauss_from_recurrence(&alpha, &beta, &mut x, &mut w, &mut work).unwrap();
    for i in 1..N {
        assert!(x[i - 1] < x[i], "nodes strictly increasing at {i}");
    }
    for i in 0..N {
        assert!((x[i] + x[N - 1 - i]).abs() < 1e-13, "node symmetry at {i}");
        assert!(
            (w[i] - w[N - 1 - i]).abs() < 1e-13,
            "weight symmetry at {i}"
        );
    }
    assert!(x[N / 2].abs() < 1e-14);
    let sum: f64 = w.iter().sum();
    assert!((sum - 2.0).abs() < 1e-13);
}

#[test]
fn chebyshev_t_table_has_exact_quarter_entries() {
    let (mut alpha, mut beta) = ([1.0_f64; 5], [0.0_f64; 5]);
    recurrence_table(Family::ChebyshevT, &mut alpha, &mut beta).unwrap();
    assert_eq!(alpha, [0.0; 5]);
    assert_eq!(beta[0], core::f64::consts::PI);
    assert_eq!(beta[1], 0.5);
    assert_eq!(beta[2..], [0.25; 3]);
}
