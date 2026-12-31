//! Zernike polynomials on the unit disc, for optics.
//!
//! The module gives the radial polynomial `R_n^m(rho)`, the full polynomial `Z_n^m(rho, theta)`
//! with its derivatives in `x` and `y`, the index conversions for the Noll order and the
//! OSA/ANSI order, the value of a wavefront from its coefficients, a least-squares fit of a
//! wavefront to points in the disc, and the root-mean-square wavefront error.
//!
//! Method (derived from the definition, no formula of another library): the radial polynomial
//! has the form `R_n^m(rho) = rho^m S(rho^2)` with `S` a polynomial of degree `k = (n - m) / 2`.
//! The conditions `R_n^m` orthogonal to `R_{n'}^m` with weight `rho` on `[0, 1]` and
//! `R_n^m(1) = 1` fix `S(s) = (-1)^k P_k^(m,0)(1 - 2 s)`, a Jacobi polynomial, which the crate
//! evaluates by its stable three-term recurrence in the degree `k`. The full polynomial is
//! `R_n^|m|(rho) cos(m theta)` for `m >= 0` and `R_n^|m|(rho) sin(|m| theta)` for `m < 0`.
//! For the derivatives, `rho^|m| cos(|m| theta)` and `rho^|m| sin(|m| theta)` are the real and
//! imaginary part of `(x + i y)^|m|`, so the derivatives in `x` and `y` are polynomial and have
//! no division by `rho` (they are finite at the centre). The fit updates a triangular factor
//! with one Givens rotation for each point (a QR factorisation), so the squared condition
//! number of the normal equations is avoided and the caller gives only the work memory.
//! Citation: the method is named only (`read: none`, `locator: missing`); see
//! `spec/zernike_polynomials.yaml`.
//!
//! Normalisation is a choice, [`Normalisation`]: `Unit` has `R_n^m(1) = 1` (the value on the
//! rim at `theta = 0` for `m >= 0` is 1), `Orthonormal` has mean square 1 over the disc (the
//! Noll convention, the factor `sqrt(n + 1)` for `m = 0` and `sqrt(2 (n + 1))` for `m != 0`).
//!
//! Index rules (derived from the definitions). OSA/ANSI: `j = (n (n + 2) + m) / 2`, counted
//! from 0, so each `n` is a block of `n + 1` indices and `m` rises from `-n` in steps of 2.
//! Noll: counted from 1, blocks of `n + 1` indices in the order of `n`; inside a block the
//! order is by `|m|` rising, and for `m != 0` the even `j` is the cosine term (`m > 0`) and
//! the odd `j` is the sine term (`m < 0`). The first 15 terms are in
//! `docs/expansion/zernike-polynomials-rs.md`.
//!
//! Units: `rho` (and `x`, `y`) are in units of the disc radius, so the disc is `rho <= 1`;
//! `theta` is in radians; a coefficient and the wavefront have the same unit (for example
//! waves or micrometres), and the root-mean-square error has that unit too. The first-order
//! uncertainty forms (`_u`) are not added; the reason is in `docs/expansion/zernike-polynomials-rs.md`.

use crate::error::{Error, MAX_ORDER, check_finite, check_len, check_order, check_slice};
use crate::float::Float;
use crate::jacobi::{jacobi_p, jacobi_p_with_derivative};

/// Which normalisation a Zernike polynomial has.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::zernike::{Normalisation, zernike_radial};
/// let r = zernike_radial(2, 0, 1.0_f64).unwrap();
/// assert_eq!(r, 1.0);
/// let _ = Normalisation::Orthonormal;
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Normalisation {
    /// `R_n^m(1) = 1`; the radial part is the plain radial polynomial.
    Unit,
    /// Mean square 1 over the unit disc (the Noll convention).
    Orthonormal,
}

/// The order in which a slice of coefficients lists the terms.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::zernike::IndexOrder;
/// assert_ne!(IndexOrder::Osa, IndexOrder::Noll);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndexOrder {
    /// OSA/ANSI: element `i` is the term with index `j = i` (from 0).
    Osa,
    /// Noll: element `i` is the term with index `j = i + 1` (from 1).
    Noll,
}

