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

// The measured-value types are shared by the ricemath libraries: they live in `ricemath-core`.
pub use num_core::Fraction;
pub use num_core::measured::{Field, Measured, Unavailable, Uncertain, Warning, WarningKind};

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

impl From<num_core::measured::UncertainError> for UncertainError {
    fn from(e: num_core::measured::UncertainError) -> Self {
        use num_core::measured::UncertainError as Core;
        match e {
            Core::BadStdDev { input } => Self::BadStdDev { input },
            Core::BadCorrelation { reason } => Self::BadCorrelation { reason },
            Core::Unavailable(u) => Self::Unavailable(u),
            // `UncertainError` is non-exhaustive: a later variant is a bad standard deviation
            // with no input name.
            _ => Self::BadStdDev { input: "" },
        }
    }
}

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
        if let Some(slot) = j.g.get_mut(i) {
            *slot = 1.0;
        }
        j
    }
    fn inv(self) -> Self {
        let r = 1.0 / self.v;
        let mut o = Self::cst(r);
        let rows = o.g.iter_mut().zip(o.h.iter_mut());
        for ((og, oh), (sg, sh)) in rows.zip(self.g.iter().zip(self.h.iter())) {
            *og = -*sg * r * r;
            for ((ohj, shj), sgj) in oh.iter_mut().zip(sh.iter()).zip(self.g.iter()) {
                *ohj = -*shj * r * r + 2.0 * *sg * *sgj * r * r * r;
            }
        }
        o
    }
    /// The product of two jets; `Div` multiplies by the reciprocal through this.
    fn times(self, o: Self) -> Self {
        let mut r = Self::cst(self.v * o.v);
        let rows = r.g.iter_mut().zip(r.h.iter_mut());
        let pairs = self
            .g
            .iter()
            .zip(self.h.iter())
            .zip(o.g.iter().zip(o.h.iter()));
        for ((rg, rh), ((sg, sh), (og, oh))) in rows.zip(pairs) {
            *rg = *sg * o.v + self.v * *og;
            let cols = rh.iter_mut().zip(sh.iter().zip(oh.iter()));
            for ((rhj, (shj, ohj)), (sgj, ogj)) in cols.zip(self.g.iter().zip(o.g.iter())) {
                *rhj = *shj * o.v + *sg * *ogj + *sgj * *og + self.v * *ohj;
            }
        }
        r
    }
}

impl<const N: usize> Add for Jet<N> {
    type Output = Self;
    fn add(mut self, o: Self) -> Self {
        self.v += o.v;
        for ((sg, sh), (og, oh)) in self
            .g
            .iter_mut()
            .zip(self.h.iter_mut())
            .zip(o.g.iter().zip(o.h.iter()))
        {
            *sg += *og;
            for (shj, ohj) in sh.iter_mut().zip(oh.iter()) {
                *shj += *ohj;
            }
        }
        self
    }
}

impl<const N: usize> Sub for Jet<N> {
    type Output = Self;
    fn sub(mut self, o: Self) -> Self {
        self.v -= o.v;
        for ((sg, sh), (og, oh)) in self
            .g
            .iter_mut()
            .zip(self.h.iter_mut())
            .zip(o.g.iter().zip(o.h.iter()))
        {
            *sg -= *og;
            for (shj, ohj) in sh.iter_mut().zip(oh.iter()) {
                *shj -= *ohj;
            }
        }
        self
    }
}

impl<const N: usize> Mul for Jet<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        self.times(o)
    }
}

impl<const N: usize> Div for Jet<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        self.times(o.inv())
    }
}

type Coef<const N: usize> = fn(usize, &[Jet<N>; N]) -> (Jet<N>, Jet<N>, Jet<N>);

/// The recurrence `p_{k+1} = (A_k x + B_k) p_k - C_k p_{k-1}` in jets; the last variable is `x`.
fn poly<const N: usize>(n: usize, v: [f64; N], coef: Coef<N>) -> Jet<N> {
    let mut vars = [Jet::<N>::cst(0.0); N];
    for (i, (slot, vi)) in vars.iter_mut().zip(v.iter()).enumerate() {
        *slot = Jet::var(i, *vi);
    }
    let Some(&x) = vars.last() else {
        return Jet::cst(f64::NAN);
    };
    let (mut p0, mut p1) = (Jet::<N>::cst(0.0), Jet::<N>::cst(1.0));
    for k in 0..n {
        let (a, b, c) = coef(k, &vars);
        let p2 = (a * x + b) * p1 - c * p0;
        if !p2.v.is_finite() {
            return Jet::cst(f64::NAN);
        }
        p0 = p1;
        p1 = p2;
    }
    p1
}

