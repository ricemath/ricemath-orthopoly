mod common;

use ricemath_orthopoly::series::{chebyshev_series, legendre_series};

#[test]
fn chebyshev_series_replays_the_fixtures() {
    assert_eq!(
        common::tables::replay_series::<f64, _>("chebyshev_series", chebyshev_series),
        140
    );
    assert_eq!(
        common::tables::replay_series::<f32, _>("chebyshev_series", chebyshev_series),
        140
    );
}

#[test]
fn legendre_series_replays_the_fixtures() {
    assert_eq!(
        common::tables::replay_series::<f64, _>("legendre_series", legendre_series),
        140
    );
    assert_eq!(
        common::tables::replay_series::<f32, _>("legendre_series", legendre_series),
        140
    );
}
