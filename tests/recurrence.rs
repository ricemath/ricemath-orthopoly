mod common;

use ricemath_orthopoly::recurrence::{recurrence_coefficients, recurrence_table};

#[test]
fn coefficients_replay_f64() {
    let r = common::tables::replay_recurrence::<f64, _>(recurrence_coefficients);
    assert_eq!(r.rows, 1533);
}

#[test]
fn coefficients_replay_f32() {
    let r = common::tables::replay_recurrence::<f32, _>(recurrence_coefficients);
    assert_eq!(r.rows, 1533);
}

#[test]
fn table_replays_f64() {
    let r = common::tables::replay_recurrence_table::<f64, _>(recurrence_table);
    assert_eq!(r.rows, 1430);
}

#[test]
fn table_replays_f32() {
    let r = common::tables::replay_recurrence_table::<f32, _>(recurrence_table);
    assert_eq!(r.rows, 1430);
}