/// An order as `f64`; an order is a small integer, so the conversion is exact.
fn k_(k: usize) -> f64 {
    f64::from(u32::try_from(k).unwrap_or(u32::MAX))
}

// Coefficient jets of each family (A_k, B_k, C_k), written from the recurrence of DLMF 18.9.1.
type J1 = Jet<1>;

fn c_legendre(k: usize, _v: &[J1; 1]) -> (J1, J1, J1) {
    let k1 = k_(k + 1);
    (
        J1::cst(k_(2 * k + 1) / k1),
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
        J1::cst(k_(2 * k + 1) / k1),
        J1::cst(k_(k) / k1),
    )
}
fn c_gen_laguerre(k: usize, v: &[Jet<2>; 2]) -> (Jet<2>, Jet<2>, Jet<2>) {
    let k1 = Jet::<2>::cst(k_(k + 1));
    (
        Jet::cst(-1.0) / k1,
        (Jet::cst(k_(2 * k + 1)) + v[0]) / k1,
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
    for (oi, ai) in o.iter_mut().zip(a.iter()) {
        *oi = ai.to_f64();
    }
    o
}

/// `m[i][j]`, or NaN for an index out of range (a NaN fails every check that reads it).
fn at2<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i)
        .and_then(|row| row.get(j))
        .copied()
        .unwrap_or(f64::NAN)
}

/// `a[i]`, or NaN for an index out of range.
fn at1<const N: usize>(a: &[f64; N], i: usize) -> f64 {
    a.get(i).copied().unwrap_or(f64::NAN)
}

