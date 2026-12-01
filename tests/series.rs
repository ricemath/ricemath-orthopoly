//! Series fixture replay and input boundary checks for both float types.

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

fn input_boundaries<T: ricemath_orthopoly::Float>() {
    use ricemath_orthopoly::{Error, MAX_ORDER};

    for f in [chebyshev_series::<T>, legendre_series::<T>] {
        assert_eq!(f(&[T::ONE], T::MAX), Ok(T::ONE));
        assert_eq!(f(&[T::ONE, T::ONE], T::from_f64(2.0)), Ok(T::from_f64(3.0)));
        assert_eq!(f(&[T::ONE, T::ONE], -T::TWO), Ok(-T::ONE));
        assert_eq!(f(&[], T::ZERO), Err(Error::EmptySlice { name: "coeffs" }));
        for bad in [T::INFINITY, -T::INFINITY, T::from_f64(f64::NAN)] {
            assert!(matches!(
                f(&[T::ONE, bad], T::ZERO),
                Err(Error::InvalidInput { name: "coeffs", .. })
            ));
            assert!(matches!(
                f(&[T::ONE], bad),
                Err(Error::InvalidInput { name: "x", .. })
            ));
        }
        let mut coeffs = vec![T::ZERO; MAX_ORDER + 1];
        coeffs[0] = T::ONE;
        assert_eq!(f(&coeffs, T::ZERO), Ok(T::ONE));
        coeffs.push(T::ZERO);
        assert_eq!(
            f(&coeffs, T::ZERO),
            Err(Error::OrderTooLarge {
                name: "coeffs",
                value: MAX_ORDER + 1,
                max: MAX_ORDER,
            })
        );
    }
}

#[test]
fn series_accept_finite_inputs_and_check_boundaries() {
    input_boundaries::<f64>();
    input_boundaries::<f32>();
}
