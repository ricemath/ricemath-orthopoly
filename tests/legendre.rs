//! `legendre_p`, `legendre_p_with_derivative` and `legendre_p_all` against every fixture row
//! (routes O, X and P; see `tests/common/eval.rs`).
#![expect(
    clippy::cast_precision_loss,
    reason = "lint standard v1 baseline: refactory clears it"
)]

mod common;

use ricemath_orthopoly::legendre::{legendre_p, legendre_p_all, legendre_p_with_derivative};

#[test]
fn legendre_p_replays_the_f64_fixtures() {
    let r = common::eval::replay::<f64, _>("legendre_p", |n, _, _, x| legendre_p(n, x));
    assert_eq!((r.rows, r.error_rows, r.infinite_rows), (216, 4, 0));
    eprintln!("legendre_p f64: {r:?}");
}

#[test]
fn legendre_p_replays_the_f32_fixtures() {
    let r = common::eval::replay::<f32, _>("legendre_p", |n, _, _, x| legendre_p(n, x));
    assert_eq!((r.rows, r.error_rows, r.infinite_rows), (216, 4, 5));
    eprintln!("legendre_p f32: {r:?}");
}

#[test]
fn legendre_p_with_derivative_replays_the_fixtures() {
    let r = common::eval::replay_with_derivative::<f64, _>("legendre_p", |n, _, _, x| {
        legendre_p_with_derivative(n, x)
    });
    assert_eq!(r.rows, 216);
    let r = common::eval::replay_with_derivative::<f32, _>("legendre_p", |n, _, _, x| {
        legendre_p_with_derivative(n, x)
    });
    assert_eq!(r.rows, 216);
    eprintln!("legendre_p_with_derivative f32: {r:?}");
}

#[test]
fn legendre_p_all_replays_the_fixtures() {
    let r = common::eval::replay_all::<f64, _>("legendre_p", |_, _, x, out| legendre_p_all(x, out));
    assert_eq!(r.rows, 216);
    let r = common::eval::replay_all::<f32, _>("legendre_p", |_, _, x, out| legendre_p_all(x, out));
    assert_eq!(r.rows, 216);
}

/// Route P: `(1 - x^2) P_n'(x) = n (P_{n-1}(x) - x P_n(x))` (DLMF 18.9.17 with alpha = beta =
/// 0), computed in f64 from the crate's values, within `64 * (n + 1) * eps`.
#[test]
fn derivative_meets_the_derivative_identity() {
    for n in 1..60_usize {
        for i in 0..=40 {
            let x = -1.0 + f64::from(i) / 20.0;
            let (p, d) = legendre_p_with_derivative(n, x).unwrap();
            let q = legendre_p(n - 1, x).unwrap();
            let lhs = (1.0 - x * x) * d;
            let rhs = n as f64 * (q - x * p);
            let tol = 64.0 * (n as f64 + 1.0) * f64::EPSILON * (1.0 + d.abs());
            assert!((lhs - rhs).abs() <= tol, "n = {n}, x = {x}: {lhs} vs {rhs}");
        }
    }
}
