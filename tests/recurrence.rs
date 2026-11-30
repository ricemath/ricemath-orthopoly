//! Recurrence coefficients and tables replay both fixture types and input errors.

mod common;

use ricemath_orthopoly::recurrence::{recurrence_coefficients, recurrence_table};

#[test]
fn coefficients_replay_f64() {
    let r = common::tables::replay_recurrence::<f64, _>(recurrence_coefficients);
    assert_eq!(r, 1533);
}

#[test]
fn coefficients_replay_f32() {
    let r = common::tables::replay_recurrence::<f32, _>(recurrence_coefficients);
    assert_eq!(r, 1533);
}

#[test]
fn table_replays_f64() {
    let r = common::tables::replay_recurrence_table::<f64, _>(recurrence_table);
    assert_eq!(r, 1430);
}

#[test]
fn table_replays_f32() {
    let r = common::tables::replay_recurrence_table::<f32, _>(recurrence_table);
    assert_eq!(r, 1430);
}

#[test]
fn validation_order_preserves_output_on_error() {
    use ricemath_orthopoly::{Error, Family, MAX_ORDER};

    let invalid = Family::Laguerre { alpha: -1.0_f64 };
    assert!(matches!(
        recurrence_coefficients(invalid, MAX_ORDER + 1),
        Err(Error::OrderTooLarge { name: "k", .. })
    ));
    assert_eq!(
        recurrence_table(invalid, &mut [], &mut [0.0]),
        Err(Error::EmptySlice { name: "alpha" })
    );
    let (mut alpha, mut beta) = ([7.0; 3], [9.0; 2]);
    assert!(matches!(
        recurrence_table(invalid, &mut alpha, &mut beta),
        Err(Error::LengthMismatch { name: "beta", .. })
    ));
    assert_eq!(alpha, [7.0; 3]);
    assert_eq!(beta, [9.0; 2]);
    let mut beta = [9.0; 3];
    assert!(matches!(
        recurrence_table(invalid, &mut alpha, &mut beta),
        Err(Error::InvalidInput { name: "alpha", .. })
    ));
    assert_eq!(alpha, [7.0; 3]);
    assert_eq!(beta, [9.0; 3]);
}