fn bad(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

fn check_nm(n: usize, m: isize) -> Result<usize, Error> {
    check_order("n", n)?;
    let a = m.unsigned_abs();
    if a > n {
        return Err(bad("m", "|m| must be at most n"));
    }
    if (n - a) % 2 != 0 {
        return Err(bad("m", "n - |m| must be even"));
    }
    Ok(a)
}

fn norm_factor<T: Float>(n: usize, a: usize, norm: Normalisation) -> T {
    match norm {
        Normalisation::Unit => T::ONE,
        Normalisation::Orthonormal => {
            let k = if a == 0 { T::ONE } else { T::TWO };
            (k * (T::from_usize(n) + T::ONE)).sqrt()
        }
    }
}

fn powu<T: Float>(base: T, mut e: usize) -> T {
    let mut b = base;
    let mut r = T::ONE;
    while e > 0 {
        if e & 1 == 1 {
            r = r * b;
        }
        b = b * b;
        e >>= 1;
    }
    r
}

fn sign_pow<T: Float>(k: usize) -> T {
    if k % 2 == 0 { T::ONE } else { -T::ONE }
}

/// `R_n^a(rho)` and its derivative, for validated `n`, `a` and `rho` in `[0, 1]`.
fn radial_pair<T: Float>(n: usize, a: usize, rho: T) -> Result<(T, T), Error> {
    let k = (n - a) / 2;
    let alpha = T::from_usize(a);
    let x = T::ONE - T::TWO * rho * rho;
    let (p, dp) = jacobi_p_with_derivative(k, alpha, T::ZERO, x)?;
    let sg = sign_pow::<T>(k);
    let four = T::TWO + T::TWO;
    let lead = if a == 0 {
        T::ZERO
    } else {
        T::from_usize(a) * powu(rho, a - 1) * p
    };
    let d = sg * (lead - four * powu(rho, a + 1) * dp);
    Ok((sg * powu(rho, a) * p, d))
}

fn check_rho<T: Float>(rho: T) -> Result<(), Error> {
    check_finite("rho", rho)?;
    if rho < T::ZERO || rho > T::ONE {
        return Err(bad("rho", "must be in [0, 1]"));
    }
    Ok(())
}

fn check_disc<T: Float>(x: T, y: T) -> Result<(), Error> {
    check_finite("x", x)?;
    check_finite("y", y)?;
    if x.hypot(y) > T::ONE {
        return Err(bad("x", "the point (x, y) must be in the unit disc"));
    }
    Ok(())
}

/// The radial Zernike polynomial `R_n^|m|(rho)` with `R_n^m(1) = 1`. Use it for the radial
/// profile of one term.
///
/// # Usage
///
/// Call it for `n >= |m|` with `n - |m|` even and `rho` in `[0, 1]` (units of the disc radius,
/// dimensionless). The value is in `[-1, 1]`.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"n"`): `n > MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"m"`): `|m| > n` or `n - |m|` odd.
/// - [`Error::InvalidInput`] (name `"rho"`): NaN, infinite, or outside `[0, 1]`.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::zernike::zernike_radial;
/// // R_2^0(rho) = 2 rho^2 - 1
/// assert_eq!(zernike_radial(2, 0, 0.5_f64).unwrap(), -0.5);
/// ```
///
/// # See also
///
/// - [`zernike_radial_with_derivative`] for the value and the slope.
/// - [`zernike`] for the full polynomial.
///
/// # References
///
/// - Method: `docs/methods/zernike.md#zernike_radial`
/// - No published source is cited; see the method section.
/// - Status: gap: derived here from the definition (read none, locator missing); the step R(1) = 1 needs a value of the Jacobi polynomial at -1 that no read source gives, so no full derivation
pub fn zernike_radial<T: Float>(n: usize, m: isize, rho: T) -> Result<T, Error> {
    let a = check_nm(n, m)?;
    check_rho(rho)?;
    let k = (n - a) / 2;
    let p = jacobi_p(k, T::from_usize(a), T::ZERO, T::ONE - T::TWO * rho * rho)?;
    Ok(sign_pow::<T>(k) * powu(rho, a) * p)
}

/// The radial Zernike polynomial and its derivative in `rho`. Use it when you need the slope
/// along the radius too.
///
/// # Usage
///
/// Same domain as [`zernike_radial`]. The second value is `dR/drho`, per unit of the disc
/// radius.
///
/// # Errors
///
/// The errors of [`zernike_radial`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::zernike::zernike_radial_with_derivative;
/// let (r, dr) = zernike_radial_with_derivative(2, 0, 0.5_f64).unwrap();
/// assert_eq!((r, dr), (-0.5, 2.0));
/// ```
///
/// # See also
///
/// - [`zernike_radial`] for the value only.
///
/// # References
///
/// - Method: `docs/methods/zernike.md#zernike_radial_with_derivative`
/// - No published source is cited; see the method section.
/// - Status: gap: derived here from the definition (read none, locator missing); the step R(1) = 1 needs a value of the Jacobi polynomial at -1 that no read source gives, so no full derivation
pub fn zernike_radial_with_derivative<T: Float>(
    n: usize,
    m: isize,
    rho: T,
) -> Result<(T, T), Error> {
    let a = check_nm(n, m)?;
    check_rho(rho)?;
    radial_pair(n, a, rho)
}

/// The Zernike polynomial `Z_n^m(rho, theta)` in polar form. Use it to evaluate one term at a
/// point given by radius and angle.
///
/// # Usage
///
/// `m >= 0` gives the cosine term `R cos(m theta)` and `m < 0` the sine term
/// `R sin(|m| theta)`. `rho` is in `[0, 1]`; `theta` is finite, in radians.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"n"`): `n > MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"m"`): `|m| > n` or `n - |m|` odd.
/// - [`Error::InvalidInput`] (name `"rho"`): NaN, infinite, or outside `[0, 1]`.
/// - [`Error::InvalidInput`] (name `"theta"`): NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::zernike::{Normalisation, zernike};
/// // Defocus, Unit normalisation: 2 rho^2 - 1
/// let z = zernike(2, 0, 1.0_f64, 0.3, Normalisation::Unit).unwrap();
/// assert_eq!(z, 1.0);
/// ```
///
/// # See also
///
/// - [`zernike_with_gradient`] for a point `(x, y)` with the derivatives.
/// - [`zernike_radial`] for the radial part.
///
/// # References
///
/// - Method: `docs/methods/zernike.md#zernike`
/// - No published source is cited; see the method section.
/// - Status: gap: derived here from the definition (read none, locator missing); the step R(1) = 1 needs a value of the Jacobi polynomial at -1 that no read source gives, so no full derivation
pub fn zernike<T: Float>(
    n: usize,
    m: isize,
    rho: T,
    theta: T,
    norm: Normalisation,
) -> Result<T, Error> {
    let a = check_nm(n, m)?;
    check_rho(rho)?;
    check_finite("theta", theta)?;
    let r = zernike_radial(n, m, rho)? * norm_factor::<T>(n, a, norm);
    if m == 0 {
        return Ok(r);
    }
    let arg = T::from_usize(a) * theta;
    Ok(if m > 0 { r * arg.cos() } else { r * arg.sin() })
}

/// The Zernike polynomial at a point `(x, y)` of the unit disc, with `dZ/dx` and `dZ/dy`.
/// Use it when you need the slopes of one term, also at the centre.
///
/// # Usage
///
/// `x` and `y` are in units of the disc radius with `hypot(x, y) <= 1`. The derivatives are
/// per unit of the disc radius and are finite at the centre.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"n"`): `n > MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"m"`): `|m| > n` or `n - |m|` odd.
/// - [`Error::InvalidInput`] (name `"x"`): NaN, infinite, or the point is outside the disc.
/// - [`Error::InvalidInput`] (name `"y"`): NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::zernike::{Normalisation, zernike_with_gradient};
/// // Unit tilt in x: Z_1^1 = x
/// let (z, zx, zy) = zernike_with_gradient(1, 1, 0.5_f64, 0.25, Normalisation::Unit).unwrap();
/// assert_eq!((z, zx, zy), (0.5, 1.0, 0.0));
/// ```
///
/// # See also
///
/// - [`zernike`] for the value in polar form.
/// - [`zernike_wavefront_with_gradient`] for a sum of terms.
///
/// # References
///
/// - Method: `docs/methods/zernike.md#zernike_with_gradient`
/// - No published source is cited; see the method section.
/// - Status: gap: derived here from the definition (read none, locator missing); the step R(1) = 1 needs a value of the Jacobi polynomial at -1 that no read source gives, so no full derivation
pub fn zernike_with_gradient<T: Float>(
    n: usize,
    m: isize,
    x: T,
    y: T,
    norm: Normalisation,
) -> Result<(T, T, T), Error> {
    let a = check_nm(n, m)?;
    check_finite("y", y)?;
    check_disc(x, y)?;
    Ok(term_xy(n, m, a, x, y, norm))
}

/// The value and the gradient of a validated term at a validated point.
fn term_xy<T: Float>(n: usize, m: isize, a: usize, x: T, y: T, norm: Normalisation) -> (T, T, T) {
    let k = (n - a) / 2;
    let s = x * x + y * y;
    let u = T::ONE - T::TWO * s;
    // The recurrence accepts every validated argument, so the pair is always present.
    let (p, dp) =
        jacobi_p_with_derivative(k, T::from_usize(a), T::ZERO, u).unwrap_or((T::ZERO, T::ZERO));
    let sg = sign_pow::<T>(k);
    let big_s = sg * p;
    let ds = -T::TWO * sg * dp;
    // w^(a-1) and w^a for w = x + i y
    let (mut cr, mut ci) = (T::ONE, T::ZERO);
    for _ in 1..a {
        let t = cr * x - ci * y;
        ci = cr * y + ci * x;
        cr = t;
    }
    let (dr, di) = if a == 0 {
        (T::ONE, T::ZERO)
    } else {
        (cr * x - ci * y, cr * y + ci * x)
    };
    let fa = T::from_usize(a);
    let (c, cx, cy) = if a == 0 {
        (T::ONE, T::ZERO, T::ZERO)
    } else if m > 0 {
        (dr, fa * cr, -fa * ci)
    } else {
        (di, fa * ci, fa * cr)
    };
    let nf = norm_factor::<T>(n, a, norm);
    let two = T::TWO;
    (
        nf * big_s * c,
        nf * (ds * two * x * c + big_s * cx),
        nf * (ds * two * y * c + big_s * cy),
    )
}

fn wide(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

fn narrow(v: u64) -> Result<usize, Error> {
    usize::try_from(v).map_err(|_| Error::OrderTooLarge {
        name: "j",
        value: usize::MAX,
        max: MAX_ORDER,
    })
}

/// The largest `n` with `n (n + 1) / 2 <= j`, by the exact integer square root.
fn block_of(j: u64) -> u64 {
    let root = (u128::from(j) * 8 + 1).isqrt();
    u64::try_from((root - 1) / 2).unwrap_or(u64::MAX)
}

fn limit_n(n: u64) -> Result<usize, Error> {
    let n = narrow(n)?;
    check_order("j", n)?;
    Ok(n)
}

/// The order `(n, m)` of the OSA/ANSI term with index `j` (counted from 0). Use it to read a
/// coefficient list that is in the OSA/ANSI order.
///
/// # Usage
///
/// `j = (n (n + 2) + m) / 2`: `j = 0` is piston, 1 and 2 are the tilts `m = -1` and `m = 1`.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"j"`): the order `n` of the index is above `MAX_ORDER`.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::zernike::osa_to_nm;
/// assert_eq!(osa_to_nm(4).unwrap(), (2, 0));
/// ```
///
/// # See also
///
/// - [`nm_to_osa`] for the inverse.
/// - [`noll_to_nm`] for the Noll order.
///
/// # References
///
/// - Method: `docs/methods/zernike.md#osa_to_nm`
/// - No published source is cited; see the method section.
/// - Status: complete
pub fn osa_to_nm(j: usize) -> Result<(usize, isize), Error> {
    let j = wide(j);
    let n = limit_n(block_of(j))?;
    let nn = i128::from(wide(n));
    let m = i128::from(j) * 2 - nn * (nn + 2);
    Ok((n, isize::try_from(m).map_err(|_| bad("j", "does not fit"))?))
}

/// The OSA/ANSI index `j` (from 0) of the term `(n, m)`. Use it to place a term in a
/// coefficient list in the OSA/ANSI order.
///
/// # Usage
///
/// Needs `|m| <= n` and `n - |m|` even; `j = (n (n + 2) + m) / 2`.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"n"`): `n > MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"m"`): `|m| > n` or `n - |m|` odd.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::zernike::nm_to_osa;
/// assert_eq!(nm_to_osa(2, -2).unwrap(), 3);
/// ```
///
/// # See also
///
/// - [`osa_to_nm`] for the inverse.
/// - [`nm_to_noll`] for the Noll order.
///
/// # References
///
/// - Method: `docs/methods/zernike.md#nm_to_osa`
/// - No published source is cited; see the method section.
/// - Status: complete
pub fn nm_to_osa(n: usize, m: isize) -> Result<usize, Error> {
    check_nm(n, m)?;
    let nn = i128::from(wide(n));
    let t = nn * (nn + 2) + i128::try_from(m).unwrap_or(0);
    narrow(u64::try_from(t / 2).unwrap_or(u64::MAX))
}

/// The order `(n, m)` of the Noll term with index `j` (counted from 1). Use it to read a
/// coefficient list that is in the Noll order.
///
/// # Usage
///
/// `j = 1` is piston, 2 and 3 are the tilts (`j = 2` is the cosine term `m = 1`), 4 is
/// defocus. For `m != 0` an even `j` is a cosine term and an odd `j` a sine term.
///
/// # Errors
///
/// - [`Error::InvalidInput`] (name `"j"`): `j = 0`.
/// - [`Error::OrderTooLarge`] (name `"j"`): the order `n` of the index is above `MAX_ORDER`.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::zernike::noll_to_nm;
/// assert_eq!(noll_to_nm(5).unwrap(), (2, -2));
/// assert_eq!(noll_to_nm(6).unwrap(), (2, 2));
/// ```
///
/// # See also
///
/// - [`nm_to_noll`] for the inverse.
/// - [`osa_to_nm`] for the OSA/ANSI order.
///
/// # References
///
/// - Method: `docs/methods/zernike.md#noll_to_nm`
/// - No published source is cited; see the method section.
/// - Status: complete
pub fn noll_to_nm(j: usize) -> Result<(usize, isize), Error> {
    if j == 0 {
        return Err(bad("j", "the Noll index starts at 1"));
    }
    let p0 = wide(j - 1);
    let n = limit_n(block_of(p0))?;
    let p = p0 - wide(n) * (wide(n) + 1) / 2;
    let a = if n % 2 == 0 {
        2 * p.div_ceil(2)
    } else {
        2 * (p / 2) + 1
    };
    let a = isize::try_from(a).map_err(|_| bad("j", "does not fit"))?;
    let m = if a == 0 || j % 2 == 0 { a } else { -a };
    Ok((n, m))
}

/// The Noll index `j` (from 1) of the term `(n, m)`. Use it to place a term in a coefficient
/// list in the Noll order.
///
/// # Usage
///
/// Needs `|m| <= n` and `n - |m|` even.
///
/// # Errors
///
/// - [`Error::OrderTooLarge`] (name `"n"`): `n > MAX_ORDER`.
/// - [`Error::InvalidInput`] (name `"m"`): `|m| > n` or `n - |m|` odd.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::zernike::nm_to_noll;
/// assert_eq!(nm_to_noll(2, 0).unwrap(), 4);
/// ```
///
/// # See also
///
/// - [`noll_to_nm`] for the inverse.
/// - [`nm_to_osa`] for the OSA/ANSI order.
///
/// # References
///
/// - Method: `docs/methods/zernike.md#nm_to_noll`
/// - No published source is cited; see the method section.
/// - Status: complete
pub fn nm_to_noll(n: usize, m: isize) -> Result<usize, Error> {
    let a = check_nm(n, m)?;
    let base = wide(n) * (wide(n) + 1) / 2;
    if a == 0 {
        return narrow(base + 1);
    }
    // two terms share |m|, at the positions a - 1 and a of the block (counted from 0)
    let first = base + wide(a);
    let want_even = m > 0;
    narrow(if (first % 2 == 0) == want_even {
        first
    } else {
        first + 1
    })
}

fn term_nm(order: IndexOrder, i: usize) -> Result<(usize, isize), Error> {
    match order {
        IndexOrder::Osa => osa_to_nm(i),
        IndexOrder::Noll => noll_to_nm(i + 1),
    }
}

fn check_coeffs<T: Float>(coeffs: &[T]) -> Result<(), Error> {
    check_slice("coeffs", coeffs.len(), 0)?;
    for &c in coeffs {
        if !c.is_finite() {
            return Err(bad("coeffs", "must be finite"));
        }
    }
    Ok(())
}

/// The wavefront `W(rho, theta) = sum c_i Z_i(rho, theta)` from its coefficients. Use it to
/// evaluate a measured or designed wavefront at a point.
///
/// # Usage
///
/// `coeffs[i]` multiplies the term with index `i` of `order` (OSA from 0, Noll from 1, so
/// `coeffs[0]` is piston in both). The result has the unit of the coefficients.
///
/// # Errors
///
/// - [`Error::EmptySlice`] / [`Error::OrderTooLarge`] (name `"coeffs"`): empty or too long.
/// - [`Error::InvalidInput`] (name `"coeffs"`): a coefficient is NaN or infinite.
/// - [`Error::InvalidInput`] (name `"rho"` or `"theta"`): as in [`zernike`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::zernike::{IndexOrder, Normalisation, zernike_wavefront};
/// let w = zernike_wavefront(&[0.5_f64, 0.0, 0.0], IndexOrder::Osa, Normalisation::Unit, 0.3, 1.0)
///     .unwrap();
/// assert_eq!(w, 0.5);
/// ```
///
/// # See also
///
/// - [`zernike_wavefront_with_gradient`] for the slopes.
/// - [`zernike_fit`] to find the coefficients.
///
/// # References
///
/// - Method: `docs/methods/zernike.md#zernike_wavefront`
/// - No published source is cited; see the method section.
/// - Status: complete
pub fn zernike_wavefront<T: Float>(
    coeffs: &[T],
    order: IndexOrder,
    norm: Normalisation,
    rho: T,
    theta: T,
) -> Result<T, Error> {
    check_coeffs(coeffs)?;
    check_rho(rho)?;
    check_finite("theta", theta)?;
    let mut w = T::ZERO;
    for (i, &c) in coeffs.iter().enumerate() {
        let (n, m) = term_nm(order, i)?;
        w = w + c * zernike(n, m, rho, theta, norm)?;
    }
    Ok(w)
}

/// The wavefront at `(x, y)` with `dW/dx` and `dW/dy`. Use it when you need the wavefront
/// slopes (the ray tilt) at a point.
///
/// # Usage
///
/// As [`zernike_wavefront`], with a point in Cartesian form, `hypot(x, y) <= 1`.
///
/// # Errors
///
/// The errors of [`zernike_wavefront`] and of [`zernike_with_gradient`] for the point.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::zernike::{IndexOrder, Normalisation, zernike_wavefront_with_gradient};
/// // c_2 * Z_1^1 = 2 x in the OSA order
/// let (w, wx, wy) = zernike_wavefront_with_gradient(
///     &[0.0_f64, 0.0, 2.0], IndexOrder::Osa, Normalisation::Unit, 0.5, 0.0).unwrap();
/// assert_eq!((w, wx, wy), (1.0, 2.0, 0.0));
/// ```
///
/// # See also
///
/// - [`zernike_wavefront`] for the value in polar form.
///
/// # References
///
/// - Method: `docs/methods/zernike.md#zernike_wavefront_with_gradient`
/// - No published source is cited; see the method section.
/// - Status: complete
pub fn zernike_wavefront_with_gradient<T: Float>(
    coeffs: &[T],
    order: IndexOrder,
    norm: Normalisation,
    x: T,
    y: T,
) -> Result<(T, T, T), Error> {
    check_coeffs(coeffs)?;
    check_finite("y", y)?;
    check_disc(x, y)?;
    let (mut w, mut wx, mut wy) = (T::ZERO, T::ZERO, T::ZERO);
    for (i, &c) in coeffs.iter().enumerate() {
        let (n, m) = term_nm(order, i)?;
        let (z, zx, zy) = term_xy(n, m, m.unsigned_abs(), x, y, norm);
        w = w + c * z;
        wx = wx + c * zx;
        wy = wy + c * zy;
    }
    Ok((w, wx, wy))
}

/// The length of the work slice that [`zernike_fit`] needs for `ncoeffs` coefficients. Use it
/// to size the work memory before a fit.
///
/// # Usage
///
/// Returns `(ncoeffs + 1)^2`.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::zernike::zernike_fit_work_len;
/// assert_eq!(zernike_fit_work_len(3), 16);
/// ```
///
/// # See also
///
/// - [`zernike_fit`] for the fit.
///
/// # References
///
/// - Method: `docs/methods/zernike.md#zernike_fit_work_len`
/// - No published source is cited; see the method section.
/// - Status: complete
#[must_use]
pub fn zernike_fit_work_len(ncoeffs: usize) -> usize {
    (ncoeffs + 1).saturating_mul(ncoeffs + 1)
}

/// Fits the coefficients of a wavefront to values at points in the unit disc (least squares).
/// Use it to turn measured wavefront samples into Zernike coefficients.
///
/// # Usage
///
/// `xs`, `ys` and `values` give the points and the measured wavefront (same length, at least
/// `coeffs.len()`); `coeffs` receives the fitted coefficients in the order of `order`;
/// `work` has at least [`zernike_fit_work_len`] elements. The coefficients have the unit of
/// `values`. Memory is not allocated.
///
/// # Errors
///
/// - [`Error::LengthMismatch`] (name `"ys"` or `"values"`): lengths differ from `xs`.
/// - [`Error::LengthMismatch`] (name `"work"`): `work` is too short.
/// - [`Error::EmptySlice`] (name `"coeffs"` or `"xs"`): empty.
/// - [`Error::InvalidInput`] (name `"points"`): fewer points than coefficients, or the points
///   do not fix the coefficients (rank deficient).
/// - [`Error::InvalidInput`] (name `"x"`): a point is outside the disc or not finite.
/// - [`Error::InvalidInput`] (name `"values"`): a value is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::zernike::{IndexOrder, Normalisation, zernike_fit, zernike_fit_work_len};
/// // Points on a grid, wavefront 0.5 + 2 x
/// let (mut xs, mut ys, mut v) = ([0.0_f64; 9], [0.0_f64; 9], [0.0_f64; 9]);
/// for i in 0..9 {
///     xs[i] = [-0.5, 0.0, 0.5][i % 3];
///     ys[i] = [-0.5, 0.0, 0.5][i / 3];
///     v[i] = 0.5 + 2.0 * xs[i];
/// }
/// let mut c = [0.0_f64; 3];
/// let mut work = [0.0_f64; 16];
/// assert_eq!(work.len(), zernike_fit_work_len(3));
/// zernike_fit(IndexOrder::Osa, Normalisation::Unit, &xs, &ys, &v, &mut c, &mut work).unwrap();
/// assert!((c[0] - 0.5).abs() < 1e-12 && c[1].abs() < 1e-12 && (c[2] - 2.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`zernike_wavefront`] to evaluate the fitted wavefront.
/// - [`zernike_rms`] for the error of the result.
///
/// # References
///
/// - Method: `docs/methods/zernike.md#zernike_fit`
/// - No published source is cited; see the method section.
/// - Status: complete
pub fn zernike_fit<T: Float>(
    order: IndexOrder,
    norm: Normalisation,
    xs: &[T],
    ys: &[T],
    values: &[T],
    coeffs: &mut [T],
    work: &mut [T],
) -> Result<(), Error> {
    let nc = coeffs.len();
    check_slice("coeffs", nc, 0)?;
    check_slice("xs", xs.len(), 0)?;
    check_len("ys", ys.len(), xs.len())?;
    check_len("values", values.len(), xs.len())?;
    if work.len() < zernike_fit_work_len(nc) {
        return Err(Error::LengthMismatch {
            name: "work",
            expected: zernike_fit_work_len(nc),
            found: work.len(),
        });
    }
    if xs.len() < nc {
        return Err(bad("points", "fewer points than coefficients"));
    }
    for ((&x, &y), &v) in xs.iter().zip(ys).zip(values) {
        check_disc(x, y)?;
        if !v.is_finite() {
            return Err(bad("values", "must be finite"));
        }
    }
    let len = zernike_fit_work_len(nc);
    let work = work.get_mut(..len).ok_or(bad("work", "too short"))?;
    work.fill(T::ZERO);
    let (r, rest) = work.split_at_mut(nc * nc);
    let (d, rest) = rest.split_at_mut(nc);
    let (row, _) = rest.split_at_mut(nc);
    for ((&x, &y), &value) in xs.iter().zip(ys).zip(values) {
        for (i, slot) in row.iter_mut().enumerate() {
            let (n, m) = term_nm(order, i)?;
            *slot = term_xy(n, m, m.unsigned_abs(), x, y, norm).0;
        }
        let mut b = value;
        for (i, (r_row, di)) in r.chunks_exact_mut(nc).zip(d.iter_mut()).enumerate() {
            let ai = row.get(i).copied().unwrap_or(T::ZERO);
            if ai == T::ZERO {
                continue;
            }
            let rii = r_row.get(i).copied().unwrap_or(T::ZERO);
            let h = rii.hypot(ai);
            let (c, s) = (rii / h, ai / h);
            if let Some(slot) = r_row.get_mut(i) {
                *slot = h;
            }
            for (rij, aj) in r_row.iter_mut().zip(row.iter_mut()).skip(i + 1) {
                let (p, q) = (*rij, *aj);
                *rij = c * p + s * q;
                *aj = c * q - s * p;
            }
            let old = *di;
            *di = c * old + s * b;
            b = c * b - s * old;
        }
    }
    let scale = r
        .chunks_exact(nc)
        .enumerate()
        .fold(T::ZERO, |acc, (i, r_row)| {
            acc.max(r_row.get(i).copied().unwrap_or(T::ZERO).abs())
        });
    let tol = scale * T::EPSILON * T::from_usize(nc);
    for (i, (r_row, &di)) in r.chunks_exact(nc).zip(d.iter()).enumerate().rev() {
        let (head, tail) = coeffs.split_at_mut(i + 1);
        let mut sum = di;
        for (rij, cj) in r_row.iter().skip(i + 1).zip(tail.iter()) {
            sum = sum - *rij * *cj;
        }
        let rii = r_row.get(i).copied().unwrap_or(T::ZERO);
        if rii.abs() <= tol {
            return Err(bad("points", "the points do not fix the coefficients"));
        }
        if let Some(out) = head.last_mut() {
            *out = sum / rii;
        }
    }
    Ok(())
}

fn mean_square<T: Float>(
    coeffs: &[T],
    order: IndexOrder,
    norm: Normalisation,
    skip_piston: bool,
) -> Result<T, Error> {
    check_coeffs(coeffs)?;
    let mut sum = T::ZERO;
    for (i, &c) in coeffs.iter().enumerate() {
        let (n, m) = term_nm(order, i)?;
        if skip_piston && n == 0 {
            continue;
        }
        let w = match norm {
            Normalisation::Orthonormal => T::ONE,
            Normalisation::Unit => {
                let k = if m == 0 { T::ONE } else { T::TWO };
                T::ONE / (k * (T::from_usize(n) + T::ONE))
            }
        };
        sum = sum + c * c * w;
    }
    Ok(sum)
}

/// The root-mean-square wavefront error over the unit disc, piston left out. Use it as the
/// usual quality figure of a wavefront.
///
/// # Usage
///
/// The result is the root mean square of `W` minus its mean over the disc, in the unit of the
/// coefficients. It uses the orthogonality of the terms, so no sample points are needed.
///
/// # Errors
///
/// - [`Error::EmptySlice`] / [`Error::OrderTooLarge`] (name `"coeffs"`): empty or too long.
/// - [`Error::InvalidInput`] (name `"coeffs"`): a coefficient is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::zernike::{IndexOrder, Normalisation, zernike_rms};
/// // Orthonormal terms: the rms is the root of the sum of squares without piston.
/// let r = zernike_rms(&[7.0_f64, 3.0, 4.0], IndexOrder::Osa, Normalisation::Orthonormal).unwrap();
/// assert_eq!(r, 5.0);
/// ```
///
/// # See also
///
/// - [`zernike_rms_total`] with the piston included.
/// - [`zernike_fit`] to find the coefficients.
///
/// # References
///
/// - Method: `docs/methods/zernike.md#zernike_rms`
/// - No published source is cited; see the method section.
/// - Status: complete
pub fn zernike_rms<T: Float>(
    coeffs: &[T],
    order: IndexOrder,
    norm: Normalisation,
) -> Result<T, Error> {
    Ok(mean_square(coeffs, order, norm, true)?.sqrt())
}

/// The root-mean-square value of the wavefront over the unit disc, piston included. Use it
/// when the mean level also counts.
///
/// # Usage
///
/// As [`zernike_rms`], but the mean is not removed.
///
/// # Errors
///
/// The errors of [`zernike_rms`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::zernike::{IndexOrder, Normalisation, zernike_rms_total};
/// let r = zernike_rms_total(&[3.0_f64, 4.0], IndexOrder::Noll, Normalisation::Orthonormal).unwrap();
/// assert_eq!(r, 5.0);
/// ```
///
/// # See also
///
/// - [`zernike_rms`] with the piston left out.
///
/// # References
///
/// - Method: `docs/methods/zernike.md#zernike_rms_total`
/// - No published source is cited; see the method section.
/// - Status: complete
pub fn zernike_rms_total<T: Float>(
    coeffs: &[T],
    order: IndexOrder,
    norm: Normalisation,
) -> Result<T, Error> {
    Ok(mean_square(coeffs, order, norm, false)?.sqrt())
}

#[rustfmt::skip]
#[path = "generated/zernike.rs"]
mod forms;
pub use forms::*;
