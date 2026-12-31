//! Associated Legendre functions and spherical harmonics at one point.
//!
//! The library `sht` is for whole fields on a sphere; this module is for single points. It gives
//! the associated Legendre function `P_l^m(x)` in three normalisations (plain, orthonormal,
//! Schmidt semi-normalised), each with or without the Condon-Shortley phase, its derivative in
//! the angle (finite at the poles), a call that fills all degrees and orders, and real and
//! complex spherical harmonics.
//!
//! Method (derived from the definition `P_l^m(x) = (1 - x^2)^(m/2) d^m P_l(x) / dx^m`, without
//! the phase `(-1)^m`): the sectorial value `P_m^m = (2m - 1)!! (1 - x^2)^(m/2)`, the step
//! `P_{m+1}^m = (2m + 1) x P_m^m`, and the recurrence in the degree
//! `(l - m) P_l^m = (2l - 1) x P_{l-1}^m - (l + m - 1) P_{l-2}^m`. The recurrence is run on a
//! normalised copy (every term is of size 1 or less), and a power-of-two exponent kept next to
//! the values stops underflow and overflow at high degree. The derivative in the angle comes
//! from the derivative of the same recurrence, so no division by `sin(theta)` is needed.
//! Citation: the method is named only (`read: none`, `locator: missing`); see
//! `spec/assoc_legendre_p.yaml`.
//!
//! Units: `x = cos(theta)` is dimensionless; angles are in radians; `theta` is the colatitude
//! in `[0, pi]` and `phi` is the azimuth (any finite value). Degrees and orders are integers.

use crate::error::{Error, check_finite, check_len, check_order};
use crate::float::Float;

/// Whether the Condon-Shortley phase `(-1)^m` is part of `P_l^m`.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::assoc_legendre::{Phase, assoc_legendre_p};
/// let with = assoc_legendre_p(1, 1, 0.0_f64, Phase::CondonShortley).unwrap();
/// let without = assoc_legendre_p(1, 1, 0.0_f64, Phase::Omitted).unwrap();
/// assert_eq!((with, without), (-1.0, 1.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Include the factor `(-1)^m` (the usual choice in physics).
    CondonShortley,
    /// Leave the factor out (the usual choice in geodesy).
    Omitted,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scheme {
    Plain,
    Ortho,
    Schmidt,
}

const BIG: f64 = 4_294_967_296.0 * 4_294_967_296.0; // 2^64
const SMALL: f64 = 1.0 / BIG; // 2^-64
const HI: f64 = 1_099_511_627_776.0; // 2^40
const LO: f64 = 1.0 / 1_099_511_627_776.0; // 2^-40

fn unscale<T: Float>(v: T, e: i32) -> T {
    let mut v = v;
    let (k, n) = if e > 0 {
        (T::from_f64(SMALL), e)
    } else {
        (T::from_f64(BIG), -e)
    };
    for _ in 0..n.min(40) {
        v = v * k;
    }
    v
}

/// The sectorial value divided by `sin(theta)` (for `m >= 1`), with its power-of-two exponent.
struct Diag<T> {
    v: T,
    e: i32,
}

impl<T: Float> Diag<T> {
    fn new(sc: Scheme) -> Self {
        let v = match sc {
            Scheme::Ortho => T::ONE / (T::from_f64(4.0) * T::PI).sqrt(),
            Scheme::Plain => T::ONE,
            Scheme::Schmidt => T::HALF.sqrt(),
        };
        Self { v, e: 0 }
    }

    fn renorm(&mut self) {
        let (hi, lo) = (T::from_f64(HI), T::from_f64(LO));
        if self.v == T::ZERO {
            return;
        }
        while self.v.abs() < lo {
            self.v = self.v * T::from_f64(BIG);
            self.e += 1;
        }
        while self.v.abs() > hi {
            self.v = self.v * T::from_f64(SMALL);
            self.e -= 1;
        }
    }

    fn next(&mut self, sc: Scheme, m: usize, s: T) {
        let r = if sc == Scheme::Plain {
            T::from_usize(2 * m - 1)
        } else {
            (T::from_usize(2 * m + 1) / T::from_usize(2 * m)).sqrt()
        };
        self.v = self.v * r;
        self.renorm();
        if m >= 2 {
            if s < T::from_f64(LO) && self.v != T::ZERO {
                self.v = self.v * T::from_f64(BIG);
                self.e += 1;
            }
            self.v = self.v * s;
            self.renorm();
        }
    }
}

