//! Replay every Laguerre fixture through value, derivative, and fill forms (routes O, X, P).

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

#[test]
fn input_errors_follow_validation_order_and_preserve_output() {
    use ricemath_orthopoly::{Error, MAX_ORDER};

    for result in [
        laguerre_l(MAX_ORDER + 1, f64::NAN),
        laguerre_l_with_derivative(MAX_ORDER + 1, f64::NAN).map(|v| v.0),
        gen_laguerre_l(MAX_ORDER + 1, -1.0, f64::NAN),
        gen_laguerre_l_with_derivative(MAX_ORDER + 1, -1.0, f64::NAN).map(|v| v.0),
    ] {
        assert!(matches!(
            result,
            Err(Error::OrderTooLarge { name: "n", .. })
        ));
    }
    for result in [
        gen_laguerre_l(0, -1.0, f64::NAN),
        gen_laguerre_l_with_derivative(0, -1.0, f64::NAN).map(|v| v.0),
    ] {
        assert!(matches!(
            result,
            Err(Error::InvalidInput { name: "alpha", .. })
        ));
    }
    assert_eq!(
        gen_laguerre_l_all(-1.0, f64::NAN, &mut []),
        Err(Error::EmptySlice { name: "out" })
    );
    assert_eq!(
        laguerre_l_all(f64::NAN, &mut []),
        Err(Error::EmptySlice { name: "out" })
    );
    let mut out = [9.0; 3];
    assert!(matches!(
        gen_laguerre_l_all(-1.0, f64::NAN, &mut out),
        Err(Error::InvalidInput { name: "alpha", .. })
    ));
    assert_eq!(out, [9.0; 3]);
    assert!(gen_laguerre_l_all(0.0, f64::NAN, &mut out).is_err());
    assert_eq!(out, [9.0; 3]);
    assert!(laguerre_l_all(f64::NAN, &mut out).is_err());
    assert_eq!(out, [9.0; 3]);
}
