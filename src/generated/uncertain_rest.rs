// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Forms with uncertainty that are written from the plain functions by a tool.
use crate::Float;
use crate::assoc_legendre::Phase;
use crate::numeric_slope::std_devs;
use crate::uncertain::UncertainError;
use crate::zernike::Normalisation;
use num_core::measured::{Measured, Uncertain};

/// [`assoc_legendre_p`](crate::assoc_legendre::assoc_legendre_p) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite
/// or is different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orthopoly::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orthopoly::uncertain_rest::assoc_legendre_p_u(3, 1, m(0.3, 0.001), ricemath_orthopoly::assoc_legendre::Phase::CondonShortley).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn assoc_legendre_p_u<T: Float>(
    l: usize,
    m: usize,
    x: Measured<T>,
    phase: Phase,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::assoc_legendre::assoc_legendre_p(l, m, x.value(), phase)?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| {
            crate::assoc_legendre::assoc_legendre_p::<f64>(l, m, *x, phase)
                .ok()
                .map(|r| [r])
        },
        &["x"],
        &[x.value().to_f64()],
        &[x.std_dev().to_f64()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`assoc_legendre_p_orthonormal`](crate::assoc_legendre::assoc_legendre_p_orthonormal) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite
/// or is different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orthopoly::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orthopoly::uncertain_rest::assoc_legendre_p_orthonormal_u(3, 1, m(0.3, 0.001), ricemath_orthopoly::assoc_legendre::Phase::Omitted).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn assoc_legendre_p_orthonormal_u<T: Float>(
    l: usize,
    m: usize,
    x: Measured<T>,
    phase: Phase,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::assoc_legendre::assoc_legendre_p_orthonormal(l, m, x.value(), phase)?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| {
            crate::assoc_legendre::assoc_legendre_p_orthonormal::<f64>(l, m, *x, phase)
                .ok()
                .map(|r| [r])
        },
        &["x"],
        &[x.value().to_f64()],
        &[x.std_dev().to_f64()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`assoc_legendre_p_schmidt`](crate::assoc_legendre::assoc_legendre_p_schmidt) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite
/// or is different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orthopoly::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orthopoly::uncertain_rest::assoc_legendre_p_schmidt_u(3, 1, m(0.3, 0.001), ricemath_orthopoly::assoc_legendre::Phase::Omitted).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn assoc_legendre_p_schmidt_u<T: Float>(
    l: usize,
    m: usize,
    x: Measured<T>,
    phase: Phase,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::assoc_legendre::assoc_legendre_p_schmidt(l, m, x.value(), phase)?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| {
            crate::assoc_legendre::assoc_legendre_p_schmidt::<f64>(l, m, *x, phase)
                .ok()
                .map(|r| [r])
        },
        &["x"],
        &[x.value().to_f64()],
        &[x.std_dev().to_f64()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`assoc_legendre_p_with_dtheta`](crate::assoc_legendre::assoc_legendre_p_with_dtheta) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite
/// or is different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orthopoly::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orthopoly::uncertain_rest::assoc_legendre_p_with_dtheta_u(3, 1, m(0.9, 0.005), ricemath_orthopoly::assoc_legendre::Phase::CondonShortley).unwrap();
/// assert!(r[0].std_dev >= 0.0);
/// ```
pub fn assoc_legendre_p_with_dtheta_u<T: Float>(
    l: usize,
    m: usize,
    theta: Measured<T>,
    phase: Phase,
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let (p0, p1) = crate::assoc_legendre::assoc_legendre_p_with_dtheta(l, m, theta.value(), phase)?;
    let plain_result = [p0, p1];
    let (spread, warning) = std_devs(
        |[theta]: &[f64; 1]| {
            crate::assoc_legendre::assoc_legendre_p_with_dtheta::<f64>(l, m, *theta, phase)
                .ok()
                .map(|(a, b)| [a, b])
        },
        &["theta"],
        &[theta.value().to_f64()],
        &[theta.std_dev().to_f64()],
    )?;
    let mut out = [Uncertain {
        value: T::from_f64(0.0),
        std_dev: T::from_f64(0.0),
        warning,
    }; 2];
    for ((o, v), d) in out.iter_mut().zip(plain_result).zip(spread) {
        o.value = v;
        o.std_dev = T::from_f64(d);
    }
    Ok(out)
}

