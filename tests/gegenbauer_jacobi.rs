//! Gegenbauer and Jacobi replay tests for all forms and both types (routes O, X and P).

mod common;

use ricemath_orthopoly::gegenbauer::{
    gegenbauer_c, gegenbauer_c_all, gegenbauer_c_with_derivative,
};
use ricemath_orthopoly::jacobi::{jacobi_p, jacobi_p_all, jacobi_p_with_derivative};

#[test]
fn gegenbauer_c_replays_f64() {
    let r = common::eval::replay::<f64, _>("gegenbauer_c", |n, a, _, x| gegenbauer_c(n, a, x));
    assert_eq!((r.rows, r.error_rows), (1080, 8));
}

#[test]
fn gegenbauer_c_with_derivative_replays_f64() {
    let r = common::eval::replay_with_derivative::<f64, _>("gegenbauer_c", |n, a, _, x| {
        gegenbauer_c_with_derivative(n, a, x)
    });
    assert_eq!((r.rows, r.error_rows), (1080, 8));
}

#[test]
fn gegenbauer_c_all_replays_f64() {
    let r = common::eval::replay_all::<f64, _>("gegenbauer_c", |a, _, x, out| {
        gegenbauer_c_all(a, x, out)
    });
    assert_eq!((r.rows, r.error_rows), (1080, 7));
}

#[test]
fn gegenbauer_c_replays_f32() {
    let r = common::eval::replay::<f32, _>("gegenbauer_c", |n, a, _, x| gegenbauer_c(n, a, x));
    assert_eq!((r.rows, r.error_rows), (1079, 8));
}

#[test]
fn gegenbauer_c_with_derivative_replays_f32() {
    let r = common::eval::replay_with_derivative::<f32, _>("gegenbauer_c", |n, a, _, x| {
        gegenbauer_c_with_derivative(n, a, x)
    });
    assert_eq!((r.rows, r.error_rows), (1079, 8));
}

#[test]
fn gegenbauer_c_all_replays_f32() {
    let r = common::eval::replay_all::<f32, _>("gegenbauer_c", |a, _, x, out| {
        gegenbauer_c_all(a, x, out)
    });
    assert_eq!((r.rows, r.error_rows), (1079, 7));
}

#[test]
fn jacobi_p_replays_f64() {
    let r = common::eval::replay::<f64, _>("jacobi_p", |n, a, b, x| jacobi_p(n, a, b, x));
    assert_eq!((r.rows, r.error_rows), (1296, 8));
}

#[test]
fn jacobi_p_with_derivative_replays_f64() {
    let r = common::eval::replay_with_derivative::<f64, _>("jacobi_p", |n, a, b, x| {
        jacobi_p_with_derivative(n, a, b, x)
    });
    assert_eq!((r.rows, r.error_rows), (1296, 8));
}

#[test]
fn jacobi_p_all_replays_f64() {
    let r =
        common::eval::replay_all::<f64, _>("jacobi_p", |a, b, x, out| jacobi_p_all(a, b, x, out));
    assert_eq!((r.rows, r.error_rows), (1296, 7));
}

#[test]
fn jacobi_p_replays_f32() {
    let r = common::eval::replay::<f32, _>("jacobi_p", |n, a, b, x| jacobi_p(n, a, b, x));
    assert_eq!((r.rows, r.error_rows), (1295, 8));
}

#[test]
fn jacobi_p_with_derivative_replays_f32() {
    let r = common::eval::replay_with_derivative::<f32, _>("jacobi_p", |n, a, b, x| {
        jacobi_p_with_derivative(n, a, b, x)
    });
    assert_eq!((r.rows, r.error_rows), (1295, 8));
}

#[test]
fn jacobi_p_all_replays_f32() {
    let r =
        common::eval::replay_all::<f32, _>("jacobi_p", |a, b, x, out| jacobi_p_all(a, b, x, out));
    assert_eq!((r.rows, r.error_rows), (1295, 7));
}