fn coef<T: Float>(sc: Scheme, l: usize, m: usize) -> (T, T) {
    let (lf, mf) = (T::from_usize(l), T::from_usize(m));
    let l2 = T::from_usize(2 * l);
    if sc == Scheme::Plain {
        let d = lf - mf;
        return ((l2 - T::ONE) / d, (lf + mf - T::ONE) / d);
    }
    // One square root per coefficient keeps the rounding error small (the products are exact
    // for `f64` up to the order limit).
    let a = ((l2 + T::ONE) * (l2 - T::ONE) / ((lf + mf) * (lf - mf))).sqrt();
    let b = ((l2 + T::ONE) * (lf + mf - T::ONE) * (lf - mf - T::ONE)
        / ((l2 - T::from_usize(3)) * (lf + mf) * (lf - mf)))
        .sqrt();
    (a, b)
}

/// Runs the degree recurrence of order `m` from `m` to `l_end`; `sink(l, value, d_theta)`.
fn column<T: Float, F: FnMut(usize, T, T)>(
    sc: Scheme,
    phase: Phase,
    (m, l_end): (usize, usize),
    (x, s): (T, T),
    diag: &Diag<T>,
    mut sink: F,
) {
    let sign = if phase == Phase::CondonShortley && m % 2 == 1 {
        -T::ONE
    } else {
        T::ONE
    };
    let mut e = diag.e;
    let (mut q0, mut d0) = if m == 0 {
        (diag.v, T::ZERO)
    } else {
        (s * diag.v, T::from_usize(m) * x * diag.v)
    };
    let hi = T::from_f64(HI);
    let mut emit = |l: usize, q: T, d: T, e: i32| {
        let f = match sc {
            Scheme::Schmidt => {
                let k = if m == 0 { T::TWO } else { T::from_f64(4.0) };
                sign * (k / T::from_usize(2 * l + 1)).sqrt()
            }
            _ => sign,
        };
        sink(l, unscale(q, e) * f, unscale(d, e) * f);
    };
    emit(m, q0, d0, e);
    if l_end == m {
        return;
    }
    let (a, _) = coef::<T>(sc, m + 1, m);
    let (mut q1, mut d1) = (a * x * q0, a * (x * d0 - s * q0));
    emit(m + 1, q1, d1, e);
    for l in (m + 2)..=l_end {
        let (a, b) = coef::<T>(sc, l, m);
        let q2 = a * x * q1 - b * q0;
        let d2 = a * (x * d1 - s * q1) - b * d0;
        (q0, d0, q1, d1) = (q1, d1, q2, d2);
        if q1.abs() > hi || d1.abs() > hi {
            let k = T::from_f64(SMALL);
            (q0, d0, q1, d1) = (q0 * k, d0 * k, q1 * k, d1 * k);
            e -= 1;
        }
        emit(l, q1, d1, e);
    }
}

fn single<T: Float>(sc: Scheme, phase: Phase, l: usize, m: usize, x: T, s: T) -> (T, T) {
    let mut diag = Diag::<T>::new(sc);
    for k in 1..=m {
        diag.next(sc, k, s);
    }
    let mut out = (T::ZERO, T::ZERO);
    column(sc, phase, (m, l), (x, s), &diag, |k, q, d| {
        if k == l {
            out = (q, d);
        }
    });
    out
}

fn check_lm(l: usize, m: usize) -> Result<(), Error> {
    check_order("l", l)?;
    if m > l {
        return Err(Error::InvalidInput {
            name: "m",
            reason: "the order m must not be larger than the degree l",
        });
    }
    Ok(())
}

fn check_x<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    if x.abs() > T::ONE {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be in [-1, 1]",
        });
    }
    Ok(((T::ONE - x) * (T::ONE + x)).sqrt())
}

/// Returns `(cos(theta), sin(theta))`, exact at the poles.
fn check_theta<T: Float>(theta: T) -> Result<(T, T), Error> {
    check_finite("theta", theta)?;
    if theta < T::ZERO || theta > T::PI {
        return Err(Error::InvalidInput {
            name: "theta",
            reason: "must be in [0, pi]",
        });
    }
    if theta == T::ZERO {
        Ok((T::ONE, T::ZERO))
    } else if theta == T::PI {
        Ok((-T::ONE, T::ZERO))
    } else {
        Ok((theta.cos(), theta.sin()))
    }
}

