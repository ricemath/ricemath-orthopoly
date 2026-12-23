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
//! The order `n` stays a plain integer. Variance is `sum g_i g_j u_i u_j r_ij`; a std_dev of 0
//! is an exact input. A nonfinite result, such as a recurrence overflow, is unavailable.

use crate::chebyshev::{chebyshev_t, chebyshev_t_with_derivative, chebyshev_u_with_derivative};
use crate::error::Error;
use crate::float::Float;
use crate::gegenbauer::{gegenbauer_c, gegenbauer_c_with_derivative};
use crate::hermite::{hermite_h, hermite_h_with_derivative, hermite_he, hermite_he_with_derivative};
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
    /// Makes a measured number. The value is not checked here; the function that gets it checks its range.
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_nan() || !std_dev.is_finite() || std_dev < T::ZERO {
            return Err(UncertainError::BadStdDev { input: "" });
        }
        Ok(Self { value, std_dev })
    }
    /// Makes an exact number: the standard deviation is 0.
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }
    /// The value.
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }
    /// The standard deviation.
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
            Self::BadStdDev { input } if input.is_empty() => {
                f.write_str("std_dev is negative, infinite or NaN")
            }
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
        self * o.inv()
    }
}

type Coef<const N: usize> = fn(usize, &[Jet<N>; N]) -> (Jet<N>, Jet<N>, Jet<N>);

/// The recurrence `p_{k+1} = (A_k x + B_k) p_k - C_k p_{k-1}` in jets; `v[0]` is `x`.
fn poly<const N: usize>(n: usize, v: [f64; N], coef: Coef<N>) -> Jet<N> {
    let mut vars = [Jet::<N>::cst(0.0); N];
    for (i, slot) in vars.iter_mut().enumerate() {
        *slot = Jet::var(i, v[i]);
    }
    let (mut p0, mut p1) = (Jet::<N>::cst(0.0), Jet::<N>::cst(1.0));
    for k in 0..n {
        let (a, b, c) = coef(k, &vars);
        let p2 = (a * vars[0] + b) * p1 - c * p0;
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
    (J1::cst(if k == 0 { 1.0 } else { 2.0 }), J1::cst(0.0), J1::cst(1.0))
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
        (Jet::cst((2 * k + 1) as f64) + v[1]) / k1,
        (Jet::cst(k_(k)) + v[1]) / k1,
    )
}
fn c_gegenbauer(k: usize, v: &[Jet<2>; 2]) -> (Jet<2>, Jet<2>, Jet<2>) {
    let (j, next, two) = (Jet::<2>::cst(k_(k)), Jet::<2>::cst(k_(k + 1)), Jet::<2>::cst(2.0));
    (
        two * (j + v[1]) / next,
        Jet::cst(0.0),
        (j + two * v[1] - Jet::cst(1.0)) / next,
    )
}
fn c_jacobi(k: usize, v: &[Jet<3>; 3]) -> (Jet<3>, Jet<3>, Jet<3>) {
    let two = Jet::<3>::cst(2.0);
    let one = Jet::<3>::cst(1.0);
    let (alpha, beta) = (v[1], v[2]);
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
        if !((r[i][i] - 1.0).abs() <= tol) {
            return Err(UncertainError::BadCorrelation {
                reason: "has a diagonal other than 1",
            });
        }
        for j in 0..i {
            if !((r[i][j] - r[j][i]).abs() <= tol) {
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

fn single<T: Float, const N: usize>(
    n: usize,
    plain: Result<T, Error>,
    inputs: (&[T; N], &[T; N], Option<&[[T; N]; N]>),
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
    inputs: (&[T; N], &[T; N], Option<&[[T; N]; N]>),
    dom: &Domain<N>,
    coef: Coef<N>,
) -> Result<PropagatedPair<T, N>, UncertainError> {
    let (pv, pd) = plain?;
    let p = prepare(inputs.0, inputs.1, inputs.2, dom)?;
    let jet = poly(n, p.v, coef);
    let value = finish(pv, &jet.g, &p, dom);
    let derivative = finish(pd, &jet.h[0], &p, dom);
    if let (Err(e), Err(_)) = (&value, &derivative) {
        return Err(UncertainError::Unavailable(*e));
    }
    Ok(PropagatedPair { value, derivative })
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
        names: ["x", "lambda"],
        lower: [None, Some(-0.5)],
        hole: [false, true],
    }
}
fn dom_alpha() -> Domain<2> {
    Domain {
        names: ["x", "alpha"],
        lower: [None, Some(-1.0)],
        hole: [false, false],
    }
}
fn dom_jacobi() -> Domain<3> {
    Domain {
        names: ["x", "alpha", "beta"],
        lower: [None, Some(-1.0), Some(-1.0)],
        hole: [false, false, false],
    }
}

macro_rules! uncertain_fns {
    // One output. `$f` is the plain function, `$args` its real inputs.
    (value $f:ident, $name:ident, $prop:ident, $n:literal, [$($a:ident),+], $plain:expr, $dom:expr, $coef:expr, $ex:literal) => {
        #[doc = concat!("The uncertain form of [`", stringify!($f), "`]: one [`Measured`] for each real input, in the order of the plain function. The value has the bits of the plain result; the standard deviation is propagated with the exact gradient.\n\n# Usage\n\nUse when the inputs are measured. The order `n` stays a plain integer. An input within 2 standard deviations of its limit gives the `near_limit` warning.\n\n# Errors\n\n[`UncertainError::Plain`] when the plain call refuses its input; [`UncertainError::Unavailable`] when the recurrence overflows.\n\n# How it fits\n\nThe `_propagate` form gives the gradient and takes a correlation matrix.\n\n# Examples\n\n```\nuse ricemath_orthopoly::{", stringify!($name), ", Measured};\n", $ex, "\n```\n\n# See also\n\n- [`", stringify!($f), "`] for the plain call.\n- [`", stringify!($prop), "`] for the gradient and correlations.")]
        pub fn $name<T: Float>(n: usize, $($a: Measured<T>),+) -> Result<Uncertain<T>, UncertainError> {
            let inputs = [$($a),+];
            let values = inputs.map(|m| m.value());
            let sds = inputs.map(|m| m.std_dev());
            single(n, $plain(n, &values), (&values, &sds, None), &$dom(), $coef).map(|p| p.output)
        }
        #[doc = concat!("The lower-level form of [`", stringify!($name), "`]: arrays of values and standard deviations, an optional correlation matrix, and the full gradient (also for an exact input).\n\n# Usage\n\nThe correlation matrix is symmetric, has a unit diagonal and is positive semidefinite.\n\n# Errors\n\n[`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`] and [`UncertainError::Unavailable`].\n\n# How it fits\n\nThe same calculation as the `_u` form, with a correlation matrix.\n\n# Examples\n\n```\nuse ricemath_orthopoly::", stringify!($prop), ";\nlet r = ", stringify!($prop), "(2, &", $ex_values!(), ", &", $ex_sds!(), ", None).unwrap();\nassert!(r.output.std_dev.is_finite());\n```\n\n# See also\n\n- [`", stringify!($name), "`] for the call without a matrix.")]
        pub fn $prop<T: Float>(
            n: usize,
            values: &[T; $n],
            std_devs: &[T; $n],
            corr: Option<&[[T; $n]; $n]>,
        ) -> Result<Propagated<T, $n>, UncertainError> {
            single(n, $plain(n, values), (values, std_devs, corr), &$dom(), $coef)
        }
    };
}
