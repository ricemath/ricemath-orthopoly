//! The measured-value types are the shared ones of `ricemath-core`: no conversion is needed.

use num_core::Fraction;
use num_core::measured::Measured as CoreMeasured;
use ricemath_orthopoly::{UncertainError, chebyshev_t_u};

/// Given a shared `Measured`, when it goes into a `_u` function, then it builds with no conversion.
#[test]
fn shared_measured_goes_into_u_function() {
    let x: CoreMeasured<f64> = CoreMeasured::new(0.5, 0.01).unwrap();
    let r = chebyshev_t_u(2, x).unwrap();
    // T2(x) = 2x^2 - 1 = -0.5, slope 4x = 2, so the standard deviation is 2 * 0.01.
    assert_eq!(r.value, -0.5);
    assert!((r.std_dev - 0.02).abs() < 1e-15);
    assert!(r.warning.is_none());
}

/// Given a fraction, when `Measured::from_fraction` makes an input, then it has no uncertainty.
#[test]
fn from_fraction_gives_an_exact_input() {
    let third = Fraction::new(1, 3).unwrap();
    let x = CoreMeasured::<f64>::from_fraction(third).unwrap();
    assert_eq!(x.std_dev(), 0.0);
    let r = chebyshev_t_u(1, x).unwrap();
    assert_eq!(r.std_dev, 0.0);
    assert_eq!(r.value.to_bits(), (1.0_f64 / 3.0).to_bits());
    // The type is also reachable at the public path of this library.
    let _: Option<ricemath_orthopoly::Measured<f64>> =
        ricemath_orthopoly::Measured::from_fraction(Fraction::from_int(2));
}

/// Given `Measured::new(1.0, -1.0)`, when the error goes through `?`, then its text is as before.
#[test]
fn bad_std_dev_text_is_unchanged() {
    fn make() -> Result<CoreMeasured<f64>, UncertainError> {
        Ok(CoreMeasured::new(1.0, -1.0)?)
    }
    let e = make().unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