fn value<T: Float>(sc: Scheme, phase: Phase, l: usize, m: usize, x: T) -> Result<T, Error> {
    check_lm(l, m)?;
    let s = check_x(x)?;
    Ok(single(sc, phase, l, m, x, s).0)
}

fn with_dtheta<T: Float>(
    sc: Scheme,
    phase: Phase,
    (l, m): (usize, usize),
    theta: T,
) -> Result<(T, T), Error> {
    check_lm(l, m)?;
    let (x, s) = check_theta(theta)?;
    Ok(single(sc, phase, l, m, x, s))
}

fn fill_all<T: Float>(
    sc: Scheme,
    phase: Phase,
    lmax: usize,
    x: T,
    out: &mut [T],
) -> Result<(), Error> {
    check_order("lmax", lmax)?;
    let s = check_x(x)?;
    check_len("out", out.len(), (lmax + 1) * (lmax + 2) / 2)?;
    let mut diag = Diag::<T>::new(sc);
    for m in 0..=lmax {
        if m > 0 {
            diag.next(sc, m, s);
        }
        column(sc, phase, (m, lmax), (x, s), &diag, |l, q, _| {
            // The length was checked above, so the slot always exists.
            if let Some(slot) = out.get_mut(l * (l + 1) / 2 + m) {
                *slot = q;
            }
        });
    }
    Ok(())
}

/// Tells you the associated Legendre function `P_l^m(x)` in the plain normalisation. Use it when you need one value and want the classical definition.
///
/// `P_l^m(x) = (-1)^m (1 - x^2)^(m/2) d^m P_l(x) / dx^m` with the phase
/// ([`Phase::CondonShortley`]) and without the factor `(-1)^m` for [`Phase::Omitted`].
/// The plain value grows fast with the degree and overflows to an infinity of the right sign
/// above the largest finite value of the type; use the orthonormal form for high degrees.
///
/// # Usage
///
/// Use for the classical definition of `P_l^m`.
/// `l` is the degree and `m` the order, `0 <= m <= l <= crate::MAX_ORDER`.
/// `x = cos(theta)` is dimensionless and in `[-1, 1]`.
/// Use [`assoc_legendre_p_orthonormal`] or [`assoc_legendre_p_schmidt`] for scaled forms.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"l"`): `l > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"m"`): `m > l`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN, infinite or outside `[-1, 1]`.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::assoc_legendre::{Phase, assoc_legendre_p};
/// assert_eq!(assoc_legendre_p(2, 0, 0.5_f64, Phase::CondonShortley), Ok(-0.125));
/// ```
///
/// # See also
///
/// - [`assoc_legendre_p_all`] for all degrees and orders.
/// - [`assoc_legendre_p_with_dtheta`] for the derivative in the angle.
///
/// # References
///
/// - Method: `docs/methods/assoc_legendre.md#assoc_legendre_p`
/// - No published source is cited; see the method section.
/// - Status: gap: only the definition by name, none read; no full derivation yet
pub fn assoc_legendre_p<T: Float>(l: usize, m: usize, x: T, phase: Phase) -> Result<T, Error> {
    value(Scheme::Plain, phase, l, m, x)
}

/// Tells you the orthonormal associated Legendre function `sqrt((2l + 1) / (4 pi) (l - m)! / (l + m)!) P_l^m(x)`. Use it when you build spherical harmonics or need values that stay in range at high degree.
///
/// The square of this function integrates over the sphere (with `phi`) to 1.
///
/// # Usage
///
/// Use for spherical harmonics and for degrees above about 150, where the plain value overflows.
/// `l` is the degree and `m` the order, `0 <= m <= l <= crate::MAX_ORDER`.
/// `x = cos(theta)` is dimensionless and in `[-1, 1]`.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"l"`): `l > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"m"`): `m > l`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN, infinite or outside `[-1, 1]`.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::assoc_legendre::{Phase, assoc_legendre_p_orthonormal};
/// let v = assoc_legendre_p_orthonormal(0, 0, 0.3_f64, Phase::Omitted).unwrap();
/// assert!((v - 1.0 / (4.0 * core::f64::consts::PI).sqrt()).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`assoc_legendre_p`] for the plain normalisation.
/// - [`assoc_legendre_p_orthonormal_all`] for all degrees and orders.
///
/// # References
///
/// - Method: `docs/methods/assoc_legendre.md#assoc_legendre_p_orthonormal`
/// - No published source is cited; see the method section.
/// - Status: gap: only the definition by name, none read; no full derivation yet
pub fn assoc_legendre_p_orthonormal<T: Float>(
    l: usize,
    m: usize,
    x: T,
    phase: Phase,
) -> Result<T, Error> {
    value(Scheme::Ortho, phase, l, m, x)
}

