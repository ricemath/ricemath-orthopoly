mod common;

use ricemath_orthopoly::laguerre::{
    gen_laguerre_l, gen_laguerre_l_all, gen_laguerre_l_with_derivative, laguerre_l, laguerre_l_all,
    laguerre_l_with_derivative,
};

#[test]
fn laguerre_l_value_replays_f64() {
    let r = common::eval::replay::<f64, _>("laguerre_l", |n, _, _, x| laguerre_l(n, x));
    assert_eq!((r.rows, r.error_rows), (144, 4));
}

#[test]
fn laguerre_l_with_derivative_replays_f64() {
    let r = common::eval::replay_with_derivative::<f64, _>("laguerre_l", |n, _, _, x| {
        laguerre_l_with_derivative(n, x)
    });
    assert_eq!((r.rows, r.error_rows), (144, 4));
}

#[test]
fn laguerre_l_all_replays_f64() {
    let r = common::eval::replay_all::<f64, _>("laguerre_l", |_, _, x, out| laguerre_l_all(x, out));
    assert_eq!((r.rows, r.error_rows), (144, 3));
}

#[test]
fn laguerre_l_value_replays_f32() {
    let r = common::eval::replay::<f32, _>("laguerre_l", |n, _, _, x| laguerre_l(n, x));
    assert_eq!((r.rows, r.error_rows), (143, 4));
}

#[test]
fn laguerre_l_with_derivative_replays_f32() {
    let r = common::eval::replay_with_derivative::<f32, _>("laguerre_l", |n, _, _, x| {
        laguerre_l_with_derivative(n, x)
    });
    assert_eq!((r.rows, r.error_rows), (143, 4));
}

#[test]
fn laguerre_l_all_replays_f32() {
    let r = common::eval::replay_all::<f32, _>("laguerre_l", |_, _, x, out| laguerre_l_all(x, out));
    assert_eq!((r.rows, r.error_rows), (143, 3));
}

#[test]
fn gen_laguerre_l_value_replays_f64() {
    let r = common::eval::replay::<f64, _>("gen_laguerre_l", |n, a, _, x| gen_laguerre_l(n, a, x));
    assert_eq!((r.rows, r.error_rows), (576, 8));
}

#[test]
fn gen_laguerre_l_with_derivative_replays_f64() {
    let r = common::eval::replay_with_derivative::<f64, _>("gen_laguerre_l", |n, a, _, x| {
        gen_laguerre_l_with_derivative(n, a, x)
    });
    assert_eq!((r.rows, r.error_rows), (576, 8));
}

#[test]
fn gen_laguerre_l_all_replays_f64() {
    let r = common::eval::replay_all::<f64, _>("gen_laguerre_l", |a, _, x, out| {
        gen_laguerre_l_all(a, x, out)
    });
    assert_eq!((r.rows, r.error_rows), (576, 7));
}

#[test]
fn gen_laguerre_l_value_replays_f32() {
    let r = common::eval::replay::<f32, _>("gen_laguerre_l", |n, a, _, x| gen_laguerre_l(n, a, x));
    assert_eq!((r.rows, r.error_rows), (572, 8));
}

#[test]
fn gen_laguerre_l_with_derivative_replays_f32() {
    let r = common::eval::replay_with_derivative::<f32, _>("gen_laguerre_l", |n, a, _, x| {
        gen_laguerre_l_with_derivative(n, a, x)
    });
    assert_eq!((r.rows, r.error_rows), (572, 8));
}

#[test]
fn gen_laguerre_l_all_replays_f32() {
    let r = common::eval::replay_all::<f32, _>("gen_laguerre_l", |a, _, x, out| {
        gen_laguerre_l_all(a, x, out)
    });
    assert_eq!((r.rows, r.error_rows), (572, 7));
}