/// [`assoc_legendre_p_orthonormal_with_dtheta`](crate::assoc_legendre::assoc_legendre_p_orthonormal_with_dtheta) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite
/// or is different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orthopoly::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orthopoly::uncertain_rest::assoc_legendre_p_orthonormal_with_dtheta_u(3, 1, m(0.9, 0.005), ricemath_orthopoly::assoc_legendre::Phase::Omitted).unwrap();
/// assert!(r[0].std_dev >= 0.0);
/// ```
pub fn assoc_legendre_p_orthonormal_with_dtheta_u<T: Float>(
    l: usize,
    m: usize,
    theta: Measured<T>,
    phase: Phase,
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let (p0, p1) = crate::assoc_legendre::assoc_legendre_p_orthonormal_with_dtheta(
        l,
        m,
        theta.value(),
        phase,
    )?;
    let plain_result = [p0, p1];
    let (spread, warning) = std_devs(
        |[theta]: &[f64; 1]| {
            crate::assoc_legendre::assoc_legendre_p_orthonormal_with_dtheta::<f64>(
                l, m, *theta, phase,
            )
            .ok()
            .map(|(a, b)| [a, b])
        },
        &["theta"],
        &[theta.value().to_f64()],
        &[theta.std_dev().to_f64()],
    )?;
    let mut out = [Uncertain {
        value: T::from_f64(0.0),
        std_dev: T::from_f64(0.0),
        warning,
    }; 2];
    for ((o, v), d) in out.iter_mut().zip(plain_result).zip(spread) {
        o.value = v;
        o.std_dev = T::from_f64(d);
    }
    Ok(out)
}

/// [`assoc_legendre_p_schmidt_with_dtheta`](crate::assoc_legendre::assoc_legendre_p_schmidt_with_dtheta) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite
/// or is different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orthopoly::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orthopoly::uncertain_rest::assoc_legendre_p_schmidt_with_dtheta_u(3, 1, m(0.9, 0.005), ricemath_orthopoly::assoc_legendre::Phase::Omitted).unwrap();
/// assert!(r[0].std_dev >= 0.0);
/// ```
pub fn assoc_legendre_p_schmidt_with_dtheta_u<T: Float>(
    l: usize,
    m: usize,
    theta: Measured<T>,
    phase: Phase,
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let (p0, p1) =
        crate::assoc_legendre::assoc_legendre_p_schmidt_with_dtheta(l, m, theta.value(), phase)?;
    let plain_result = [p0, p1];
    let (spread, warning) = std_devs(
        |[theta]: &[f64; 1]| {
            crate::assoc_legendre::assoc_legendre_p_schmidt_with_dtheta::<f64>(l, m, *theta, phase)
                .ok()
                .map(|(a, b)| [a, b])
        },
        &["theta"],
        &[theta.value().to_f64()],
        &[theta.std_dev().to_f64()],
    )?;
    let mut out = [Uncertain {
        value: T::from_f64(0.0),
        std_dev: T::from_f64(0.0),
        warning,
    }; 2];
    for ((o, v), d) in out.iter_mut().zip(plain_result).zip(spread) {
        o.value = v;
        o.std_dev = T::from_f64(d);
    }
    Ok(out)
}

/// [`complex_spherical_harmonic`](crate::assoc_legendre::complex_spherical_harmonic) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite
/// or is different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orthopoly::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orthopoly::uncertain_rest::complex_spherical_harmonic_u(3, 1, m(0.9, 0.005), m(0.4, 0.005), ricemath_orthopoly::assoc_legendre::Phase::CondonShortley).unwrap();
/// assert!(r[0].std_dev >= 0.0);
/// ```
pub fn complex_spherical_harmonic_u<T: Float>(
    l: usize,
    m: isize,
    theta: Measured<T>,
    phi: Measured<T>,
    phase: Phase,
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let (p0, p1) =
        crate::assoc_legendre::complex_spherical_harmonic(l, m, theta.value(), phi.value(), phase)?;
    let plain_result = [p0, p1];
    let (spread, warning) = std_devs(
        |[theta, phi]: &[f64; 2]| {
            crate::assoc_legendre::complex_spherical_harmonic::<f64>(l, m, *theta, *phi, phase)
                .ok()
                .map(|(a, b)| [a, b])
        },
        &["theta", "phi"],
        &[theta.value().to_f64(), phi.value().to_f64()],
        &[theta.std_dev().to_f64(), phi.std_dev().to_f64()],
    )?;
    let mut out = [Uncertain {
        value: T::from_f64(0.0),
        std_dev: T::from_f64(0.0),
        warning,
    }; 2];
    for ((o, v), d) in out.iter_mut().zip(plain_result).zip(spread) {
        o.value = v;
        o.std_dev = T::from_f64(d);
    }
    Ok(out)
}