/// Tells you the Schmidt semi-normalised associated Legendre function `sqrt((2 - delta_m0) (l - m)! / (l + m)!) P_l^m(x)`. Use it for geomagnetic and gravity models that use this form.
///
/// For `m = 0` it equals the Legendre polynomial `P_l(x)`.
///
/// # Usage
///
/// Use for the Schmidt form of geomagnetic models.
/// `l` is the degree and `m` the order, `0 <= m <= l <= crate::MAX_ORDER`.
/// `x = cos(theta)` is dimensionless and in `[-1, 1]`.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"l"`): `l > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"m"`): `m > l`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN, infinite or outside `[-1, 1]`.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::assoc_legendre::{Phase, assoc_legendre_p_schmidt};
/// let v = assoc_legendre_p_schmidt(2, 0, 0.5_f64, Phase::Omitted).unwrap();
/// assert!((v + 0.125).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`assoc_legendre_p`] for the plain normalisation.
/// - [`assoc_legendre_p_schmidt_all`] for all degrees and orders.
///
/// # References
///
/// - Method: `docs/methods/assoc_legendre.md#assoc_legendre_p_schmidt`
/// - No published source is cited; see the method section.
/// - Status: gap: only the definition by name, none read; no full derivation yet
pub fn assoc_legendre_p_schmidt<T: Float>(
    l: usize,
    m: usize,
    x: T,
    phase: Phase,
) -> Result<T, Error> {
    value(Scheme::Schmidt, phase, l, m, x)
}

/// Tells you the plain associated Legendre function and its derivative with respect to the angle `theta`. Use it when you need the slope on the sphere, also at the poles.
///
/// Returns `(P_l^m, dP_l^m/dtheta)` for `x = cos(theta)`. The derivative comes from the
/// recurrence and is finite at `theta = 0` and `theta = pi`.
///
/// # Usage
///
/// Use for the slope along a meridian.
/// `theta` is the colatitude in radians, in `[0, pi]`; `l`, `m` as in [`assoc_legendre_p`].
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"l"`): `l > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"m"`): `m > l`.
/// - [`Error::InvalidInput`] (name `"theta"`): `theta` is not finite or outside `[0, pi]`.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::assoc_legendre::{Phase, assoc_legendre_p_with_dtheta};
/// let (p, dp) = assoc_legendre_p_with_dtheta(1, 1, 0.0_f64, Phase::Omitted).unwrap();
/// assert_eq!((p, dp), (0.0, 1.0));
/// ```
///
/// # See also
///
/// - [`assoc_legendre_p`] for the value only.
/// - [`assoc_legendre_p_orthonormal_with_dtheta`] for the orthonormal form.
///
/// # References
///
/// - Method: `docs/methods/assoc_legendre.md#assoc_legendre_p_with_dtheta`
/// - No published source is cited; see the method section.
/// - Status: gap: only the definition by name, none read; no full derivation yet
pub fn assoc_legendre_p_with_dtheta<T: Float>(
    l: usize,
    m: usize,
    theta: T,
    phase: Phase,
) -> Result<(T, T), Error> {
    with_dtheta(Scheme::Plain, phase, (l, m), theta)
}

