//! Hermite value, derivative and fill replay tests (routes O, X and P).

mod common;

use ricemath_orthopoly::hermite::{
    hermite_h, hermite_h_all, hermite_h_with_derivative, hermite_he, hermite_he_all,
    hermite_he_with_derivative,
};

#[test]
fn hermite_h_value_replays_f64_fixtures() {
    let r = common::eval::replay::<f64, _>("hermite_h", |n, _, _, x| hermite_h(n, x));
    assert_eq!((r.rows, r.error_rows, r.infinite_rows), (110, 4, 2));
}

#[test]
fn hermite_h_with_derivative_replays_f64_fixtures() {
    let r = common::eval::replay_with_derivative::<f64, _>("hermite_h", |n, _, _, x| {
        hermite_h_with_derivative(n, x)
    });
    assert_eq!((r.rows, r.error_rows, r.infinite_rows), (110, 4, 2));
}

#[test]
fn hermite_h_all_replays_f64_fixtures() {
    let r = common::eval::replay_all::<f64, _>("hermite_h", |_, _, x, out| hermite_h_all(x, out));
    assert_eq!((r.rows, r.error_rows, r.infinite_rows), (110, 3, 2));
}

#[test]
fn hermite_h_value_replays_f32_fixtures() {
    let r = common::eval::replay::<f32, _>("hermite_h", |n, _, _, x| hermite_h(n, x));
    assert_eq!((r.rows, r.error_rows, r.infinite_rows), (94, 4, 7));
}

#[test]
fn hermite_h_with_derivative_replays_f32_fixtures() {
    let r = common::eval::replay_with_derivative::<f32, _>("hermite_h", |n, _, _, x| {
        hermite_h_with_derivative(n, x)
    });
    assert_eq!((r.rows, r.error_rows, r.infinite_rows), (94, 4, 7));
}

#[test]
fn hermite_h_all_replays_f32_fixtures() {
    let r = common::eval::replay_all::<f32, _>("hermite_h", |_, _, x, out| hermite_h_all(x, out));
    assert_eq!((r.rows, r.error_rows, r.infinite_rows), (94, 3, 7));
}

#[test]
fn hermite_he_value_replays_f64_fixtures() {
    let r = common::eval::replay::<f64, _>("hermite_he", |n, _, _, x| hermite_he(n, x));
    assert_eq!((r.rows, r.error_rows, r.infinite_rows), (110, 4, 2));
}

#[test]
fn hermite_he_with_derivative_replays_f64_fixtures() {
    let r = common::eval::replay_with_derivative::<f64, _>("hermite_he", |n, _, _, x| {
        hermite_he_with_derivative(n, x)
    });
    assert_eq!((r.rows, r.error_rows, r.infinite_rows), (110, 4, 2));
}

#[test]
fn hermite_he_all_replays_f64_fixtures() {
    let r = common::eval::replay_all::<f64, _>("hermite_he", |_, _, x, out| hermite_he_all(x, out));
    assert_eq!((r.rows, r.error_rows, r.infinite_rows), (110, 3, 2));
}

#[test]
fn hermite_he_value_replays_f32_fixtures() {
    let r = common::eval::replay::<f32, _>("hermite_he", |n, _, _, x| hermite_he(n, x));
    assert_eq!((r.rows, r.error_rows, r.infinite_rows), (99, 4, 4));
}

#[test]
fn hermite_he_with_derivative_replays_f32_fixtures() {
    let r = common::eval::replay_with_derivative::<f32, _>("hermite_he", |n, _, _, x| {
        hermite_he_with_derivative(n, x)
    });
    assert_eq!((r.rows, r.error_rows, r.infinite_rows), (99, 4, 4));
}

#[test]
fn hermite_he_all_replays_f32_fixtures() {
    let r = common::eval::replay_all::<f32, _>("hermite_he", |_, _, x, out| hermite_he_all(x, out));
    assert_eq!((r.rows, r.error_rows, r.infinite_rows), (99, 3, 4));
}

#[test]
fn validation_order_and_unchanged_output() {
    use ricemath_orthopoly::{Error, MAX_ORDER};

    for value in [hermite_h::<f64>, hermite_he::<f64>] {
        assert!(matches!(
            value(MAX_ORDER + 1, f64::NAN),
            Err(Error::OrderTooLarge { name: "n", .. })
        ));
    }
    for derivative in [
        hermite_h_with_derivative::<f64>,
        hermite_he_with_derivative::<f64>,
    ] {
        assert!(matches!(
            derivative(MAX_ORDER + 1, f64::NAN),
            Err(Error::OrderTooLarge { name: "n", .. })
        ));
    }
    for fill in [hermite_h_all::<f64>, hermite_he_all::<f64>] {
        assert_eq!(
            fill(f64::NAN, &mut []),
            Err(Error::EmptySlice { name: "out" })
        );
        let mut out = [7.0; 3];
        assert!(matches!(
            fill(f64::INFINITY, &mut out),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert_eq!(out, [7.0; 3]);
    }
}
