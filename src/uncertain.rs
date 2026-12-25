//! Numbers with an uncertainty: the `_u` and `_propagate` forms of the polynomial evaluators.
//!
//! A `_u` function takes one [`Measured`] (value, standard deviation) for each real input, in the
//! order of the plain function, and gives the plain value with a propagated standard deviation.
//! The derivatives are exact: the three-term recurrence is differentiated to second order with a
//! private jet type, so a value-with-derivative output has its own exact gradient. All the
//! polynomials are smooth in `x` and in every parameter, so the only warnings are `near_limit`
//! ones: a parameter whose range `nominal +/- 2 std_dev` reaches the edge of its domain, and the
//! hole `lambda = 0` of the Gegenbauer family (the polynomial is smooth there, both sides use the
//! same recurrence, so the step across the seam is 0 and the result is a corner).
//! The order `n` stays a plain integer. Variance is `sum g_i g_j u_i u_j r_ij`; a `std_dev` of 0
//! is an exact input. A nonfinite result, such as a recurrence overflow, is unavailable.

#![expect(
    clippy::indexing_slicing,
    clippy::cast_precision_loss,
    reason = "const-generic arrays indexed by loops bounded by N; orders are small integers"
)]

use crate::chebyshev::{chebyshev_t, chebyshev_t_with_derivative, chebyshev_u_with_derivative};
use crate::error::Error;
use crate::family::Family;
use crate::float::Float;
use crate::gegenbauer::{gegenbauer_c, gegenbauer_c_with_derivative};
use crate::hermite::{
    hermite_h, hermite_h_with_derivative, hermite_he, hermite_he_with_derivative,
};
use crate::jacobi::{jacobi_p, jacobi_p_with_derivative};
use crate::laguerre::{
    gen_laguerre_l, gen_laguerre_l_with_derivative, laguerre_l, laguerre_l_with_derivative,
};
use crate::legendre::{legendre_p, legendre_p_with_derivative};
use core::fmt;
use core::ops::{Add, Div, Mul, Sub};

/// A measured number: a value and a standard deviation (same unit as the value).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// Makes a measured number; use it to wrap one input. The value is not checked here; the function that gets it checks its range.
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # Usage
    ///
    /// Wrap one input as a value and its standard deviation, in the unit of the value.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_orthopoly::Measured;
    /// let m = Measured::new(0.5_f64, 0.01)?;
    /// assert_eq!(m.value(), 0.5);
    /// # Ok::<(), ricemath_orthopoly::UncertainError>(())
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured`], [`crate::uncertain::chebyshev_t_u`].
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_nan() || !std_dev.is_finite() || std_dev < T::ZERO {
            return Err(UncertainError::BadStdDev { input: "" });
        }
        Ok(Self { value, std_dev })
    }
    /// Makes an exact number: the standard deviation is 0; use it for a sure input.
    ///
    /// # Usage
    ///
    /// Use for an input that has no uncertainty.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_orthopoly::Measured;
    /// assert_eq!(Measured::exact(0.5_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured`], [`crate::uncertain::chebyshev_t_u`].
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }
    /// The value; use it to read the nominal value.
    ///
    /// # Usage
    ///
    /// Reads the nominal value.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_orthopoly::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).value(), 2.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured`], [`crate::uncertain::chebyshev_t_u`].
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }
    /// The standard deviation; use it to read the spread.
    ///
    /// # Usage
    ///
    /// Reads the standard deviation.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_orthopoly::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured`], [`crate::uncertain::chebyshev_t_u`].
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value `+/- 2` standard deviations leaves the range of the input or reaches a corner.
    NearLimit,
}

/// A warning that names the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "near_limit: {}", self.input)
    }
}

/// A result with its standard deviation and an optional warning.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The value; the same bits as the plain result.
    pub value: T,
    /// The propagated standard deviation.
    pub std_dev: T,
    /// A `near_limit` warning, when there is one.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// An output that has no valid standard deviation, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// The reason.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// The errors of the uncertain calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN.
    BadStdDev {
        /// The input, or empty.
        input: &'static str,
    },
    /// The correlation matrix is not symmetric, has a diagonal other than 1 or is not positive semidefinite.
    BadCorrelation {
        /// The reason.
        reason: &'static str,
    },
    /// The only output is unavailable.
    Unavailable(Unavailable),
    /// The plain call refused its input.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => f.write_str("std_dev is negative, infinite or NaN"),
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => u.fmt(f),
            Self::Plain(e) => e.fmt(f),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output: the uncertain value and the full gradient
/// (the partial derivative for every input, an exact input too).
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The partial derivatives, in the order of the inputs.
    pub gradient: [T; N],
}

/// The result of a `with_derivative` function: the value and the slope, each available or not.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct ValueDerivative<T> {
    /// The polynomial value.
    pub value: Field<T>,
    /// The derivative with respect to `x`.
    pub derivative: Field<T>,
}

/// The `_propagate` result of a `with_derivative` function.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct PropagatedPair<T, const N: usize> {
    /// The polynomial value.
    pub value: Result<Propagated<T, N>, Unavailable>,
    /// The derivative with respect to `x`.
    pub derivative: Result<Propagated<T, N>, Unavailable>,
}

// ---------------------------------------------------------------------------------------------
// Second-order jets (private): value, gradient and Hessian in N variables.

#[derive(Clone, Copy)]
struct Jet<const N: usize> {
    v: f64,
    g: [f64; N],
    h: [[f64; N]; N],
}

impl<const N: usize> Jet<N> {
    fn cst(v: f64) -> Self {
        Self {
            v,
            g: [0.0; N],
            h: [[0.0; N]; N],
        }
    }
    fn var(i: usize, v: f64) -> Self {
        let mut j = Self::cst(v);
        j.g[i] = 1.0;
        j
    }
    fn inv(self) -> Self {
        let r = 1.0 / self.v;
        let mut o = Self::cst(r);
        for i in 0..N {
            o.g[i] = -self.g[i] * r * r;
            for j in 0..N {
                o.h[i][j] = -self.h[i][j] * r * r + 2.0 * self.g[i] * self.g[j] * r * r * r;
            }
        }
        o
    }
}

impl<const N: usize> Add for Jet<N> {
    type Output = Self;
    fn add(mut self, o: Self) -> Self {
        self.v += o.v;
        for i in 0..N {
            self.g[i] += o.g[i];
            for j in 0..N {
                self.h[i][j] += o.h[i][j];
            }
        }
        self
    }
}

impl<const N: usize> Sub for Jet<N> {
    type Output = Self;
    fn sub(mut self, o: Self) -> Self {
        self.v -= o.v;
        for i in 0..N {
            self.g[i] -= o.g[i];
            for j in 0..N {
                self.h[i][j] -= o.h[i][j];
            }
        }
        self
    }
}

impl<const N: usize> Mul for Jet<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        let mut r = Self::cst(self.v * o.v);
        for i in 0..N {
            r.g[i] = self.g[i] * o.v + self.v * o.g[i];
            for j in 0..N {
                r.h[i][j] = self.h[i][j] * o.v
                    + self.g[i] * o.g[j]
                    + self.g[j] * o.g[i]
                    + self.v * o.h[i][j];
            }
        }
        r
    }
}

impl<const N: usize> Div for Jet<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        #[expect(
            clippy::suspicious_arithmetic_impl,
            reason = "division is multiplication by the jet reciprocal"
        )]
        {
            self * o.inv()
        }
    }
}

type Coef<const N: usize> = fn(usize, &[Jet<N>; N]) -> (Jet<N>, Jet<N>, Jet<N>);

/// The recurrence `p_{k+1} = (A_k x + B_k) p_k - C_k p_{k-1}` in jets; the last variable is `x`.
fn poly<const N: usize>(n: usize, v: [f64; N], coef: Coef<N>) -> Jet<N> {
    let mut vars = [Jet::<N>::cst(0.0); N];
    for (i, slot) in vars.iter_mut().enumerate() {
        *slot = Jet::var(i, v[i]);
    }
    let (mut p0, mut p1) = (Jet::<N>::cst(0.0), Jet::<N>::cst(1.0));
    for k in 0..n {
        let (a, b, c) = coef(k, &vars);
        let p2 = (a * vars[N - 1] + b) * p1 - c * p0;
        if !p2.v.is_finite() {
            return Jet::cst(f64::NAN);
        }
        p0 = p1;
        p1 = p2;
    }
    p1
}

fn k_(k: usize) -> f64 {
    k as f64
}

// Coefficient jets of each family (A_k, B_k, C_k), written from the recurrence of DLMF 18.9.1.
type J1 = Jet<1>;

fn c_legendre(k: usize, _v: &[J1; 1]) -> (J1, J1, J1) {
    let k1 = k_(k + 1);
    (
        J1::cst((2 * k + 1) as f64 / k1),
        J1::cst(0.0),
        J1::cst(k_(k) / k1),
    )
}
fn c_cheb_t(k: usize, _v: &[J1; 1]) -> (J1, J1, J1) {
    (
        J1::cst(if k == 0 { 1.0 } else { 2.0 }),
        J1::cst(0.0),
        J1::cst(1.0),
    )
}
fn c_cheb_u(_k: usize, _v: &[J1; 1]) -> (J1, J1, J1) {
    (J1::cst(2.0), J1::cst(0.0), J1::cst(1.0))
}
fn c_herm_h(k: usize, _v: &[J1; 1]) -> (J1, J1, J1) {
    (J1::cst(2.0), J1::cst(0.0), J1::cst(2.0 * k_(k)))
}
fn c_herm_he(k: usize, _v: &[J1; 1]) -> (J1, J1, J1) {
    (J1::cst(1.0), J1::cst(0.0), J1::cst(k_(k)))
}
fn c_laguerre(k: usize, _v: &[J1; 1]) -> (J1, J1, J1) {
    let k1 = k_(k + 1);
    (
        J1::cst(-1.0 / k1),
        J1::cst((2 * k + 1) as f64 / k1),
        J1::cst(k_(k) / k1),
    )
}
fn c_gen_laguerre(k: usize, v: &[Jet<2>; 2]) -> (Jet<2>, Jet<2>, Jet<2>) {
    let k1 = Jet::<2>::cst(k_(k + 1));
    (
        Jet::cst(-1.0) / k1,
        (Jet::cst((2 * k + 1) as f64) + v[0]) / k1,
        (Jet::cst(k_(k)) + v[0]) / k1,
    )
}
fn c_gegenbauer(k: usize, v: &[Jet<2>; 2]) -> (Jet<2>, Jet<2>, Jet<2>) {
    let (j, next, two) = (
        Jet::<2>::cst(k_(k)),
        Jet::<2>::cst(k_(k + 1)),
        Jet::<2>::cst(2.0),
    );
    (
        two * (j + v[0]) / next,
        Jet::cst(0.0),
        (j + two * v[0] - Jet::cst(1.0)) / next,
    )
}
fn c_jacobi(k: usize, v: &[Jet<3>; 3]) -> (Jet<3>, Jet<3>, Jet<3>) {
    let two = Jet::<3>::cst(2.0);
    let one = Jet::<3>::cst(1.0);
    let (alpha, beta) = (v[0], v[1]);
    let sum = alpha + beta;
    if k == 0 {
        return ((sum + two) / two, (alpha - beta) / two, Jet::cst(0.0));
    }
    let j = Jet::<3>::cst(k_(k));
    let s = two * j + sum;
    let den = two * Jet::cst(k_(k + 1)) * (j + sum + one);
    (
        (s + one) * (s + two) / den,
        (s + one) * (alpha * alpha - beta * beta) / (den * s),
        two * (j + alpha) * (j + beta) * (s + two) / (den * s),
    )
}