/// Tells you the orthonormal associated Legendre function and its derivative with respect to the angle `theta`. Use it for slopes of spherical harmonics, also at the poles.
///
/// Returns `(N P_l^m, d(N P_l^m)/dtheta)` with the orthonormal factor `N` of
/// [`assoc_legendre_p_orthonormal`].
///
/// # Usage
///
/// Use for gradients of spherical harmonics.
/// `theta` is the colatitude in radians, in `[0, pi]`; `l`, `m` as in [`assoc_legendre_p`].
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"l"`): `l > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"m"`): `m > l`.
/// - [`Error::InvalidInput`] (name `"theta"`): `theta` is not finite or outside `[0, pi]`.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::assoc_legendre::{Phase, assoc_legendre_p_orthonormal_with_dtheta};
/// let (p, dp) = assoc_legendre_p_orthonormal_with_dtheta(0, 0, 1.0_f64, Phase::Omitted).unwrap();
/// assert!(p > 0.0 && dp == 0.0);
/// ```
///
/// # See also
///
/// - [`assoc_legendre_p_orthonormal`] for the value only.
/// - [`assoc_legendre_p_schmidt_with_dtheta`] for the Schmidt form.
///
/// # References
///
/// - Method: `docs/methods/assoc_legendre.md#assoc_legendre_p_orthonormal_with_dtheta`
/// - No published source is cited; see the method section.
/// - Status: gap: only the definition by name, none read; no full derivation yet
pub fn assoc_legendre_p_orthonormal_with_dtheta<T: Float>(
    l: usize,
    m: usize,
    theta: T,
    phase: Phase,
) -> Result<(T, T), Error> {
    with_dtheta(Scheme::Ortho, phase, (l, m), theta)
}

/// Tells you the Schmidt semi-normalised associated Legendre function and its derivative with respect to the angle `theta`. Use it for slopes in geomagnetic models, also at the poles.
///
/// Returns `(S_l^m, dS_l^m/dtheta)` with the Schmidt factor of [`assoc_legendre_p_schmidt`].
///
/// # Usage
///
/// Use for gradients of Schmidt-normalised fields.
/// `theta` is the colatitude in radians, in `[0, pi]`; `l`, `m` as in [`assoc_legendre_p`].
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"l"`): `l > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"m"`): `m > l`.
/// - [`Error::InvalidInput`] (name `"theta"`): `theta` is not finite or outside `[0, pi]`.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::assoc_legendre::{Phase, assoc_legendre_p_schmidt_with_dtheta};
/// let (p, dp) = assoc_legendre_p_schmidt_with_dtheta(0, 0, 1.0_f64, Phase::Omitted).unwrap();
/// assert!((p - 1.0).abs() < 1e-15 && dp == 0.0);
/// ```
///
/// # See also
///
/// - [`assoc_legendre_p_schmidt`] for the value only.
/// - [`assoc_legendre_p_with_dtheta`] for the plain form.
///
/// # References
///
/// - Method: `docs/methods/assoc_legendre.md#assoc_legendre_p_schmidt_with_dtheta`
/// - No published source is cited; see the method section.
/// - Status: gap: only the definition by name, none read; no full derivation yet
pub fn assoc_legendre_p_schmidt_with_dtheta<T: Float>(
    l: usize,
    m: usize,
    theta: T,
    phase: Phase,
) -> Result<(T, T), Error> {
    with_dtheta(Scheme::Schmidt, phase, (l, m), theta)
}

/// Fills a list with the plain associated Legendre functions for every degree up to `lmax` and every order up to the degree. Use it when you need all of them at one point.
///
/// `out[l (l + 1) / 2 + m]` receives `P_l^m(x)`. The length of `out` must be
/// `(lmax + 1) (lmax + 2) / 2`.
///
/// # Usage
///
/// Use for a full table at one `x`. `lmax <= crate::MAX_ORDER`; `x` in `[-1, 1]`.
/// The caller owns the work memory (`out`); nothing is allocated.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"lmax"`): `lmax > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN, infinite or outside `[-1, 1]`.
/// - [`Error::LengthMismatch`] (name `"out"`): `out.len()` is not `(lmax + 1)(lmax + 2)/2`.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::assoc_legendre::{Phase, assoc_legendre_p_all};
/// let mut out = [0.0_f64; 3];
/// assoc_legendre_p_all(1, 0.0, Phase::Omitted, &mut out).unwrap();
/// assert_eq!(out, [1.0, 0.0, 1.0]);
/// ```
///
/// # See also
///
/// - [`assoc_legendre_p`] for one value.
/// - [`assoc_legendre_p_orthonormal_all`] for the orthonormal form.
///
/// # References
///
/// - Same method as `assoc_legendre_p`; see its sources.
/// - Status: gap: same as `assoc_legendre_p`, which is in the gap list
pub fn assoc_legendre_p_all<T: Float>(
    lmax: usize,
    x: T,
    phase: Phase,
    out: &mut [T],
) -> Result<(), Error> {
    fill_all(Scheme::Plain, phase, lmax, x, out)
}

