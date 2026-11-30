mod common;

use ricemath_orthopoly::Float;
use ricemath_orthopoly::discrete::{lanczos, stieltjes};

#[test]
fn stieltjes_replays_the_fixtures() {
    assert_eq!(
        common::tables::replay_discrete::<f64, _>("stieltjes", |x, w, a, b| {
            let mut work = vec![f64::ZERO; 2 * x.len()];
            stieltjes(x, w, a, b, &mut work)
        }),
        1300
    );
    assert_eq!(
        common::tables::replay_discrete::<f32, _>("stieltjes", |x, w, a, b| {
            let mut work = vec![f32::ZERO; 2 * x.len()];
            stieltjes(x, w, a, b, &mut work)
        }),
        1300
    );
}

#[test]
fn lanczos_replays_the_fixtures() {
    assert_eq!(
        common::tables::replay_discrete::<f64, _>("lanczos", |x, w, a, b| {
            let mut work = vec![f64::ZERO; 2 * x.len()];
            lanczos(x, w, a, b, &mut work)
        }),
        1300
    );
    assert_eq!(
        common::tables::replay_discrete::<f32, _>("lanczos", |x, w, a, b| {
            let mut work = vec![f32::ZERO; 2 * x.len()];
            lanczos(x, w, a, b, &mut work)
        }),
        1300
    );
}
