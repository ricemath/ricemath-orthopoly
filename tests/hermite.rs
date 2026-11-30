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
    assert_eq!((r.rows, r.error_rows, r.infinite_rows), (110, 4, 2));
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
    assert_eq!((r.rows, r.error_rows, r.infinite_rows), (94, 4, 7));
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
    assert_eq!((r.rows, r.error_rows, r.infinite_rows), (110, 4, 2));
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
    assert_eq!((r.rows, r.error_rows, r.infinite_rows), (99, 4, 4));
}