/// [`real_spherical_harmonic`](crate::assoc_legendre::real_spherical_harmonic) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite
/// or is different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orthopoly::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orthopoly::uncertain_rest::real_spherical_harmonic_u(3, 1, m(0.9, 0.005), m(0.4, 0.005), ricemath_orthopoly::assoc_legendre::Phase::CondonShortley).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn real_spherical_harmonic_u<T: Float>(
    l: usize,
    m: isize,
    theta: Measured<T>,
    phi: Measured<T>,
    phase: Phase,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result =
        crate::assoc_legendre::real_spherical_harmonic(l, m, theta.value(), phi.value(), phase)?;
    let (spread, warning) = std_devs(
        |[theta, phi]: &[f64; 2]| {
            crate::assoc_legendre::real_spherical_harmonic::<f64>(l, m, *theta, *phi, phase)
                .ok()
                .map(|r| [r])
        },
        &["theta", "phi"],
        &[theta.value().to_f64(), phi.value().to_f64()],
        &[theta.std_dev().to_f64(), phi.std_dev().to_f64()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`chebyshev_u`](crate::chebyshev::chebyshev_u) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite
/// or is different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orthopoly::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orthopoly::uncertain_rest::chebyshev_u_u(4, m(0.3, 0.001)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn chebyshev_u_u<T: Float>(n: usize, x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::chebyshev::chebyshev_u(n, x.value())?;
    let (spread, warning) = std_devs(
        |[x]: &[f64; 1]| {
            crate::chebyshev::chebyshev_u::<f64>(n, *x)
                .ok()
                .map(|r| [r])
        },
        &["x"],
        &[x.value().to_f64()],
        &[x.std_dev().to_f64()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`zernike_radial`](crate::zernike::zernike_radial) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite
/// or is different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orthopoly::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orthopoly::uncertain_rest::zernike_radial_u(4, 2, m(0.6, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn zernike_radial_u<T: Float>(
    n: usize,
    m: isize,
    rho: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::zernike::zernike_radial(n, m, rho.value())?;
    let (spread, warning) = std_devs(
        |[rho]: &[f64; 1]| {
            crate::zernike::zernike_radial::<f64>(n, m, *rho)
                .ok()
                .map(|r| [r])
        },
        &["rho"],
        &[rho.value().to_f64()],
        &[rho.std_dev().to_f64()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}

/// [`zernike_radial_with_derivative`](crate::zernike::zernike_radial_with_derivative) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite
/// or is different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orthopoly::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orthopoly::uncertain_rest::zernike_radial_with_derivative_u(4, 2, m(0.6, 0.002)).unwrap();
/// assert!(r[0].std_dev >= 0.0);
/// ```
pub fn zernike_radial_with_derivative_u<T: Float>(
    n: usize,
    m: isize,
    rho: Measured<T>,
) -> Result<[Uncertain<T>; 2], UncertainError> {
    let (p0, p1) = crate::zernike::zernike_radial_with_derivative(n, m, rho.value())?;
    let plain_result = [p0, p1];
    let (spread, warning) = std_devs(
        |[rho]: &[f64; 1]| {
            crate::zernike::zernike_radial_with_derivative::<f64>(n, m, *rho)
                .ok()
                .map(|(a, b)| [a, b])
        },
        &["rho"],
        &[rho.value().to_f64()],
        &[rho.std_dev().to_f64()],
    )?;
    let mut out = [Uncertain {
        value: T::from_f64(0.0),
        std_dev: T::from_f64(0.0),
        warning,
    }; 2];
    for ((o, v), d) in out.iter_mut().zip(plain_result).zip(spread) {
        o.value = v;
        o.std_dev = T::from_f64(d);
    }
    Ok(out)
}

/// [`zernike`](crate::zernike::zernike) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite
/// or is different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orthopoly::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orthopoly::uncertain_rest::zernike_u(4, 2, m(0.6, 0.002), m(0.5, 0.002), ricemath_orthopoly::zernike::Normalisation::Unit).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn zernike_u<T: Float>(
    n: usize,
    m: isize,
    rho: Measured<T>,
    theta: Measured<T>,
    norm: Normalisation,
) -> Result<Uncertain<T>, UncertainError> {
    let plain_result = crate::zernike::zernike(n, m, rho.value(), theta.value(), norm)?;
    let (spread, warning) = std_devs(
        |[rho, theta]: &[f64; 2]| {
            crate::zernike::zernike::<f64>(n, m, *rho, *theta, norm)
                .ok()
                .map(|r| [r])
        },
        &["rho", "theta"],
        &[rho.value().to_f64(), theta.value().to_f64()],
        &[rho.std_dev().to_f64(), theta.std_dev().to_f64()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: T::from_f64(d),
        warning,
    })
}