/// Fills a list with the orthonormal associated Legendre functions for every degree up to `lmax` and every order up to the degree. Use it for a table of spherical-harmonic factors at one point.
///
/// `out[l (l + 1) / 2 + m]` receives the value of [`assoc_legendre_p_orthonormal`].
///
/// # Usage
///
/// Use for a full table at one `x`. `lmax <= crate::MAX_ORDER`; `x` in `[-1, 1]`.
/// The length of `out` must be `(lmax + 1) (lmax + 2) / 2`.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"lmax"`): `lmax > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN, infinite or outside `[-1, 1]`.
/// - [`Error::LengthMismatch`] (name `"out"`): wrong length of `out`.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::assoc_legendre::{Phase, assoc_legendre_p_orthonormal_all};
/// let mut out = [0.0_f64; 3];
/// assoc_legendre_p_orthonormal_all(1, 0.5, Phase::Omitted, &mut out).unwrap();
/// assert!(out[0] > 0.0);
/// ```
///
/// # See also
///
/// - [`assoc_legendre_p_orthonormal`] for one value.
/// - [`assoc_legendre_p_schmidt_all`] for the Schmidt form.
///
/// # References
///
/// - Same method as `assoc_legendre_p_orthonormal`; see its sources.
/// - Status: gap: same as `assoc_legendre_p_orthonormal`, which is in the gap list
pub fn assoc_legendre_p_orthonormal_all<T: Float>(
    lmax: usize,
    x: T,
    phase: Phase,
    out: &mut [T],
) -> Result<(), Error> {
    fill_all(Scheme::Ortho, phase, lmax, x, out)
}

/// Fills a list with the Schmidt semi-normalised associated Legendre functions for every degree up to `lmax` and every order up to the degree. Use it for a table for geomagnetic models at one point.
///
/// `out[l (l + 1) / 2 + m]` receives the value of [`assoc_legendre_p_schmidt`].
///
/// # Usage
///
/// Use for a full table at one `x`. `lmax <= crate::MAX_ORDER`; `x` in `[-1, 1]`.
/// The length of `out` must be `(lmax + 1) (lmax + 2) / 2`.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"lmax"`): `lmax > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"x"`): `x` is NaN, infinite or outside `[-1, 1]`.
/// - [`Error::LengthMismatch`] (name `"out"`): wrong length of `out`.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::assoc_legendre::{Phase, assoc_legendre_p_schmidt_all};
/// let mut out = [0.0_f64; 3];
/// assoc_legendre_p_schmidt_all(1, 0.5, Phase::Omitted, &mut out).unwrap();
/// assert!((out[1] - 0.5).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`assoc_legendre_p_schmidt`] for one value.
/// - [`assoc_legendre_p_all`] for the plain form.
///
/// # References
///
/// - Same method as `assoc_legendre_p_schmidt`; see its sources.
/// - Status: gap: same as `assoc_legendre_p_schmidt`, which is in the gap list
pub fn assoc_legendre_p_schmidt_all<T: Float>(
    lmax: usize,
    x: T,
    phase: Phase,
    out: &mut [T],
) -> Result<(), Error> {
    fill_all(Scheme::Schmidt, phase, lmax, x, out)
}

fn harmonic_parts<T: Float>(
    l: usize,
    m: isize,
    theta: T,
    phi: T,
    phase: Phase,
) -> Result<(T, T, T), Error> {
    let ma = m.unsigned_abs();
    check_lm(l, ma)?;
    let (x, s) = check_theta(theta)?;
    check_finite("phi", phi)?;
    let p = single(Scheme::Ortho, phase, l, ma, x, s).0;
    let arg = T::from_usize(ma) * phi;
    Ok((p, arg.cos(), arg.sin()))
}