fn check_corr<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let tol = 1e-10;
    for i in 0..N {
        if (at2(r, i, i) - 1.0)
            .abs()
            .partial_cmp(&tol)
            .is_none_or(core::cmp::Ordering::is_gt)
        {
            return Err(UncertainError::BadCorrelation {
                reason: "has a diagonal other than 1",
            });
        }
        for j in 0..i {
            if (at2(r, i, j) - at2(r, j, i))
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
        let d = at2(&a, i, i);
        if d < -tol {
            return Err(bad);
        }
        if d <= tol {
            if (i + 1..N).any(|j| at2(&a, i, j).abs() > tol) {
                return Err(bad);
            }
            continue;
        }
        for p in i + 1..N {
            for q in i + 1..N {
                let delta = at2(&a, p, i) * at2(&a, i, q) / d;
                if let Some(x) = a.get_mut(p).and_then(|row| row.get_mut(q)) {
                    *x -= delta;
                }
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
            if at1(u, i) == 0.0 || at1(u, j) == 0.0 {
                continue;
            }
            let rij = match r {
                Some(m) => at2(m, i, j),
                None if i == j => 1.0,
                None => 0.0,
            };
            var += at1(g, i) * at1(g, j) * at1(u, i) * at1(u, j) * rij;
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
        for (i, name) in self.names.iter().enumerate() {
            let (vi, ui) = (at1(v, i), at1(u, i));
            let w = 2.0 * ui;
            if ui > 0.0 {
                let low = self
                    .lower
                    .get(i)
                    .copied()
                    .flatten()
                    .is_some_and(|l| vi - w <= l);
                let hole = self.hole.get(i).copied().unwrap_or(false) && vi.abs() <= w;
                if low || hole {
                    return Some(Warning {
                        kind: WarningKind::NearLimit,
                        input: name,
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
    for (ui, name) in u.iter().zip(dom.names.iter()) {
        if ui.is_nan() || !ui.is_finite() || *ui < 0.0 {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    let r = match corr {
        Some(m) => {
            let mut o = [[0.0; N]; N];
            for (oi, mi) in o.iter_mut().zip(m.iter()) {
                *oi = to_f64s(mi);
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
    for (gi, xi) in gradient.iter_mut().zip(g.iter()) {
        *gi = T::from_f64(*xi);
        if !gi.is_finite() {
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
    let derivative = finish(pd, jet.h.last().unwrap_or(&jet.g), &p, dom);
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_with_derivative_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_with_derivative_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_with_derivative_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_with_derivative_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_with_derivative_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_with_derivative_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_with_derivative_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_with_derivative_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_with_derivative_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_with_derivative_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_with_derivative_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_with_derivative_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_with_derivative_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_with_derivative_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_with_derivative_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_with_derivative_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_with_derivative_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#value_with_derivative_u_and_propagate`
/// - No published source is cited; see the method section.
/// - Status: complete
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
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{Family, recurrence_coefficients_propagate};
/// let f = Family::Laguerre { alpha: 0.5_f64 };
/// let r = recurrence_coefficients_propagate(f, 2, &[0.01, 0.0], None).unwrap();
/// assert_eq!(r.alpha.unwrap().gradient[0], 1.0);
/// ```
///
/// # See also
///
/// - [`recurrence_coefficients_u`] for the call without a matrix.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#recurrence_coefficients_propagate`
/// - NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.30, 3.5.31; read 2026-11-29` (see-also; read directly)
/// - Status: complete
pub fn recurrence_coefficients_propagate<T: Float>(
    family: Family<T>,
    k: usize,
    std_devs: &[T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<PropagatedCoefficients<T, 2>, UncertainError> {
    let (pa, pb) = crate::recurrence::recurrence_coefficients(family, k)?;
    let (values, used, dom) = family_inputs(&family);
    let mut p = prepare(&values, std_devs, corr, &dom)?;
    for (ui, used_i) in p.u.iter_mut().zip(used.iter()) {
        if !used_i {
            *ui = 0.0;
        }
    }
    let (ja, jb) = recurrence_jets(&family, k, Jet::var(0, p.v[0]), Jet::var(1, p.v[1]));
    let mut ga = ja.g;
    let mut gb = jb.g;
    for ((gai, gbi), used_i) in ga.iter_mut().zip(gb.iter_mut()).zip(used.iter()) {
        if !used_i {
            *gai = 0.0;
            *gbi = 0.0;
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
///
/// # Examples
///
/// ```
/// use ricemath_orthopoly::{Family, Measured, recurrence_coefficients_u};
/// let f = Family::Laguerre { alpha: Measured::new(0.5_f64, 0.01).unwrap() };
/// let r = recurrence_coefficients_u(f, 2).unwrap();
/// assert_eq!(r.alpha.unwrap().value, 5.5);
/// ```
///
/// # See also
///
/// - [`recurrence_coefficients_propagate`] for the gradient and a correlation matrix.
///
/// # References
///
/// - Method: `docs/methods/uncertain.md#recurrence_coefficients_u`
/// - NIST Digital Library of Mathematical Functions (DLMF), `eqs. 3.5.30, 3.5.31; read 2026-11-29` (see-also; read directly)
/// - Status: complete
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
        Family::Laguerre { alpha } => (
            Family::Laguerre {
                alpha: alpha.value(),
            },
            [alpha, z],
        ),
        Family::Gegenbauer { lambda } => (
            Family::Gegenbauer {
                lambda: lambda.value(),
            },
            [lambda, z],
        ),
        Family::Jacobi { alpha, beta } => (
            Family::Jacobi {
                alpha: alpha.value(),
                beta: beta.value(),
            },
            [alpha, beta],
        ),
    };
    let r = recurrence_coefficients_propagate(plain, k, &[u[0].std_dev(), u[1].std_dev()], None)?;
    Ok(Coefficients {
        alpha: to_field(r.alpha),
        beta: to_field(r.beta),
    })
}

// A series is linear in its coefficients: df/dc_k = p_k(x), while
// df/dx = sum c_k p'_k(x). Accumulate the independent spreads with hypot.
fn series_uncertainty<T: Float>(
    coeffs: &[Measured<T>],
    x: Measured<T>,
    work: &mut [T],
    plain: fn(&[T], T) -> Result<T, Error>,
    pair: fn(usize, f64) -> Result<(f64, f64), Error>,
) -> Result<Uncertain<T>, UncertainError> {
    if coeffs.len() != work.len() {
        return Err(Error::LengthMismatch {
            name: "work",
            expected: coeffs.len(),
            found: work.len(),
        }
        .into());
    }
    for (out, c) in work.iter_mut().zip(coeffs) {
        *out = c.value();
    }
    let value = plain(work, x.value())?;
    let ux = x.std_dev().to_f64();
    let mut spread = 0.0;
    let mut dx = 0.0;
    for (k, c) in coeffs.iter().enumerate() {
        let uc = c.std_dev().to_f64();
        if uc == 0.0 && ux == 0.0 {
            continue;
        }
        let (p, dp) = pair(k, x.value().to_f64())?;
        if uc > 0.0 {
            spread = libm::hypot(spread, p * uc);
        }
        if ux > 0.0 {
            dx += c.value().to_f64() * dp;
        }
    }
    if ux > 0.0 {
        spread = libm::hypot(spread, dx * ux);
    }
    let std_dev = T::from_f64(spread);
    if !value.is_finite() || !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "series value or standard deviation is not finite",
        }));
    }
    Ok(Uncertain {
        value,
        std_dev,
        warning: None,
    })
}

/// The [`crate::chebyshev_series`] sum with independent measured coefficients and point.
/// Use it to evaluate a fitted series whose coefficients and coordinate have measurement errors.
///
/// The analytic derivatives are `df/dc_k = p_k(x)` and `df/dx = sum c_k p'_k(x)`.
/// First-order variance is the sum of the squared derivative times standard deviation
/// for each independent input. Coefficient units carry through to the output;
/// `x` is dimensionless. Correlations require caller propagation.
///
/// # Usage
/// Supply one measured coefficient per term and a work slice of exactly the same length.
/// Work holds the nominal coefficients after the call. The value is the plain call, bit for bit.
/// All finite points are accepted, including outside `[-1, 1]`, subject to overflow.
/// Precision: `f32` values use the plain `f32` calculation; derivatives and variance use
/// `f64` and the standard deviation is rounded to `T`. This is first-order propagation,
/// so large uncertainties or curvature can require caller Monte Carlo.
///
/// # Errors
/// The plain function's errors, a work length mismatch, or an unavailable result on
/// nonfinite value, derivative contribution or standard deviation.
///
/// # Examples
/// ```
/// use ricemath_orthopoly::uncertain::{Measured, chebyshev_series_u};
/// let coeffs = [Measured::new(1.0_f64, 0.01).unwrap(),
///               Measured::new(2.0_f64, 0.02).unwrap()];
/// let x = Measured::new(0.5_f64, 0.001).unwrap();
/// let result = chebyshev_series_u(&coeffs, x, &mut [0.0; 2]).unwrap();
/// assert_eq!(result.value, 2.0);
/// assert!(result.std_dev > 0.0);
/// ```
///
/// # See also
/// - [`crate::chebyshev_series`] for exact coefficients and point.
/// - [`chebyshev_t_u`] for an individual polynomial.
///
/// # References
///
/// - Same method as `chebyshev_series`; see its sources.
/// - Status: complete
pub fn chebyshev_series_u<T: Float>(
    coeffs: &[Measured<T>],
    x: Measured<T>,
    work: &mut [T],
) -> Result<Uncertain<T>, UncertainError> {
    series_uncertainty(
        coeffs,
        x,
        work,
        crate::chebyshev_series,
        chebyshev_t_with_derivative,
    )
}

/// The [`crate::legendre_series`] sum with independent measured coefficients and point.
/// Use it to evaluate a fitted series whose coefficients and coordinate have measurement errors.
///
/// The analytic derivatives are `df/dc_k = p_k(x)` and `df/dx = sum c_k p'_k(x)`.
/// First-order variance is the sum of the squared derivative times standard deviation
/// for each independent input. Coefficient units carry through to the output;
/// `x` is dimensionless. Correlations require caller propagation.
///
/// # Usage
/// Supply one measured coefficient per term and a work slice of exactly the same length.
/// Work holds the nominal coefficients after the call. The value is the plain call, bit for bit.
/// All finite points are accepted, including outside `[-1, 1]`, subject to overflow.
/// Precision: `f32` values use the plain `f32` calculation; derivatives and variance use
/// `f64` and the standard deviation is rounded to `T`. This is first-order propagation,
/// so large uncertainties or curvature can require caller Monte Carlo.
///
/// # Errors
/// The plain function's errors, a work length mismatch, or an unavailable result on
/// nonfinite value, derivative contribution or standard deviation.
///
/// # Examples
/// ```
/// use ricemath_orthopoly::uncertain::{Measured, legendre_series_u};
/// let coeffs = [Measured::new(1.0_f64, 0.01).unwrap(),
///               Measured::new(2.0_f64, 0.02).unwrap()];
/// let x = Measured::new(0.5_f64, 0.001).unwrap();
/// let result = legendre_series_u(&coeffs, x, &mut [0.0; 2]).unwrap();
/// assert_eq!(result.value, 2.0);
/// assert!(result.std_dev > 0.0);
/// ```
///
/// # See also
/// - [`crate::legendre_series`] for exact coefficients and point.
/// - [`legendre_p_u`] for an individual polynomial.
///
/// # References
///
/// - Same method as `legendre_series`; see its sources.
/// - Status: complete
pub fn legendre_series_u<T: Float>(
    coeffs: &[Measured<T>],
    x: Measured<T>,
    work: &mut [T],
) -> Result<Uncertain<T>, UncertainError> {
    series_uncertainty(
        coeffs,
        x,
        work,
        crate::legendre_series,
        legendre_p_with_derivative,
    )
}