// ---------------------------------------------------------------------------------------------
// Propagation.

fn to_f64s<T: Float, const N: usize>(a: &[T; N]) -> [f64; N] {
    let mut o = [0.0; N];
    for i in 0..N {
        o[i] = a[i].to_f64();
    }
    o
}

fn check_corr<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let tol = 1e-10;
    for i in 0..N {
        if (r[i][i] - 1.0)
            .abs()
            .partial_cmp(&tol)
            .is_none_or(core::cmp::Ordering::is_gt)
        {
            return Err(UncertainError::BadCorrelation {
                reason: "has a diagonal other than 1",
            });
        }
        for j in 0..i {
            if (r[i][j] - r[j][i])
                .abs()
                .partial_cmp(&tol)
                .is_none_or(core::cmp::Ordering::is_gt)
            {
                return Err(UncertainError::BadCorrelation {
                    reason: "is not symmetric",
                });
            }
        }
    }
    let mut a = *r;
    let bad = UncertainError::BadCorrelation {
        reason: "is not positive semidefinite",
    };
    for i in 0..N {
        let d = a[i][i];
        if d < -tol {
            return Err(bad);
        }
        if d <= tol {
            if (i + 1..N).any(|j| a[i][j].abs() > tol) {
                return Err(bad);
            }
            continue;
        }
        for p in i + 1..N {
            for q in i + 1..N {
                a[p][q] -= a[p][i] * a[i][q] / d;
            }
        }
    }
    Ok(())
}

/// The standard deviation `sqrt(g^T D R D g)`; an exact input adds nothing, whatever its slope.
fn combine<const N: usize>(g: &[f64; N], u: &[f64; N], r: Option<&[[f64; N]; N]>) -> f64 {
    let mut var = 0.0;
    for i in 0..N {
        for j in 0..N {
            if u[i] == 0.0 || u[j] == 0.0 {
                continue;
            }
            let rij = match r {
                Some(m) => m[i][j],
                None if i == j => 1.0,
                None => 0.0,
            };
            var += g[i] * g[j] * u[i] * u[j] * rij;
        }
    }
    if var > 0.0 { libm::sqrt(var) } else { 0.0 }
}

/// The domain of each input, for the `near_limit` warning.
struct Domain<const N: usize> {
    names: [&'static str; N],
    /// Open lower limit of the input.
    lower: [Option<f64>; N],
    /// The input has a hole at 0 (a corner with step 0).
    hole: [bool; N],
}

impl<const N: usize> Domain<N> {
    fn warning(&self, v: &[f64; N], u: &[f64; N]) -> Option<Warning> {
        for i in 0..N {
            let w = 2.0 * u[i];
            if u[i] > 0.0 {
                let low = self.lower[i].is_some_and(|l| v[i] - w <= l);
                let hole = self.hole[i] && v[i].abs() <= w;
                if low || hole {
                    return Some(Warning {
                        kind: WarningKind::NearLimit,
                        input: self.names[i],
                    });
                }
            }
        }
        None
    }
}

const OVERFLOW: Unavailable = Unavailable {
    reason: "the recurrence overflowed, so the derivative is not finite",
};

struct Prepared<const N: usize> {
    v: [f64; N],
    u: [f64; N],
    r: Option<[[f64; N]; N]>,
}

fn prepare<T: Float, const N: usize>(
    values: &[T; N],
    std_devs: &[T; N],
    corr: Option<&[[T; N]; N]>,
    dom: &Domain<N>,
) -> Result<Prepared<N>, UncertainError> {
    let u = to_f64s(std_devs);
    for i in 0..N {
        if u[i].is_nan() || !u[i].is_finite() || u[i] < 0.0 {
            return Err(UncertainError::BadStdDev {
                input: dom.names[i],
            });
        }
    }
    let r = match corr {
        Some(m) => {
            let mut o = [[0.0; N]; N];
            for i in 0..N {
                o[i] = to_f64s(&m[i]);
            }
            check_corr(&o)?;
            Some(o)
        }
        None => None,
    };
    Ok(Prepared {
        v: to_f64s(values),
        u,
        r,
    })
}

fn finish<T: Float, const N: usize>(
    value: T,
    g: &[f64; N],
    p: &Prepared<N>,
    dom: &Domain<N>,
) -> Result<Propagated<T, N>, Unavailable> {
    if !value.is_finite() || g.iter().any(|x| !x.is_finite()) {
        return Err(OVERFLOW);
    }
    let sd = T::from_f64(combine(g, &p.u, p.r.as_ref()));
    let mut gradient = [T::ZERO; N];
    for i in 0..N {
        gradient[i] = T::from_f64(g[i]);
        if !gradient[i].is_finite() {
            return Err(OVERFLOW);
        }
    }
    if !sd.is_finite() {
        return Err(OVERFLOW);
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev: sd,
            warning: dom.warning(&p.v, &p.u),
        },
        gradient,
    })
}

type Inputs<'a, T, const N: usize> = (&'a [T; N], &'a [T; N], Option<&'a [[T; N]; N]>);

fn single<T: Float, const N: usize>(
    n: usize,
    plain: Result<T, Error>,
    inputs: Inputs<'_, T, N>,
    dom: &Domain<N>,
    coef: Coef<N>,
) -> Result<Propagated<T, N>, UncertainError> {
    let value = plain?;
    let p = prepare(inputs.0, inputs.1, inputs.2, dom)?;
    let jet = poly(n, p.v, coef);
    finish(value, &jet.g, &p, dom).map_err(UncertainError::Unavailable)
}

fn pair<T: Float, const N: usize>(
    n: usize,
    plain: Result<(T, T), Error>,
    inputs: Inputs<'_, T, N>,
    dom: &Domain<N>,
    coef: Coef<N>,
) -> Result<PropagatedPair<T, N>, UncertainError> {
    let (pv, pd) = plain?;
    let p = prepare(inputs.0, inputs.1, inputs.2, dom)?;
    let jet = poly(n, p.v, coef);
    let value = finish(pv, &jet.g, &p, dom);
    let derivative = finish(pd, &jet.h[N - 1], &p, dom);
    if let (Err(e), Err(_)) = (&value, &derivative) {
        return Err(UncertainError::Unavailable(*e));
    }
    Ok(PropagatedPair { value, derivative })
}

fn to_field<T, const N: usize>(r: Result<Propagated<T, N>, Unavailable>) -> Field<T> {
    r.map(|p| p.output)
}

fn dom1() -> Domain<1> {
    Domain {
        names: ["x"],
        lower: [None],
        hole: [false],
    }
}
fn dom_gegenbauer() -> Domain<2> {
    Domain {
        names: ["lambda", "x"],
        lower: [Some(-0.5), None],
        hole: [true, false],
    }
}
fn dom_alpha() -> Domain<2> {
    Domain {
        names: ["alpha", "x"],
        lower: [Some(-1.0), None],
        hole: [false, false],
    }
}
fn dom_jacobi() -> Domain<3> {
    Domain {
        names: ["alpha", "beta", "x"],
        lower: [Some(-1.0), Some(-1.0), None],
        hole: [false, false, false],
    }
}

/// The uncertain form of [`chebyshev_t`]: one [`Measured`] for each real input, in the order of the plain function. The value has the bits of the plain result; the standard deviation is propagated with the exact gradient. Use it when the inputs are measured.
///
/// # Usage
///
/// Use when the inputs are measured. The order `n` stays a plain integer. An input within 2 standard deviations of its limit gives the `near_limit` warning.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its input; [`UncertainError::Unavailable`] when the recurrence overflows.
///
/// # How it fits
///
/// The `_propagate` form gives the gradient and takes a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{chebyshev_t_u, Measured};
/// let r = chebyshev_t_u(2, Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`chebyshev_t`] for the plain call.
/// - [`chebyshev_t_propagate`] for the gradient and correlations.
pub fn chebyshev_t_u<T: Float>(n: usize, x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let v = [x].map(|m| m.value());
    let s = [x].map(|m| m.std_dev());
    single(n, chebyshev_t(n, v[0]), (&v, &s, None), &dom1(), c_cheb_t).map(|p| p.output)
}

/// The lower-level form of [`chebyshev_t_u`]: arrays of values and standard deviations, an optional correlation matrix, and the full gradient (also for an exact input). Use it for correlated inputs or for the gradient.
///
/// # Usage
///
/// The correlation matrix is symmetric, has a unit diagonal and is positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # How it fits
///
/// The same calculation as the `_u` form, with a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::chebyshev_t_propagate;
/// let r = chebyshev_t_propagate(2, &[0.5], &[0.01; 1], None).unwrap();
/// assert!(r.gradient.iter().all(|g: &f64| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`chebyshev_t_u`] for the call without a matrix.
pub fn chebyshev_t_propagate<T: Float>(
    n: usize,
    values: &[T; 1],
    std_devs: &[T; 1],
    corr: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let v = values;
    single(
        n,
        chebyshev_t(n, v[0]),
        (values, std_devs, corr),
        &dom1(),
        c_cheb_t,
    )
}