/// Tells you the complex spherical harmonic `Y_l^m(theta, phi)` at one point. Use it for one point on the sphere; use a spherical-harmonic transform library for whole fields.
///
/// Returns `(re, im)` of `N_lm P_l^|m|(cos theta) e^(i m phi)`. With [`Phase::CondonShortley`] the
/// result obeys `Y_l^(-m) = (-1)^m conj(Y_l^m)`; with [`Phase::Omitted`] it obeys
/// `Y_l^(-m) = conj(Y_l^m)`.
///
/// # Usage
///
/// `l` is the degree and `m` the signed order, `|m| <= l <= crate::MAX_ORDER`.
/// `theta` is the colatitude in radians, in `[0, pi]`; `phi` is the azimuth in radians.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"l"`): `l > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"m"`): `|m| > l`.
/// - [`Error::InvalidInput`] (name `"theta"`): `theta` is not finite or outside `[0, pi]`.
/// - [`Error::InvalidInput`] (name `"phi"`): `phi` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::assoc_legendre::{Phase, complex_spherical_harmonic};
/// let (re, im) = complex_spherical_harmonic(0, 0, 0.7_f64, 0.2, Phase::CondonShortley).unwrap();
/// assert!((re - 1.0 / (4.0 * core::f64::consts::PI).sqrt()).abs() < 1e-15 && im == 0.0);
/// ```
///
/// # See also
///
/// - [`real_spherical_harmonic`] for the real form.
/// - [`assoc_legendre_p_orthonormal`] for the Legendre factor.
///
/// # References
///
/// - Method: `docs/methods/assoc_legendre.md#complex_spherical_harmonic`
/// - No published source is cited; see the method section.
/// - Status: gap: only the definition by name, none read; no full derivation yet
pub fn complex_spherical_harmonic<T: Float>(
    l: usize,
    m: isize,
    theta: T,
    phi: T,
    phase: Phase,
) -> Result<(T, T), Error> {
    let (p, c, s) = harmonic_parts(l, m, theta, phi, phase)?;
    let flip = m < 0 && phase == Phase::CondonShortley && m % 2 != 0;
    let p = if flip { -p } else { p };
    let s = if m < 0 { -s } else { s };
    Ok((p * c, p * s))
}

/// Tells you the real spherical harmonic `Y_lm(theta, phi)` at one point. Use it when your field is real and you want one basis value.
///
/// For `m > 0` it is `sqrt(2) N_lm P_l^m(cos theta) cos(m phi)`, for `m < 0` it is
/// `sqrt(2) N_l|m| P_l^|m|(cos theta) sin(|m| phi)`, and for `m = 0` it is `N_l0 P_l(cos theta)`.
/// With [`Phase::CondonShortley`] this equals `sqrt(2)` times the real part (`m > 0`) or the
/// imaginary part (`m < 0`, of `Y_l^|m|`) of the complex harmonic.
///
/// # Usage
///
/// `l` is the degree and `m` the signed order, `|m| <= l <= crate::MAX_ORDER`.
/// `theta` is the colatitude in radians, in `[0, pi]`; `phi` is the azimuth in radians.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"l"`): `l > crate::MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"m"`): `|m| > l`.
/// - [`Error::InvalidInput`] (name `"theta"`): `theta` is not finite or outside `[0, pi]`.
/// - [`Error::InvalidInput`] (name `"phi"`): `phi` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::assoc_legendre::{Phase, real_spherical_harmonic};
/// let y = real_spherical_harmonic(0, 0, 0.7_f64, 0.2, Phase::CondonShortley).unwrap();
/// assert!((y - 1.0 / (4.0 * core::f64::consts::PI).sqrt()).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`complex_spherical_harmonic`] for the complex form.
/// - [`assoc_legendre_p_orthonormal_all`] for a table of the Legendre factors.
///
/// # References
///
/// - Method: `docs/methods/assoc_legendre.md#real_spherical_harmonic`
/// - No published source is cited; see the method section.
/// - Status: gap: only the definition by name, none read; no full derivation yet
pub fn real_spherical_harmonic<T: Float>(
    l: usize,
    m: isize,
    theta: T,
    phi: T,
    phase: Phase,
) -> Result<T, Error> {
    let (p, c, s) = harmonic_parts(l, m, theta, phi, phase)?;
    Ok(match m {
        0 => p,
        m if m > 0 => T::TWO.sqrt() * p * c,
        _ => T::TWO.sqrt() * p * s,
    })
}

#[rustfmt::skip]
#[path = "generated/assoc_legendre.rs"]
mod forms;
pub use forms::*;
