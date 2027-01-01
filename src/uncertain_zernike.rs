//! Form with uncertainty of the Zernike wavefront, written by hand because it takes a list.
//!
//! The coefficients are exact numbers here: the list has any length, and one number for each coefficient
//! would need a list of measured values. `rho` and `theta` are measured and independent.

use crate::Float;
use crate::numeric_slope::std_devs;
use crate::uncertain::UncertainError;
use crate::zernike::{IndexOrder, Normalisation, zernike_wavefront};
use num_core::measured::{Measured, Uncertain};

/// [`zernike_wavefront`] for a measured point: the plain wavefront with its standard deviation. Use it when the
/// point `(rho, theta)` comes from a measurement.
///
/// First-order rule for independent `rho` and `theta`; the slopes are central differences that are
/// checked from both sides. The value is the plain result, bit for bit. The coefficients have no
/// standard deviation. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the two sides.
///
/// # See also
///
/// - [`zernike_wavefront`] for the plain value.
///
/// # Usage
/// ```
/// use ricemath_orthopoly::uncertain::Measured;
/// use ricemath_orthopoly::uncertain_zernike::zernike_wavefront_u;
/// use ricemath_orthopoly::zernike::{IndexOrder, Normalisation};
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let w = zernike_wavefront_u(
///     &[0.0_f64, 0.0, 0.0, 0.0, 0.5],
///     IndexOrder::Osa,
///     Normalisation::Unit,
///     m(0.6, 0.002),
///     m(0.5, 0.002),
/// )
/// .unwrap();
/// assert!(w.std_dev >= 0.0);
/// ```
///
/// # Examples
/// Exact point coordinates add no uncertainty to the wavefront value.
/// ```
/// use ricemath_orthopoly::uncertain::Measured;
/// use ricemath_orthopoly::uncertain_zernike::zernike_wavefront_u;
/// use ricemath_orthopoly::zernike::{IndexOrder, Normalisation, zernike_wavefront};
/// let coeffs = [0.0_f64, 0.0, 0.0, 0.0, 0.5];
/// let rho = Measured::new(0.6, 0.0).unwrap();
/// let theta = Measured::new(0.5, 0.0).unwrap();
/// let result = zernike_wavefront_u(
///     &coeffs, IndexOrder::Osa, Normalisation::Unit, rho, theta,
/// ).unwrap();
/// let plain = zernike_wavefront(
///     &coeffs, IndexOrder::Osa, Normalisation::Unit, rho.value(), theta.value(),
/// ).unwrap();
/// assert_eq!(result.value.to_bits(), plain.to_bits());
/// assert_eq!(result.std_dev, 0.0);
/// ```
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
pub fn zernike_wavefront_u<T: Float>(
    coeffs: &[T],
    order: IndexOrder,
    norm: Normalisation,
    rho: Measured<T>,
    theta: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let value = zernike_wavefront(coeffs, order, norm, rho.value(), theta.value())?;
    let (spread, warning) = std_devs(
        |[r, t]: &[f64; 2]| {
            zernike_wavefront(coeffs, order, norm, T::from_f64(*r), T::from_f64(*t))
                .ok()
                .map(|w| [w.to_f64()])
        },
        &["rho", "theta"],
        &[rho.value().to_f64(), theta.value().to_f64()],
        &[rho.std_dev().to_f64(), theta.std_dev().to_f64()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value,
        std_dev: T::from_f64(d),
        warning,
    })
}