/// The uncertain form of [`chebyshev_t_with_derivative`]: one [`Measured`] for each real input, in the order of the plain function. The value has the bits of the plain result; the standard deviation is propagated with the exact gradient. Use it when the inputs are measured.
///
/// # Usage
///
/// Use when the inputs are measured. The order `n` stays a plain integer. An input within 2 standard deviations of its limit gives the `near_limit` warning.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its input; [`UncertainError::Unavailable`] when the recurrence overflows.
///
/// # How it fits
///
/// The `_propagate` form gives the gradient and takes a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{chebyshev_t_with_derivative_u, Measured};
/// let r = chebyshev_t_with_derivative_u(2, Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert!(r.value.is_ok() && r.derivative.is_ok());
/// ```
///
/// # See also
///
/// - [`chebyshev_t_with_derivative`] for the plain call.
/// - [`chebyshev_t_with_derivative_propagate`] for the gradient and correlations.
pub fn chebyshev_t_with_derivative_u<T: Float>(
    n: usize,
    x: Measured<T>,
) -> Result<ValueDerivative<T>, UncertainError> {
    let v = [x].map(|m| m.value());
    let s = [x].map(|m| m.std_dev());
    pair(
        n,
        chebyshev_t_with_derivative(n, v[0]),
        (&v, &s, None),
        &dom1(),
        c_cheb_t,
    )
    .map(|p| ValueDerivative {
        value: to_field(p.value),
        derivative: to_field(p.derivative),
    })
}

/// The lower-level form of [`chebyshev_t_with_derivative_u`]: arrays of values and standard deviations, an optional correlation matrix, and the full gradient (also for an exact input). Use it for correlated inputs or for the gradient.
///
/// # Usage
///
/// The correlation matrix is symmetric, has a unit diagonal and is positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # How it fits
///
/// The same calculation as the `_u` form, with a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::chebyshev_t_with_derivative_propagate;
/// let r = chebyshev_t_with_derivative_propagate(2, &[0.5], &[0.01; 1], None).unwrap();
/// assert!(r.value.is_ok());
/// ```
///
/// # See also
///
/// - [`chebyshev_t_with_derivative_u`] for the call without a matrix.
pub fn chebyshev_t_with_derivative_propagate<T: Float>(
    n: usize,
    values: &[T; 1],
    std_devs: &[T; 1],
    corr: Option<&[[T; 1]; 1]>,
) -> Result<PropagatedPair<T, 1>, UncertainError> {
    let v = values;
    pair(
        n,
        chebyshev_t_with_derivative(n, v[0]),
        (values, std_devs, corr),
        &dom1(),
        c_cheb_t,
    )
}

/// The uncertain form of [`chebyshev_u_with_derivative`]: one [`Measured`] for each real input, in the order of the plain function. The value has the bits of the plain result; the standard deviation is propagated with the exact gradient. Use it when the inputs are measured.
///
/// # Usage
///
/// Use when the inputs are measured. The order `n` stays a plain integer. An input within 2 standard deviations of its limit gives the `near_limit` warning.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its input; [`UncertainError::Unavailable`] when the recurrence overflows.
///
/// # How it fits
///
/// The `_propagate` form gives the gradient and takes a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{chebyshev_u_with_derivative_u, Measured};
/// let r = chebyshev_u_with_derivative_u(2, Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert!(r.value.is_ok() && r.derivative.is_ok());
/// ```
///
/// # See also
///
/// - [`chebyshev_u_with_derivative`] for the plain call.
/// - [`chebyshev_u_with_derivative_propagate`] for the gradient and correlations.
pub fn chebyshev_u_with_derivative_u<T: Float>(
    n: usize,
    x: Measured<T>,
) -> Result<ValueDerivative<T>, UncertainError> {
    let v = [x].map(|m| m.value());
    let s = [x].map(|m| m.std_dev());
    pair(
        n,
        chebyshev_u_with_derivative(n, v[0]),
        (&v, &s, None),
        &dom1(),
        c_cheb_u,
    )
    .map(|p| ValueDerivative {
        value: to_field(p.value),
        derivative: to_field(p.derivative),
    })
}

/// The lower-level form of [`chebyshev_u_with_derivative_u`]: arrays of values and standard deviations, an optional correlation matrix, and the full gradient (also for an exact input). Use it for correlated inputs or for the gradient.
///
/// # Usage
///
/// The correlation matrix is symmetric, has a unit diagonal and is positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # How it fits
///
/// The same calculation as the `_u` form, with a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::chebyshev_u_with_derivative_propagate;
/// let r = chebyshev_u_with_derivative_propagate(2, &[0.5], &[0.01; 1], None).unwrap();
/// assert!(r.value.is_ok());
/// ```
///
/// # See also
///
/// - [`chebyshev_u_with_derivative_u`] for the call without a matrix.
pub fn chebyshev_u_with_derivative_propagate<T: Float>(
    n: usize,
    values: &[T; 1],
    std_devs: &[T; 1],
    corr: Option<&[[T; 1]; 1]>,
) -> Result<PropagatedPair<T, 1>, UncertainError> {
    let v = values;
    pair(
        n,
        chebyshev_u_with_derivative(n, v[0]),
        (values, std_devs, corr),
        &dom1(),
        c_cheb_u,
    )
}

/// The uncertain form of [`gegenbauer_c`]: one [`Measured`] for each real input, in the order of the plain function. The value has the bits of the plain result; the standard deviation is propagated with the exact gradient. Use it when the inputs are measured.
///
/// # Usage
///
/// Use when the inputs are measured. The order `n` stays a plain integer. An input within 2 standard deviations of its limit gives the `near_limit` warning.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its input; [`UncertainError::Unavailable`] when the recurrence overflows.
///
/// # How it fits
///
/// The `_propagate` form gives the gradient and takes a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{gegenbauer_c_u, Measured};
/// let r = gegenbauer_c_u(2, Measured::new(1.5_f64, 0.01).unwrap(), Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`gegenbauer_c`] for the plain call.
/// - [`gegenbauer_c_propagate`] for the gradient and correlations.
pub fn gegenbauer_c_u<T: Float>(
    n: usize,
    lambda: Measured<T>,
    x: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = [lambda, x].map(|m| m.value());
    let s = [lambda, x].map(|m| m.std_dev());
    single(
        n,
        gegenbauer_c(n, v[0], v[1]),
        (&v, &s, None),
        &dom_gegenbauer(),
        c_gegenbauer,
    )
    .map(|p| p.output)
}

