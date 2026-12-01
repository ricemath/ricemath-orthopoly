//! `chebyshev_t` and `chebyshev_u` (value, derivative and fill forms) against every fixture
//! row (routes O, X and P; see `tests/common/eval.rs`).
#![expect(
    clippy::cast_precision_loss,
    reason = "lint standard v1 baseline: refactory clears it"
)]

mod common;

use ricemath_orthopoly::chebyshev::{
    chebyshev_t, chebyshev_t_all, chebyshev_t_with_derivative, chebyshev_u, chebyshev_u_all,
    chebyshev_u_with_derivative,
};

#[test]
fn chebyshev_t_replays_the_fixtures() {
    let r = common::eval::replay::<f64, _>("chebyshev_t", |n, _, _, x| chebyshev_t(n, x));
    assert_eq!((r.rows, r.error_rows), (216, 4));
    let r = common::eval::replay::<f32, _>("chebyshev_t", |n, _, _, x| chebyshev_t(n, x));
    assert_eq!((r.rows, r.error_rows, r.infinite_rows), (215, 4, 5));
    eprintln!("chebyshev_t f32: {r:?}");
    let r = common::eval::replay_with_derivative::<f64, _>("chebyshev_t", |n, _, _, x| {
        chebyshev_t_with_derivative(n, x)
    });
    assert_eq!(r.rows, 216);
    let r = common::eval::replay_with_derivative::<f32, _>("chebyshev_t", |n, _, _, x| {
        chebyshev_t_with_derivative(n, x)
    });
    assert_eq!(r.rows, 215);
    let r =
        common::eval::replay_all::<f64, _>("chebyshev_t", |_, _, x, out| chebyshev_t_all(x, out));
    assert_eq!(r.rows, 216);
    let r =
        common::eval::replay_all::<f32, _>("chebyshev_t", |_, _, x, out| chebyshev_t_all(x, out));
    assert_eq!(r.rows, 215);
}

#[test]
fn chebyshev_u_replays_the_fixtures() {
    let r = common::eval::replay::<f64, _>("chebyshev_u", |n, _, _, x| chebyshev_u(n, x));
    assert_eq!((r.rows, r.error_rows), (216, 4));
    let r = common::eval::replay::<f32, _>("chebyshev_u", |n, _, _, x| chebyshev_u(n, x));
    assert_eq!((r.rows, r.error_rows, r.infinite_rows), (215, 4, 5));
    let r = common::eval::replay_with_derivative::<f64, _>("chebyshev_u", |n, _, _, x| {
        chebyshev_u_with_derivative(n, x)
    });
    assert_eq!(r.rows, 216);
    let r = common::eval::replay_with_derivative::<f32, _>("chebyshev_u", |n, _, _, x| {
        chebyshev_u_with_derivative(n, x)
    });
    assert_eq!(r.rows, 215);
    eprintln!("chebyshev_u f32 derivative form: {r:?}");
    let r =
        common::eval::replay_all::<f64, _>("chebyshev_u", |_, _, x, out| chebyshev_u_all(x, out));
    assert_eq!(r.rows, 216);
    let r =
        common::eval::replay_all::<f32, _>("chebyshev_u", |_, _, x, out| chebyshev_u_all(x, out));
    assert_eq!(r.rows, 215);
}

/// Route P: `T_n'(x) = n U_{n-1}(x)` (DLMF 18.9.21), within `16 * (n + 1) * eps * n * (n + 1)`
/// on `[-1, 1]` (where `|U_{n-1}| <= n`).
#[test]
fn derivative_of_t_is_n_times_u() {
    for n in 1..80_usize {
        for i in 0..=64 {
            let x = -1.0 + f64::from(i) / 32.0;
            let (_, d) = chebyshev_t_with_derivative(n, x).unwrap();
            let u = chebyshev_u(n - 1, x).unwrap();
            let nf = n as f64;
            let tol = 16.0 * (nf + 1.0) * f64::EPSILON * nf * (nf + 1.0);
            assert!(
                (d - nf * u).abs() <= tol,
                "n = {n}, x = {x}: {d} vs {}",
                nf * u
            );
        }
    }
}