/// The lower-level form of [`gegenbauer_c_u`]: arrays of values and standard deviations, an optional correlation matrix, and the full gradient (also for an exact input). Use it for correlated inputs or for the gradient.
///
/// # Usage
///
/// The correlation matrix is symmetric, has a unit diagonal and is positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # How it fits
///
/// The same calculation as the `_u` form, with a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::gegenbauer_c_propagate;
/// let r = gegenbauer_c_propagate(2, &[1.5, 0.5], &[0.01; 2], None).unwrap();
/// assert!(r.gradient.iter().all(|g: &f64| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`gegenbauer_c_u`] for the call without a matrix.
pub fn gegenbauer_c_propagate<T: Float>(
    n: usize,
    values: &[T; 2],
    std_devs: &[T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let v = values;
    single(
        n,
        gegenbauer_c(n, v[0], v[1]),
        (values, std_devs, corr),
        &dom_gegenbauer(),
        c_gegenbauer,
    )
}

/// The uncertain form of [`gegenbauer_c_with_derivative`]: one [`Measured`] for each real input, in the order of the plain function. The value has the bits of the plain result; the standard deviation is propagated with the exact gradient. Use it when the inputs are measured.
///
/// # Usage
///
/// Use when the inputs are measured. The order `n` stays a plain integer. An input within 2 standard deviations of its limit gives the `near_limit` warning.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its input; [`UncertainError::Unavailable`] when the recurrence overflows.
///
/// # How it fits
///
/// The `_propagate` form gives the gradient and takes a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{gegenbauer_c_with_derivative_u, Measured};
/// let r = gegenbauer_c_with_derivative_u(2, Measured::new(1.5_f64, 0.01).unwrap(), Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert!(r.value.is_ok() && r.derivative.is_ok());
/// ```
///
/// # See also
///
/// - [`gegenbauer_c_with_derivative`] for the plain call.
/// - [`gegenbauer_c_with_derivative_propagate`] for the gradient and correlations.
pub fn gegenbauer_c_with_derivative_u<T: Float>(
    n: usize,
    lambda: Measured<T>,
    x: Measured<T>,
) -> Result<ValueDerivative<T>, UncertainError> {
    let v = [lambda, x].map(|m| m.value());
    let s = [lambda, x].map(|m| m.std_dev());
    pair(
        n,
        gegenbauer_c_with_derivative(n, v[0], v[1]),
        (&v, &s, None),
        &dom_gegenbauer(),
        c_gegenbauer,
    )
    .map(|p| ValueDerivative {
        value: to_field(p.value),
        derivative: to_field(p.derivative),
    })
}

/// The lower-level form of [`gegenbauer_c_with_derivative_u`]: arrays of values and standard deviations, an optional correlation matrix, and the full gradient (also for an exact input). Use it for correlated inputs or for the gradient.
///
/// # Usage
///
/// The correlation matrix is symmetric, has a unit diagonal and is positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # How it fits
///
/// The same calculation as the `_u` form, with a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::gegenbauer_c_with_derivative_propagate;
/// let r = gegenbauer_c_with_derivative_propagate(2, &[1.5, 0.5], &[0.01; 2], None).unwrap();
/// assert!(r.value.is_ok());
/// ```
///
/// # See also
///
/// - [`gegenbauer_c_with_derivative_u`] for the call without a matrix.
pub fn gegenbauer_c_with_derivative_propagate<T: Float>(
    n: usize,
    values: &[T; 2],
    std_devs: &[T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<PropagatedPair<T, 2>, UncertainError> {
    let v = values;
    pair(
        n,
        gegenbauer_c_with_derivative(n, v[0], v[1]),
        (values, std_devs, corr),
        &dom_gegenbauer(),
        c_gegenbauer,
    )
}

/// The uncertain form of [`hermite_h`]: one [`Measured`] for each real input, in the order of the plain function. The value has the bits of the plain result; the standard deviation is propagated with the exact gradient. Use it when the inputs are measured.
///
/// # Usage
///
/// Use when the inputs are measured. The order `n` stays a plain integer. An input within 2 standard deviations of its limit gives the `near_limit` warning.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its input; [`UncertainError::Unavailable`] when the recurrence overflows.
///
/// # How it fits
///
/// The `_propagate` form gives the gradient and takes a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{hermite_h_u, Measured};
/// let r = hermite_h_u(2, Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`hermite_h`] for the plain call.
/// - [`hermite_h_propagate`] for the gradient and correlations.
pub fn hermite_h_u<T: Float>(n: usize, x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let v = [x].map(|m| m.value());
    let s = [x].map(|m| m.std_dev());
    single(n, hermite_h(n, v[0]), (&v, &s, None), &dom1(), c_herm_h).map(|p| p.output)
}

/// The lower-level form of [`hermite_h_u`]: arrays of values and standard deviations, an optional correlation matrix, and the full gradient (also for an exact input). Use it for correlated inputs or for the gradient.
///
/// # Usage
///
/// The correlation matrix is symmetric, has a unit diagonal and is positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # How it fits
///
/// The same calculation as the `_u` form, with a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::hermite_h_propagate;
/// let r = hermite_h_propagate(2, &[0.5], &[0.01; 1], None).unwrap();
/// assert!(r.gradient.iter().all(|g: &f64| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`hermite_h_u`] for the call without a matrix.
pub fn hermite_h_propagate<T: Float>(
    n: usize,
    values: &[T; 1],
    std_devs: &[T; 1],
    corr: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let v = values;
    single(
        n,
        hermite_h(n, v[0]),
        (values, std_devs, corr),
        &dom1(),
        c_herm_h,
    )
}

/// The uncertain form of [`hermite_h_with_derivative`]: one [`Measured`] for each real input, in the order of the plain function. The value has the bits of the plain result; the standard deviation is propagated with the exact gradient. Use it when the inputs are measured.
///
/// # Usage
///
/// Use when the inputs are measured. The order `n` stays a plain integer. An input within 2 standard deviations of its limit gives the `near_limit` warning.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its input; [`UncertainError::Unavailable`] when the recurrence overflows.
///
/// # How it fits
///
/// The `_propagate` form gives the gradient and takes a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{hermite_h_with_derivative_u, Measured};
/// let r = hermite_h_with_derivative_u(2, Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert!(r.value.is_ok() && r.derivative.is_ok());
/// ```
///
/// # See also
///
/// - [`hermite_h_with_derivative`] for the plain call.
/// - [`hermite_h_with_derivative_propagate`] for the gradient and correlations.
pub fn hermite_h_with_derivative_u<T: Float>(
    n: usize,
    x: Measured<T>,
) -> Result<ValueDerivative<T>, UncertainError> {
    let v = [x].map(|m| m.value());
    let s = [x].map(|m| m.std_dev());
    pair(
        n,
        hermite_h_with_derivative(n, v[0]),
        (&v, &s, None),
        &dom1(),
        c_herm_h,
    )
    .map(|p| ValueDerivative {
        value: to_field(p.value),
        derivative: to_field(p.derivative),
    })
}

/// The lower-level form of [`hermite_h_with_derivative_u`]: arrays of values and standard deviations, an optional correlation matrix, and the full gradient (also for an exact input). Use it for correlated inputs or for the gradient.
///
/// # Usage
///
/// The correlation matrix is symmetric, has a unit diagonal and is positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # How it fits
///
/// The same calculation as the `_u` form, with a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::hermite_h_with_derivative_propagate;
/// let r = hermite_h_with_derivative_propagate(2, &[0.5], &[0.01; 1], None).unwrap();
/// assert!(r.value.is_ok());
/// ```
///
/// # See also
///
/// - [`hermite_h_with_derivative_u`] for the call without a matrix.
pub fn hermite_h_with_derivative_propagate<T: Float>(
    n: usize,
    values: &[T; 1],
    std_devs: &[T; 1],
    corr: Option<&[[T; 1]; 1]>,
) -> Result<PropagatedPair<T, 1>, UncertainError> {
    let v = values;
    pair(
        n,
        hermite_h_with_derivative(n, v[0]),
        (values, std_devs, corr),
        &dom1(),
        c_herm_h,
    )
}

/// The uncertain form of [`hermite_he`]: one [`Measured`] for each real input, in the order of the plain function. The value has the bits of the plain result; the standard deviation is propagated with the exact gradient. Use it when the inputs are measured.
///
/// # Usage
///
/// Use when the inputs are measured. The order `n` stays a plain integer. An input within 2 standard deviations of its limit gives the `near_limit` warning.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its input; [`UncertainError::Unavailable`] when the recurrence overflows.
///
/// # How it fits
///
/// The `_propagate` form gives the gradient and takes a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{hermite_he_u, Measured};
/// let r = hermite_he_u(2, Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`hermite_he`] for the plain call.
/// - [`hermite_he_propagate`] for the gradient and correlations.
pub fn hermite_he_u<T: Float>(n: usize, x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let v = [x].map(|m| m.value());
    let s = [x].map(|m| m.std_dev());
    single(n, hermite_he(n, v[0]), (&v, &s, None), &dom1(), c_herm_he).map(|p| p.output)
}

/// The lower-level form of [`hermite_he_u`]: arrays of values and standard deviations, an optional correlation matrix, and the full gradient (also for an exact input). Use it for correlated inputs or for the gradient.
///
/// # Usage
///
/// The correlation matrix is symmetric, has a unit diagonal and is positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # How it fits
///
/// The same calculation as the `_u` form, with a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::hermite_he_propagate;
/// let r = hermite_he_propagate(2, &[0.5], &[0.01; 1], None).unwrap();
/// assert!(r.gradient.iter().all(|g: &f64| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`hermite_he_u`] for the call without a matrix.
pub fn hermite_he_propagate<T: Float>(
    n: usize,
    values: &[T; 1],
    std_devs: &[T; 1],
    corr: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let v = values;
    single(
        n,
        hermite_he(n, v[0]),
        (values, std_devs, corr),
        &dom1(),
        c_herm_he,
    )
}

/// The uncertain form of [`hermite_he_with_derivative`]: one [`Measured`] for each real input, in the order of the plain function. The value has the bits of the plain result; the standard deviation is propagated with the exact gradient. Use it when the inputs are measured.
///
/// # Usage
///
/// Use when the inputs are measured. The order `n` stays a plain integer. An input within 2 standard deviations of its limit gives the `near_limit` warning.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its input; [`UncertainError::Unavailable`] when the recurrence overflows.
///
/// # How it fits
///
/// The `_propagate` form gives the gradient and takes a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{hermite_he_with_derivative_u, Measured};
/// let r = hermite_he_with_derivative_u(2, Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert!(r.value.is_ok() && r.derivative.is_ok());
/// ```
///
/// # See also
///
/// - [`hermite_he_with_derivative`] for the plain call.
/// - [`hermite_he_with_derivative_propagate`] for the gradient and correlations.
pub fn hermite_he_with_derivative_u<T: Float>(
    n: usize,
    x: Measured<T>,
) -> Result<ValueDerivative<T>, UncertainError> {
    let v = [x].map(|m| m.value());
    let s = [x].map(|m| m.std_dev());
    pair(
        n,
        hermite_he_with_derivative(n, v[0]),
        (&v, &s, None),
        &dom1(),
        c_herm_he,
    )
    .map(|p| ValueDerivative {
        value: to_field(p.value),
        derivative: to_field(p.derivative),
    })
}

/// The lower-level form of [`hermite_he_with_derivative_u`]: arrays of values and standard deviations, an optional correlation matrix, and the full gradient (also for an exact input). Use it for correlated inputs or for the gradient.
///
/// # Usage
///
/// The correlation matrix is symmetric, has a unit diagonal and is positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # How it fits
///
/// The same calculation as the `_u` form, with a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::hermite_he_with_derivative_propagate;
/// let r = hermite_he_with_derivative_propagate(2, &[0.5], &[0.01; 1], None).unwrap();
/// assert!(r.value.is_ok());
/// ```
///
/// # See also
///
/// - [`hermite_he_with_derivative_u`] for the call without a matrix.
pub fn hermite_he_with_derivative_propagate<T: Float>(
    n: usize,
    values: &[T; 1],
    std_devs: &[T; 1],
    corr: Option<&[[T; 1]; 1]>,
) -> Result<PropagatedPair<T, 1>, UncertainError> {
    let v = values;
    pair(
        n,
        hermite_he_with_derivative(n, v[0]),
        (values, std_devs, corr),
        &dom1(),
        c_herm_he,
    )
}

/// The uncertain form of [`jacobi_p`]: one [`Measured`] for each real input, in the order of the plain function. The value has the bits of the plain result; the standard deviation is propagated with the exact gradient. Use it when the inputs are measured.
///
/// # Usage
///
/// Use when the inputs are measured. The order `n` stays a plain integer. An input within 2 standard deviations of its limit gives the `near_limit` warning.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its input; [`UncertainError::Unavailable`] when the recurrence overflows.
///
/// # How it fits
///
/// The `_propagate` form gives the gradient and takes a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{jacobi_p_u, Measured};
/// let r = jacobi_p_u(2, Measured::new(0.5_f64, 0.01).unwrap(), Measured::new(0.25_f64, 0.01).unwrap(), Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`jacobi_p`] for the plain call.
/// - [`jacobi_p_propagate`] for the gradient and correlations.
pub fn jacobi_p_u<T: Float>(
    n: usize,
    alpha: Measured<T>,
    beta: Measured<T>,
    x: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = [alpha, beta, x].map(|m| m.value());
    let s = [alpha, beta, x].map(|m| m.std_dev());
    single(
        n,
        jacobi_p(n, v[0], v[1], v[2]),
        (&v, &s, None),
        &dom_jacobi(),
        c_jacobi,
    )
    .map(|p| p.output)
}

/// The lower-level form of [`jacobi_p_u`]: arrays of values and standard deviations, an optional correlation matrix, and the full gradient (also for an exact input). Use it for correlated inputs or for the gradient.
///
/// # Usage
///
/// The correlation matrix is symmetric, has a unit diagonal and is positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # How it fits
///
/// The same calculation as the `_u` form, with a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::jacobi_p_propagate;
/// let r = jacobi_p_propagate(2, &[0.5, 0.25, 0.5], &[0.01; 3], None).unwrap();
/// assert!(r.gradient.iter().all(|g: &f64| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`jacobi_p_u`] for the call without a matrix.
pub fn jacobi_p_propagate<T: Float>(
    n: usize,
    values: &[T; 3],
    std_devs: &[T; 3],
    corr: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let v = values;
    single(
        n,
        jacobi_p(n, v[0], v[1], v[2]),
        (values, std_devs, corr),
        &dom_jacobi(),
        c_jacobi,
    )
}

/// The uncertain form of [`jacobi_p_with_derivative`]: one [`Measured`] for each real input, in the order of the plain function. The value has the bits of the plain result; the standard deviation is propagated with the exact gradient. Use it when the inputs are measured.
///
/// # Usage
///
/// Use when the inputs are measured. The order `n` stays a plain integer. An input within 2 standard deviations of its limit gives the `near_limit` warning.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its input; [`UncertainError::Unavailable`] when the recurrence overflows.
///
/// # How it fits
///
/// The `_propagate` form gives the gradient and takes a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{jacobi_p_with_derivative_u, Measured};
/// let r = jacobi_p_with_derivative_u(2, Measured::new(0.5_f64, 0.01).unwrap(), Measured::new(0.25_f64, 0.01).unwrap(), Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert!(r.value.is_ok() && r.derivative.is_ok());
/// ```
///
/// # See also
///
/// - [`jacobi_p_with_derivative`] for the plain call.
/// - [`jacobi_p_with_derivative_propagate`] for the gradient and correlations.
pub fn jacobi_p_with_derivative_u<T: Float>(
    n: usize,
    alpha: Measured<T>,
    beta: Measured<T>,
    x: Measured<T>,
) -> Result<ValueDerivative<T>, UncertainError> {
    let v = [alpha, beta, x].map(|m| m.value());
    let s = [alpha, beta, x].map(|m| m.std_dev());
    pair(
        n,
        jacobi_p_with_derivative(n, v[0], v[1], v[2]),
        (&v, &s, None),
        &dom_jacobi(),
        c_jacobi,
    )
    .map(|p| ValueDerivative {
        value: to_field(p.value),
        derivative: to_field(p.derivative),
    })
}

/// The lower-level form of [`jacobi_p_with_derivative_u`]: arrays of values and standard deviations, an optional correlation matrix, and the full gradient (also for an exact input). Use it for correlated inputs or for the gradient.
///
/// # Usage
///
/// The correlation matrix is symmetric, has a unit diagonal and is positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # How it fits
///
/// The same calculation as the `_u` form, with a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::jacobi_p_with_derivative_propagate;
/// let r = jacobi_p_with_derivative_propagate(2, &[0.5, 0.25, 0.5], &[0.01; 3], None).unwrap();
/// assert!(r.value.is_ok());
/// ```
///
/// # See also
///
/// - [`jacobi_p_with_derivative_u`] for the call without a matrix.
pub fn jacobi_p_with_derivative_propagate<T: Float>(
    n: usize,
    values: &[T; 3],
    std_devs: &[T; 3],
    corr: Option<&[[T; 3]; 3]>,
) -> Result<PropagatedPair<T, 3>, UncertainError> {
    let v = values;
    pair(
        n,
        jacobi_p_with_derivative(n, v[0], v[1], v[2]),
        (values, std_devs, corr),
        &dom_jacobi(),
        c_jacobi,
    )
}

/// The uncertain form of [`laguerre_l`]: one [`Measured`] for each real input, in the order of the plain function. The value has the bits of the plain result; the standard deviation is propagated with the exact gradient. Use it when the inputs are measured.
///
/// # Usage
///
/// Use when the inputs are measured. The order `n` stays a plain integer. An input within 2 standard deviations of its limit gives the `near_limit` warning.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its input; [`UncertainError::Unavailable`] when the recurrence overflows.
///
/// # How it fits
///
/// The `_propagate` form gives the gradient and takes a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{laguerre_l_u, Measured};
/// let r = laguerre_l_u(2, Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`laguerre_l`] for the plain call.
/// - [`laguerre_l_propagate`] for the gradient and correlations.
pub fn laguerre_l_u<T: Float>(n: usize, x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let v = [x].map(|m| m.value());
    let s = [x].map(|m| m.std_dev());
    single(n, laguerre_l(n, v[0]), (&v, &s, None), &dom1(), c_laguerre).map(|p| p.output)
}

/// The lower-level form of [`laguerre_l_u`]: arrays of values and standard deviations, an optional correlation matrix, and the full gradient (also for an exact input). Use it for correlated inputs or for the gradient.
///
/// # Usage
///
/// The correlation matrix is symmetric, has a unit diagonal and is positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # How it fits
///
/// The same calculation as the `_u` form, with a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::laguerre_l_propagate;
/// let r = laguerre_l_propagate(2, &[0.5], &[0.01; 1], None).unwrap();
/// assert!(r.gradient.iter().all(|g: &f64| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`laguerre_l_u`] for the call without a matrix.
pub fn laguerre_l_propagate<T: Float>(
    n: usize,
    values: &[T; 1],
    std_devs: &[T; 1],
    corr: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let v = values;
    single(
        n,
        laguerre_l(n, v[0]),
        (values, std_devs, corr),
        &dom1(),
        c_laguerre,
    )
}

/// The uncertain form of [`laguerre_l_with_derivative`]: one [`Measured`] for each real input, in the order of the plain function. The value has the bits of the plain result; the standard deviation is propagated with the exact gradient. Use it when the inputs are measured.
///
/// # Usage
///
/// Use when the inputs are measured. The order `n` stays a plain integer. An input within 2 standard deviations of its limit gives the `near_limit` warning.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its input; [`UncertainError::Unavailable`] when the recurrence overflows.
///
/// # How it fits
///
/// The `_propagate` form gives the gradient and takes a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{laguerre_l_with_derivative_u, Measured};
/// let r = laguerre_l_with_derivative_u(2, Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert!(r.value.is_ok() && r.derivative.is_ok());
/// ```
///
/// # See also
///
/// - [`laguerre_l_with_derivative`] for the plain call.
/// - [`laguerre_l_with_derivative_propagate`] for the gradient and correlations.
pub fn laguerre_l_with_derivative_u<T: Float>(
    n: usize,
    x: Measured<T>,
) -> Result<ValueDerivative<T>, UncertainError> {
    let v = [x].map(|m| m.value());
    let s = [x].map(|m| m.std_dev());
    pair(
        n,
        laguerre_l_with_derivative(n, v[0]),
        (&v, &s, None),
        &dom1(),
        c_laguerre,
    )
    .map(|p| ValueDerivative {
        value: to_field(p.value),
        derivative: to_field(p.derivative),
    })
}

/// The lower-level form of [`laguerre_l_with_derivative_u`]: arrays of values and standard deviations, an optional correlation matrix, and the full gradient (also for an exact input). Use it for correlated inputs or for the gradient.
///
/// # Usage
///
/// The correlation matrix is symmetric, has a unit diagonal and is positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # How it fits
///
/// The same calculation as the `_u` form, with a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::laguerre_l_with_derivative_propagate;
/// let r = laguerre_l_with_derivative_propagate(2, &[0.5], &[0.01; 1], None).unwrap();
/// assert!(r.value.is_ok());
/// ```
///
/// # See also
///
/// - [`laguerre_l_with_derivative_u`] for the call without a matrix.
pub fn laguerre_l_with_derivative_propagate<T: Float>(
    n: usize,
    values: &[T; 1],
    std_devs: &[T; 1],
    corr: Option<&[[T; 1]; 1]>,
) -> Result<PropagatedPair<T, 1>, UncertainError> {
    let v = values;
    pair(
        n,
        laguerre_l_with_derivative(n, v[0]),
        (values, std_devs, corr),
        &dom1(),
        c_laguerre,
    )
}

/// The uncertain form of [`gen_laguerre_l`]: one [`Measured`] for each real input, in the order of the plain function. The value has the bits of the plain result; the standard deviation is propagated with the exact gradient. Use it when the inputs are measured.
///
/// # Usage
///
/// Use when the inputs are measured. The order `n` stays a plain integer. An input within 2 standard deviations of its limit gives the `near_limit` warning.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its input; [`UncertainError::Unavailable`] when the recurrence overflows.
///
/// # How it fits
///
/// The `_propagate` form gives the gradient and takes a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{gen_laguerre_l_u, Measured};
/// let r = gen_laguerre_l_u(2, Measured::new(0.5_f64, 0.01).unwrap(), Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`gen_laguerre_l`] for the plain call.
/// - [`gen_laguerre_l_propagate`] for the gradient and correlations.
pub fn gen_laguerre_l_u<T: Float>(
    n: usize,
    alpha: Measured<T>,
    x: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = [alpha, x].map(|m| m.value());
    let s = [alpha, x].map(|m| m.std_dev());
    single(
        n,
        gen_laguerre_l(n, v[0], v[1]),
        (&v, &s, None),
        &dom_alpha(),
        c_gen_laguerre,
    )
    .map(|p| p.output)
}

/// The lower-level form of [`gen_laguerre_l_u`]: arrays of values and standard deviations, an optional correlation matrix, and the full gradient (also for an exact input). Use it for correlated inputs or for the gradient.
///
/// # Usage
///
/// The correlation matrix is symmetric, has a unit diagonal and is positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # How it fits
///
/// The same calculation as the `_u` form, with a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::gen_laguerre_l_propagate;
/// let r = gen_laguerre_l_propagate(2, &[0.5, 0.5], &[0.01; 2], None).unwrap();
/// assert!(r.gradient.iter().all(|g: &f64| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`gen_laguerre_l_u`] for the call without a matrix.
pub fn gen_laguerre_l_propagate<T: Float>(
    n: usize,
    values: &[T; 2],
    std_devs: &[T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let v = values;
    single(
        n,
        gen_laguerre_l(n, v[0], v[1]),
        (values, std_devs, corr),
        &dom_alpha(),
        c_gen_laguerre,
    )
}

/// The uncertain form of [`gen_laguerre_l_with_derivative`]: one [`Measured`] for each real input, in the order of the plain function. The value has the bits of the plain result; the standard deviation is propagated with the exact gradient. Use it when the inputs are measured.
///
/// # Usage
///
/// Use when the inputs are measured. The order `n` stays a plain integer. An input within 2 standard deviations of its limit gives the `near_limit` warning.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its input; [`UncertainError::Unavailable`] when the recurrence overflows.
///
/// # How it fits
///
/// The `_propagate` form gives the gradient and takes a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{gen_laguerre_l_with_derivative_u, Measured};
/// let r = gen_laguerre_l_with_derivative_u(2, Measured::new(0.5_f64, 0.01).unwrap(), Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert!(r.value.is_ok() && r.derivative.is_ok());
/// ```
///
/// # See also
///
/// - [`gen_laguerre_l_with_derivative`] for the plain call.
/// - [`gen_laguerre_l_with_derivative_propagate`] for the gradient and correlations.
pub fn gen_laguerre_l_with_derivative_u<T: Float>(
    n: usize,
    alpha: Measured<T>,
    x: Measured<T>,
) -> Result<ValueDerivative<T>, UncertainError> {
    let v = [alpha, x].map(|m| m.value());
    let s = [alpha, x].map(|m| m.std_dev());
    pair(
        n,
        gen_laguerre_l_with_derivative(n, v[0], v[1]),
        (&v, &s, None),
        &dom_alpha(),
        c_gen_laguerre,
    )
    .map(|p| ValueDerivative {
        value: to_field(p.value),
        derivative: to_field(p.derivative),
    })
}

/// The lower-level form of [`gen_laguerre_l_with_derivative_u`]: arrays of values and standard deviations, an optional correlation matrix, and the full gradient (also for an exact input). Use it for correlated inputs or for the gradient.
///
/// # Usage
///
/// The correlation matrix is symmetric, has a unit diagonal and is positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # How it fits
///
/// The same calculation as the `_u` form, with a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::gen_laguerre_l_with_derivative_propagate;
/// let r = gen_laguerre_l_with_derivative_propagate(2, &[0.5, 0.5], &[0.01; 2], None).unwrap();
/// assert!(r.value.is_ok());
/// ```
///
/// # See also
///
/// - [`gen_laguerre_l_with_derivative_u`] for the call without a matrix.
pub fn gen_laguerre_l_with_derivative_propagate<T: Float>(
    n: usize,
    values: &[T; 2],
    std_devs: &[T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<PropagatedPair<T, 2>, UncertainError> {
    let v = values;
    pair(
        n,
        gen_laguerre_l_with_derivative(n, v[0], v[1]),
        (values, std_devs, corr),
        &dom_alpha(),
        c_gen_laguerre,
    )
}

/// The uncertain form of [`legendre_p`]: one [`Measured`] for each real input, in the order of the plain function. The value has the bits of the plain result; the standard deviation is propagated with the exact gradient. Use it when the inputs are measured.
///
/// # Usage
///
/// Use when the inputs are measured. The order `n` stays a plain integer. An input within 2 standard deviations of its limit gives the `near_limit` warning.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its input; [`UncertainError::Unavailable`] when the recurrence overflows.
///
/// # How it fits
///
/// The `_propagate` form gives the gradient and takes a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{legendre_p_u, Measured};
/// let r = legendre_p_u(2, Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`legendre_p`] for the plain call.
/// - [`legendre_p_propagate`] for the gradient and correlations.
pub fn legendre_p_u<T: Float>(n: usize, x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let v = [x].map(|m| m.value());
    let s = [x].map(|m| m.std_dev());
    single(n, legendre_p(n, v[0]), (&v, &s, None), &dom1(), c_legendre).map(|p| p.output)
}

/// The lower-level form of [`legendre_p_u`]: arrays of values and standard deviations, an optional correlation matrix, and the full gradient (also for an exact input). Use it for correlated inputs or for the gradient.
///
/// # Usage
///
/// The correlation matrix is symmetric, has a unit diagonal and is positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # How it fits
///
/// The same calculation as the `_u` form, with a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::legendre_p_propagate;
/// let r = legendre_p_propagate(2, &[0.5], &[0.01; 1], None).unwrap();
/// assert!(r.gradient.iter().all(|g: &f64| g.is_finite()));
/// ```
///
/// # See also
///
/// - [`legendre_p_u`] for the call without a matrix.
pub fn legendre_p_propagate<T: Float>(
    n: usize,
    values: &[T; 1],
    std_devs: &[T; 1],
    corr: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let v = values;
    single(
        n,
        legendre_p(n, v[0]),
        (values, std_devs, corr),
        &dom1(),
        c_legendre,
    )
}

/// The uncertain form of [`legendre_p_with_derivative`]: one [`Measured`] for each real input, in the order of the plain function. The value has the bits of the plain result; the standard deviation is propagated with the exact gradient. Use it when the inputs are measured.
///
/// # Usage
///
/// Use when the inputs are measured. The order `n` stays a plain integer. An input within 2 standard deviations of its limit gives the `near_limit` warning.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its input; [`UncertainError::Unavailable`] when the recurrence overflows.
///
/// # How it fits
///
/// The `_propagate` form gives the gradient and takes a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{legendre_p_with_derivative_u, Measured};
/// let r = legendre_p_with_derivative_u(2, Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert!(r.value.is_ok() && r.derivative.is_ok());
/// ```
///
/// # See also
///
/// - [`legendre_p_with_derivative`] for the plain call.
/// - [`legendre_p_with_derivative_propagate`] for the gradient and correlations.
pub fn legendre_p_with_derivative_u<T: Float>(
    n: usize,
    x: Measured<T>,
) -> Result<ValueDerivative<T>, UncertainError> {
    let v = [x].map(|m| m.value());
    let s = [x].map(|m| m.std_dev());
    pair(
        n,
        legendre_p_with_derivative(n, v[0]),
        (&v, &s, None),
        &dom1(),
        c_legendre,
    )
    .map(|p| ValueDerivative {
        value: to_field(p.value),
        derivative: to_field(p.derivative),
    })
}

/// The lower-level form of [`legendre_p_with_derivative_u`]: arrays of values and standard deviations, an optional correlation matrix, and the full gradient (also for an exact input). Use it for correlated inputs or for the gradient.
///
/// # Usage
///
/// The correlation matrix is symmetric, has a unit diagonal and is positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # How it fits
///
/// The same calculation as the `_u` form, with a correlation matrix; it returns a [`Propagated`].
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::legendre_p_with_derivative_propagate;
/// let r = legendre_p_with_derivative_propagate(2, &[0.5], &[0.01; 1], None).unwrap();
/// assert!(r.value.is_ok());
/// ```
///
/// # See also
///
/// - [`legendre_p_with_derivative_u`] for the call without a matrix.
pub fn legendre_p_with_derivative_propagate<T: Float>(
    n: usize,
    values: &[T; 1],
    std_devs: &[T; 1],
    corr: Option<&[[T; 1]; 1]>,
) -> Result<PropagatedPair<T, 1>, UncertainError> {
    let v = values;
    pair(
        n,
        legendre_p_with_derivative(n, v[0]),
        (values, std_devs, corr),
        &dom1(),
        c_legendre,
    )
}

// ---------------------------------------------------------------------------------------------
<<<<<<< HEAD
// Recurrence coefficients with real family parameters (`recurrence_coefficients`).
//
// The real parameters of the family are the measured inputs, in the order of the fields of
// `Family`: Laguerre alpha; Gegenbauer lambda; Jacobi alpha, beta. The second slot of the
// two-slot arrays is unused (standard deviation 0) for the one-parameter families, and the
// integer order `k` stays plain. Each coefficient is a real number, so it has one std_dev and
// a gradient over the two slots.

use crate::Family;
use crate::recurrence::recurrence_coefficients;

/// The `_propagate` result of [`recurrence_coefficients_propagate`]: the monic `alpha_k` and `beta_k`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct PropagatedCoefficients<T> {
    /// The coefficient `alpha_k`, with its gradient over the family parameters.
    pub alpha: Result<Propagated<T, 2>, Unavailable>,
    /// The coefficient `beta_k`, with its gradient over the family parameters.
    pub beta: Result<Propagated<T, 2>, Unavailable>,
}

/// Digamma `psi(x)` for `x > 0`, to double precision: a shift to `x >= 8`, then the asymptotic series.
fn digamma(x: f64) -> f64 {
    let mut x = x;
    let mut shift = 0.0;
    while x < 8.0 {
        shift -= 1.0 / x;
        x += 1.0;
    }
    let f = 1.0 / (x * x);
    let series =
        f * (1.0 / 12.0 - f * (1.0 / 120.0 - f * (1.0 / 252.0 - f * (1.0 / 240.0 - f / 132.0))));
    shift + libm::log(x) - 0.5 / x - series
}

/// A jet with the given value and gradient, for the weight integral (`k = 0`), whose gradient is
/// its value times the logarithmic derivative.
fn scaled_jet(v: f64, dlog: [f64; 2]) -> Jet<2> {
    let mut j = Jet::<2>::cst(v);
    j.g = [v * dlog[0], v * dlog[1]];
    j
}

/// The real parameters of a family as values, unused slots zero.
fn real_parts<T: Float>(f: &Family<T>) -> [T; 2] {
    match *f {
        Family::Laguerre { alpha: a } | Family::Gegenbauer { lambda: a } => [a, T::ZERO],
        Family::Jacobi { alpha, beta } => [alpha, beta],
        _ => [T::ZERO; 2],
    }
}

fn coefficient_domain<T: Float>(f: &Family<T>) -> Domain<2> {
    match *f {
        Family::Laguerre { .. } => Domain {
            names: ["alpha", "unused"],
            lower: [Some(-1.0), None],
            hole: [false, false],
        },
        Family::Gegenbauer { .. } => Domain {
            names: ["lambda", "unused"],
            lower: [Some(-0.5), None],
            hole: [true, false],
        },
        Family::Jacobi { .. } => Domain {
            names: ["alpha", "beta"],
            lower: [Some(-1.0), Some(-1.0)],
            hole: [false, false],
        },
        _ => Domain {
            names: ["unused", "unused"],
            lower: [None, None],
            hole: [false, false],
        },
    }
}

/// Gradients of `alpha_k` and `beta_k` over the two real slots, from the same formulas as the plain call.
/// `pa` and `pb` are the plain values, used for the weight integral.
fn coefficient_jets(f: Family<f64>, k: usize, pb: f64) -> (Jet<2>, Jet<2>) {
    let kk = k as f64;
    let n = Jet::<2>::cst(kk);
    let one = Jet::<2>::cst(1.0);
    let two = Jet::<2>::cst(2.0);
    match f {
        Family::Laguerre { alpha: a } => {
            let a_j = Jet::<2>::var(0, a);
            let alpha = Jet::<2>::cst(2.0 * kk + 1.0) + a_j;
            let beta = if k == 0 {
                scaled_jet(pb, [digamma(a + 1.0), 0.0])
            } else {
                n * (n + a_j)
            };
            (alpha, beta)
        }
        Family::Gegenbauer { lambda: l } => {
            let l_j = Jet::<2>::var(0, l);
            let beta = if k == 0 {
                let d = digamma(l + 0.5) - digamma(l + 1.0);
                scaled_jet(pb, [d, 0.0])
            } else if k == 1 {
                one / (two * (l_j + one))
            } else {
                n * (n + two * l_j - one) / (Jet::<2>::cst(4.0) * (n + l_j) * (n + l_j - one))
            };
            (Jet::<2>::cst(0.0), beta)
        }
        Family::Jacobi { alpha: a, beta: b } => {
            let a_j = Jet::<2>::var(0, a);
            let b_j = Jet::<2>::var(1, b);
            let s = a_j + b_j;
            let ln2 = libm::log(2.0);
            let alpha = if k == 0 {
                (b_j - a_j) / (s + two)
            } else {
                let t = Jet::<2>::cst(2.0 * kk) + s;
                (b_j - a_j) * s / (t * (t + two))
            };
            let beta = if k == 0 {
                let ds = digamma(a + b + 2.0);
                scaled_jet(
                    pb,
                    [ln2 + digamma(a + 1.0) - ds, ln2 + digamma(b + 1.0) - ds],
                )
            } else if k == 1 {
                Jet::<2>::cst(4.0) * (one + a_j) * (one + b_j)
                    / ((two + s) * (two + s) * (Jet::<2>::cst(3.0) + s))
            } else {
                let t = Jet::<2>::cst(2.0 * kk) + s;
                Jet::<2>::cst(4.0 * kk) * (n + a_j) * (n + b_j) * (n + s)
                    / (t * t * (t + one) * (t - one))
            };
            (alpha, beta)
        }
        _ => (Jet::<2>::cst(0.0), Jet::<2>::cst(0.0)),
    }
}

/// The plain family with `f64` parameters, for the gradient.
fn to_f64_family<T: Float>(f: Family<T>) -> Family<f64> {
    match f {
        Family::Legendre => Family::Legendre,
        Family::ChebyshevT => Family::ChebyshevT,
        Family::ChebyshevU => Family::ChebyshevU,
        Family::HermiteH => Family::HermiteH,
        Family::HermiteHe => Family::HermiteHe,
        Family::Laguerre { alpha } => Family::Laguerre {
            alpha: alpha.to_f64(),
        },
        Family::Gegenbauer { lambda } => Family::Gegenbauer {
            lambda: lambda.to_f64(),
        },
        Family::Jacobi { alpha, beta } => Family::Jacobi {
            alpha: alpha.to_f64(),
            beta: beta.to_f64(),
        },
    }
}

/// The `_propagate` form of [`recurrence_coefficients`]: the family parameters are plain
/// values, `std_devs` gives one standard deviation for each real slot, in the field order of
/// [`Family`] (the second slot is unused for the one-parameter families). Use it for correlated
/// family parameters or for the gradient. An optional correlation matrix of the two slots applies.
///
/// # Usage
///
/// Use for correlated family parameters, or for the gradient. Pass `[0.0, 0.0]` for an exact
/// parameter. `k` is a plain index.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and [`UncertainError::Plain`]
/// (the plain call refuses its input, for example `lambda = 0`).
///
/// # How it fits
///
/// Choose [`recurrence_coefficients`] when the inputs are exact. Use
/// [`recurrence_coefficients_u`] for the call without a matrix.
///
/// The gradient is exact for `k >= 1` and for the weight integral `beta_0`, where it uses the digamma
/// function to double precision. A Jacobi `alpha_k` at `alpha = beta` is smooth through that
/// point: its gradient is nonzero, so it is not set to zero.
=======
// Recurrence coefficients: two outputs (alpha_k, beta_k) of the family parameters.

/// The result of [`recurrence_coefficients_u`]: both monic coefficients, each available or not.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Coefficients<T> {
    /// The coefficient `alpha_k`.
    pub alpha: Field<T>,
    /// The coefficient `beta_k`.
    pub beta: Field<T>,
}

/// The result of [`recurrence_coefficients_propagate`]: both monic coefficients with their gradients.
/// The inputs are the two family parameters `a` and `b`; a parameter that the family does not use has gradient 0.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct PropagatedCoefficients<T, const N: usize> {
    /// The coefficient `alpha_k`.
    pub alpha: Result<Propagated<T, N>, Unavailable>,
    /// The coefficient `beta_k`.
    pub beta: Result<Propagated<T, N>, Unavailable>,
}

/// The digamma function for `x > 0`: recurrence up to 15, then the asymptotic series (error below 1e-17).
fn digamma(mut x: f64) -> f64 {
    let mut r = 0.0;
    while x < 15.0 {
        r -= 1.0 / x;
        x += 1.0;
    }
    let f = 1.0 / (x * x);
    let series = f
        * (1.0 / 12.0
            - f * (1.0 / 120.0
                - f * (1.0 / 252.0
                    - f * (1.0 / 240.0 - f * (1.0 / 132.0 - f * (691.0 / 32760.0 - f / 12.0))))));
    r + libm::log(x) - 0.5 / x - series
}

/// A jet with value `v` and first derivatives `g` (the second order is not used here).
fn jet2(v: f64, g: [f64; 2]) -> Jet<2> {
    let mut j = Jet::<2>::cst(v);
    j.g = g;
    j
}

/// The jets of the Jacobi coefficients.
fn jacobi_jets(k: usize, a: Jet<2>, b: Jet<2>) -> (Jet<2>, Jet<2>) {
    let c = Jet::<2>::cst;
    let n = k_(k);
    let four = 4.0;
    let s = a + b;
    let t = c(2.0 * n) + s;
    let alpha = if k == 0 {
        (b - a) / (s + c(2.0))
    } else {
        (b - a) * s / (t * (t + c(2.0)))
    };
    let beta = if k == 0 {
        let sv = s.v;
        let w = libm::exp(
            (sv + 1.0) * core::f64::consts::LN_2
                + libm::lgamma(a.v + 1.0)
                + libm::lgamma(b.v + 1.0)
                - libm::lgamma(sv + 2.0),
        );
        let ds = digamma(sv + 2.0);
        let ln2 = core::f64::consts::LN_2;
        jet2(
            w,
            [
                w * (ln2 + digamma(a.v + 1.0) - ds),
                w * (ln2 + digamma(b.v + 1.0) - ds),
            ],
        )
    } else if k == 1 {
        c(four) * (c(1.0) + a) * (c(1.0) + b) / ((c(2.0) + s) * (c(2.0) + s) * (c(3.0) + s))
    } else {
        c(four) * c(n) * (c(n) + a) * (c(n) + b) * (c(n) + s)
            / (t * t * (t + c(1.0)) * (t - c(1.0)))
    };
    (alpha, beta)
}

/// The jets of `(alpha_k, beta_k)` in the two parameters `a`, `b`; the formulas of `recurrence.rs`
/// with the removable seam (Jacobi `alpha = beta`) kept as the smooth rational expression.
fn recurrence_jets<T>(family: &Family<T>, k: usize, a: Jet<2>, b: Jet<2>) -> (Jet<2>, Jet<2>) {
    let c = Jet::<2>::cst;
    let n = k_(k);
    let zero = c(0.0);
    let four = 4.0;
    match family {
        Family::Legendre => (
            zero,
            c(if k == 0 {
                2.0
            } else {
                n * n / (four * n * n - 1.0)
            }),
        ),
        Family::ChebyshevT => (
            zero,
            c(match k {
                0 => core::f64::consts::PI,
                1 => 0.5,
                _ => 0.25,
            }),
        ),
        Family::ChebyshevU => (
            zero,
            c(if k == 0 {
                core::f64::consts::FRAC_PI_2
            } else {
                0.25
            }),
        ),
        Family::HermiteH => (
            zero,
            c(if k == 0 {
                libm::sqrt(core::f64::consts::PI)
            } else {
                n * 0.5
            }),
        ),
        Family::HermiteHe => (
            zero,
            c(if k == 0 {
                libm::sqrt(2.0 * core::f64::consts::PI)
            } else {
                n
            }),
        ),
        Family::Laguerre { .. } => {
            let alpha = a + c(2.0 * n + 1.0);
            let beta = if k == 0 {
                let w = libm::exp(libm::lgamma(a.v + 1.0));
                jet2(w, [w * digamma(a.v + 1.0), 0.0])
            } else {
                c(n) * (c(n) + a)
            };
            (alpha, beta)
        }
        Family::Gegenbauer { .. } => {
            let beta = if k == 0 {
                let w = libm::exp(
                    0.5 * libm::log(core::f64::consts::PI) + libm::lgamma(a.v + 0.5)
                        - libm::lgamma(a.v + 1.0),
                );
                jet2(w, [w * (digamma(a.v + 0.5) - digamma(a.v + 1.0)), 0.0])
            } else if k == 1 {
                c(1.0) / (c(2.0) * (a + c(1.0)))
            } else {
                c(n) * (c(n) + c(2.0) * a - c(1.0)) / (c(four) * (c(n) + a) * (c(n) + a - c(1.0)))
            };
            (zero, beta)
        }
        Family::Jacobi { .. } => jacobi_jets(k, a, b),
    }
}

/// The two inputs `[a, b]` of a family, the flags of the inputs it uses and the domain of each.
fn family_inputs<T: Float>(family: &Family<T>) -> ([T; 2], [bool; 2], Domain<2>) {
    let z = T::ZERO;
    let names = ["alpha", "beta"];
    let free = |lower: [Option<f64>; 2], hole: [bool; 2], names: [&'static str; 2]| Domain {
        names,
        lower,
        hole,
    };
    match *family {
        Family::Laguerre { alpha } => (
            [alpha, z],
            [true, false],
            free([Some(-1.0), None], [false; 2], names),
        ),
        Family::Gegenbauer { lambda } => (
            [lambda, z],
            [true, false],
            free([Some(-0.5), None], [true, false], ["lambda", "beta"]),
        ),
        Family::Jacobi { alpha, beta } => (
            [alpha, beta],
            [true, true],
            free([Some(-1.0), Some(-1.0)], [false; 2], names),
        ),
        _ => ([z, z], [false; 2], free([None; 2], [false; 2], names)),
    }
}

/// Uncertainty of the two monic recurrence coefficients: the full gradient and a correlation matrix
/// of the two family parameters `a` and `b` (the order of `rm_orthopoly_recurrence_coefficients`).
/// `std_devs` has one entry for each of `a` and `b`; an entry of a parameter that the family does not use is ignored.
/// Use it when a family parameter is measured and you need the covariance of the inputs.
///
/// # Usage
///
/// The index `k` and the family kind stay exact. The Jacobi `alpha = beta` seam is a removable step
/// of 0: the gradient is the limit of the rational expression, not the zero of the equality branch.
/// A parameter within 2 standard deviations of its limit gives `near_limit`.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its input; [`UncertainError::Unavailable`] when no coefficient has a finite result.
>>>>>>> ae2e14e6f6e09fb9d27905c9f5baeee6ab1ef8d3
///
/// # Examples
///
/// ```
<<<<<<< HEAD
/// use ricemath_orthopoly::{recurrence_coefficients_propagate, Family};
/// let r = recurrence_coefficients_propagate(Family::Laguerre { alpha: 0.5_f64 }, [0.01, 0.0], 2, None).unwrap();
/// assert!(r.beta.unwrap().output.std_dev > 0.0);
=======
/// use ricemath_orthopoly::{Family, recurrence_coefficients_propagate};
/// let f = Family::Laguerre { alpha: 0.5_f64 };
/// let r = recurrence_coefficients_propagate(f, 2, &[0.01, 0.0], None).unwrap();
/// assert_eq!(r.alpha.unwrap().gradient[0], 1.0);
>>>>>>> ae2e14e6f6e09fb9d27905c9f5baeee6ab1ef8d3
/// ```
///
/// # See also
///
<<<<<<< HEAD
/// - [`recurrence_coefficients_u`] for the call with one [`Measured`] per parameter.
pub fn recurrence_coefficients_propagate<T: Float>(
    family: Family<T>,
    std_devs: [T; 2],
    k: usize,
    corr: Option<&[[T; 2]; 2]>,
) -> Result<PropagatedCoefficients<T>, UncertainError> {
    let (pa, pb) = recurrence_coefficients(family, k)?;
    let dom = coefficient_domain(&family);
    let values = real_parts(&family);
    let p = prepare(&values, &std_devs, corr, &dom)?;
    let (ja, jb) = coefficient_jets(to_f64_family(family), k, pb.to_f64());
    Ok(PropagatedCoefficients {
        alpha: finish(pa, &ja.g, &p, &dom),
        beta: finish(pb, &jb.g, &p, &dom),
    })
}

/// The uncertain form of [`recurrence_coefficients`]: one [`Measured`] for each real family
/// parameter, in the field order of [`Family`]. Returns the uncertain `alpha_k` and `beta_k`.
/// The values have the bits of the plain call. Use it when the family parameters are measured.
///
/// # Usage
///
/// The index `k` stays a plain integer. A parameter within 2 standard deviations of its limit
/// gives the `near_limit` warning.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its input; [`UncertainError::Unavailable`]
/// when a derivative is not finite.
///
/// # How it fits
///
/// The [`recurrence_coefficients_propagate`] form takes plain values and standard deviations,
/// and gives the gradient.
=======
/// - [`recurrence_coefficients_u`] for the call without a matrix.
pub fn recurrence_coefficients_propagate<T: Float>(
    family: Family<T>,
    k: usize,
    std_devs: &[T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<PropagatedCoefficients<T, 2>, UncertainError> {
    let (pa, pb) = crate::recurrence::recurrence_coefficients(family, k)?;
    let (values, used, dom) = family_inputs(&family);
    let mut p = prepare(&values, std_devs, corr, &dom)?;
    for i in 0..2 {
        if !used[i] {
            p.u[i] = 0.0;
        }
    }
    let (ja, jb) = recurrence_jets(&family, k, Jet::var(0, p.v[0]), Jet::var(1, p.v[1]));
    let mut ga = ja.g;
    let mut gb = jb.g;
    for i in 0..2 {
        if !used[i] {
            ga[i] = 0.0;
            gb[i] = 0.0;
        }
    }
    let alpha = finish(pa, &ga, &p, &dom);
    let beta = finish(pb, &gb, &p, &dom);
    if let (Err(e), Err(_)) = (&alpha, &beta) {
        return Err(UncertainError::Unavailable(*e));
    }
    Ok(PropagatedCoefficients { alpha, beta })
}

/// The uncertain form of [`crate::recurrence_coefficients`]: the family parameters are [`Measured`]. Each
/// coefficient has the bits of the plain result and a standard deviation propagated with the exact
/// gradient. Use it when a parameter of the family is a measured number.
///
/// # Usage
///
/// Give the family with measured parameters, for example `Family::Jacobi { alpha, beta }` with two [`Measured`]. The index `k` stays exact.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its input; [`UncertainError::Unavailable`] when no coefficient has a finite result.
>>>>>>> ae2e14e6f6e09fb9d27905c9f5baeee6ab1ef8d3
///
/// # Examples
///
/// ```
<<<<<<< HEAD
/// use ricemath_orthopoly::{recurrence_coefficients_u, Family, Measured};
/// let (a, b) = recurrence_coefficients_u(Family::Jacobi {
///     alpha: Measured::new(0.5_f64, 0.01).unwrap(),
///     beta: Measured::new(0.25_f64, 0.01).unwrap(),
/// }, 1).unwrap();
/// assert!(a.std_dev > 0.0 && b.std_dev > 0.0);
=======
/// use ricemath_orthopoly::{Family, Measured, recurrence_coefficients_u};
/// let f = Family::Laguerre { alpha: Measured::new(0.5_f64, 0.01).unwrap() };
/// let r = recurrence_coefficients_u(f, 2).unwrap();
/// assert_eq!(r.alpha.unwrap().value, 5.5);
>>>>>>> ae2e14e6f6e09fb9d27905c9f5baeee6ab1ef8d3
/// ```
///
/// # See also
///
<<<<<<< HEAD
/// - [`recurrence_coefficients`] for the plain call.
/// - [`recurrence_coefficients_propagate`] for the gradient and correlations.
pub fn recurrence_coefficients_u<T: Float>(
    family: Family<Measured<T>>,
    k: usize,
) -> Result<(Uncertain<T>, Uncertain<T>), UncertainError> {
    let (f, s) = split_measured(family);
    let r = recurrence_coefficients_propagate(f, s, k, None)?;
    let alpha = r.alpha.map_err(UncertainError::Unavailable)?.output;
    let beta = r.beta.map_err(UncertainError::Unavailable)?.output;
    Ok((alpha, beta))
}

/// Splits measured family parameters into plain values and standard deviations.
fn split_measured<T: Float>(family: Family<Measured<T>>) -> (Family<T>, [T; 2]) {
    match family {
        Family::Legendre => (Family::Legendre, [T::ZERO; 2]),
        Family::ChebyshevT => (Family::ChebyshevT, [T::ZERO; 2]),
        Family::ChebyshevU => (Family::ChebyshevU, [T::ZERO; 2]),
        Family::HermiteH => (Family::HermiteH, [T::ZERO; 2]),
        Family::HermiteHe => (Family::HermiteHe, [T::ZERO; 2]),
        Family::Laguerre { alpha } => (
            Family::Laguerre {
                alpha: alpha.value(),
            },
            [alpha.std_dev(), T::ZERO],
        ),
        Family::Gegenbauer { lambda } => (
            Family::Gegenbauer {
                lambda: lambda.value(),
            },
            [lambda.std_dev(), T::ZERO],
        ),
        Family::Jacobi { alpha, beta } => (
            Family::Jacobi {
                alpha: alpha.value(),
                beta: beta.value(),
            },
            [alpha.std_dev(), beta.std_dev()],
        ),
    }
=======
/// - [`recurrence_coefficients_propagate`] for the gradient and a correlation matrix.
pub fn recurrence_coefficients_u<T: Float>(
    family: Family<Measured<T>>,
    k: usize,
) -> Result<Coefficients<T>, UncertainError> {
    let z = Measured::exact(T::ZERO);
    let (plain, u) = match family {
        Family::Legendre => (Family::Legendre, [z; 2]),
        Family::ChebyshevT => (Family::ChebyshevT, [z; 2]),
        Family::ChebyshevU => (Family::ChebyshevU, [z; 2]),
        Family::HermiteH => (Family::HermiteH, [z; 2]),
        Family::HermiteHe => (Family::HermiteHe, [z; 2]),
        Family::Laguerre { alpha } => (Family::Laguerre { alpha: alpha.value }, [alpha, z]),
        Family::Gegenbauer { lambda } => (
            Family::Gegenbauer {
                lambda: lambda.value,
            },
            [lambda, z],
        ),
        Family::Jacobi { alpha, beta } => (
            Family::Jacobi {
                alpha: alpha.value,
                beta: beta.value,
            },
            [alpha, beta],
        ),
    };
    let r = recurrence_coefficients_propagate(plain, k, &[u[0].std_dev, u[1].std_dev], None)?;
    Ok(Coefficients {
        alpha: to_field(r.alpha),
        beta: to_field(r.beta),
    })
>>>>>>> ae2e14e6f6e09fb9d27905c9f5baeee6ab1ef8d3
}
