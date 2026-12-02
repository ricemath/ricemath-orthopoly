use super::errors::{map, unknown};
use pyo3::{exceptions::PyValueError, prelude::*, types::PyInt};
use ricemath_orthopoly::{self as core, Float};
macro_rules! families {
    ($($variant:ident => $value:expr),* $(,)?) => {
        #[pyclass(eq, eq_int, rename_all = "SCREAMING_SNAKE_CASE")]
        #[derive(Clone, Copy, Debug, PartialEq)]
        #[repr(i32)]
        pub(super) enum Family { $($variant),* }
        pub(super) fn family<T: Float>(input: &Bound<'_, PyAny>, a: f64, b: f64) -> PyResult<core::Family<T>> {
            let code = input.extract::<PyRef<'_, Family>>().map(|v| *v as i32).or_else(|_| input.extract::<i32>())?;
            let a = T::from_f64(a); let b = T::from_f64(b);
            $(if code == Family::$variant as i32 { return Ok($value(a, b)); })*
            Err(unknown(code))
        }
    };
}
families! {
    Legendre => |_, _| core::Family::Legendre, ChebyshevT => |_, _| core::Family::ChebyshevT,
    ChebyshevU => |_, _| core::Family::ChebyshevU, HermiteH => |_, _| core::Family::HermiteH,
    HermiteHe => |_, _| core::Family::HermiteHe, Laguerre => |alpha, _| core::Family::Laguerre { alpha },
    Gegenbauer => |lambda, _| core::Family::Gegenbauer { lambda }, Jacobi => |alpha, beta| core::Family::Jacobi { alpha, beta },
}
pub(super) fn count(input: &Bound<'_, PyAny>) -> PyResult<usize> {
    if input.is_instance_of::<PyInt>() {
        if let Ok(n) = input.extract() {
            return Ok(n);
        }
    }
    Err(PyValueError::new_err(
        "counts must be nonnegative integers representable as size_t",
    ))
}
fn family_error(error: core::Error, input: &Bound<'_, PyAny>) -> PyErr {
    let err = map(error);
    let code = input
        .extract::<PyRef<'_, Family>>()
        .map(|v| *v as i32)
        .or_else(|_| input.extract::<i32>());
    code.and_then(|code| err.value(input.py()).setattr("family", code))
        .err()
        .unwrap_or(err)
}
fn size(input: &Bound<'_, PyAny>) -> PyResult<usize> {
    let n = count(input)?;
    if n > core::MAX_ORDER + 1 {
        return Err(map(core::Error::OrderTooLarge {
            name: "n",
            value: n - 1,
            max: core::MAX_ORDER,
        }));
    }
    Ok(n)
}
fn same(name: &'static str, expected: usize, found: usize) -> PyResult<()> {
    if expected != found {
        return Err(map(core::Error::LengthMismatch {
            name,
            expected,
            found,
        }));
    }
    Ok(())
}
fn values<T: Float>(v: Vec<f64>) -> Vec<T> {
    v.into_iter().map(T::from_f64).collect()
}
fn pair<T: Float>((a, b): (T, T)) -> (f64, f64) {
    (a.to_f64(), b.to_f64())
}
fn lists<T: Float>(a: Vec<T>, b: Vec<T>) -> (Vec<f64>, Vec<f64>) {
    (
        a.into_iter().map(Float::to_f64).collect(),
        b.into_iter().map(Float::to_f64).collect(),
    )
}
macro_rules! bind {
    ($v:ident, $vf:ident, [$($sig:tt)*], ($($arg:ident: $ty:ty),*) -> $ret:ty, $body:block) => {
        mod $v {
            use super::Float;
            use pyo3::prelude::*;
            fn run<T: Float>($($arg: $ty),*) -> PyResult<$ret> $body
            #[pyfunction(signature = ($($sig)*))]
            fn $v($($arg: $ty),*) -> PyResult<$ret> { run::<f64>($($arg),*) }
            #[pyfunction(signature = ($($sig)*))]
            fn $vf($($arg: $ty),*) -> PyResult<$ret> { run::<f32>($($arg),*) }
            pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
                m.add_function(wrap_pyfunction!($v, m)?)?; m.add_function(wrap_pyfunction!($vf, m)?)
            }
        }
    };
}
macro_rules! bindings {
    ($(($v:ident, $vf:ident, [$($sig:tt)*], ($($arg:ident: $ty:ty),*) -> $ret:ty, $body:block));* $(;)?) => {
        $(bind!($v, $vf, [$($sig)*], ($($arg: $ty),*) -> $ret, $body);)*
        pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
            m.add_class::<Family>()?; $($v::register(m)?;)* Ok(())
        }
    };
}
bindings! {
(family_check, family_check_f32, [family, a=0.0, b=0.0], (family: &Bound<'_, PyAny>, a: f64, b: f64) -> (), { super::family::<T>(family, a, b)?.check().map_err(|e| super::family_error(e, family)) });
(family_support, family_support_f32, [family, a=0.0, b=0.0], (family: &Bound<'_, PyAny>, a: f64, b: f64) -> (f64, f64), { Ok(super::pair(super::family::<T>(family, a, b)?.support())) });
(family_is_symmetric, family_is_symmetric_f32, [family, a=0.0, b=0.0], (family: &Bound<'_, PyAny>, a: f64, b: f64) -> bool, { Ok(super::family::<T>(family, a, b)?.is_symmetric()) });
(recurrence_coefficients, recurrence_coefficients_f32, [family, k, a=0.0, b=0.0], (family: &Bound<'_, PyAny>, k: &Bound<'_, PyAny>, a: f64, b: f64) -> (f64, f64), { super::core::recurrence_coefficients(super::family::<T>(family, a, b)?, super::count(k)?).map(super::pair).map_err(|e| super::family_error(e, family)) });
(recurrence_table, recurrence_table_f32, [family, length, a=0.0, b=0.0], (family: &Bound<'_, PyAny>, length: &Bound<'_, PyAny>, a: f64, b: f64) -> (Vec<f64>, Vec<f64>), { let n = super::size(length)?; let (mut al, mut be) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::recurrence_table(super::family::<T>(family, a, b)?, &mut al, &mut be).map_err(|e| super::family_error(e, family))?; Ok(super::lists(al, be)) });
(chebyshev_series, chebyshev_series_f32, [coeffs, x], (coeffs: Vec<f64>, x: f64) -> f64, { super::core::chebyshev_series(&super::values::<T>(coeffs), T::from_f64(x)).map(Float::to_f64).map_err(super::map) });
(legendre_series, legendre_series_f32, [coeffs, x], (coeffs: Vec<f64>, x: f64) -> f64, { super::core::legendre_series(&super::values::<T>(coeffs), T::from_f64(x)).map(Float::to_f64).map_err(super::map) });
(gauss_legendre, gauss_legendre_f32, [n], (n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_legendre(&mut x, &mut w).map_err(super::map)?; Ok(super::lists(x, w)) });
(gauss_chebyshev_t, gauss_chebyshev_t_f32, [n], (n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_chebyshev_t(&mut x, &mut w).map_err(super::map)?; Ok(super::lists(x, w)) });
(gauss_chebyshev_u, gauss_chebyshev_u_f32, [n], (n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_chebyshev_u(&mut x, &mut w).map_err(super::map)?; Ok(super::lists(x, w)) });
(gauss_lobatto_legendre, gauss_lobatto_legendre_f32, [n], (n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_lobatto_legendre(&mut x, &mut w).map_err(super::map)?; Ok(super::lists(x, w)) });
(gauss_radau_legendre, gauss_radau_legendre_f32, [n], (n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_radau_legendre(&mut x, &mut w).map_err(super::map)?; Ok(super::lists(x, w)) });
(gauss_hermite, gauss_hermite_f32, [n], (n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_hermite(&mut x, &mut w, &mut vec![T::ZERO; n]).map_err(super::map)?; Ok(super::lists(x, w)) });
(gauss_hermite_e, gauss_hermite_e_f32, [n], (n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_hermite_e(&mut x, &mut w, &mut vec![T::ZERO; n]).map_err(super::map)?; Ok(super::lists(x, w)) });
(gauss_laguerre, gauss_laguerre_f32, [n], (n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_laguerre(&mut x, &mut w, &mut vec![T::ZERO; n]).map_err(super::map)?; Ok(super::lists(x, w)) });
(gauss_gen_laguerre, gauss_gen_laguerre_f32, [alpha, n], (alpha: f64, n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_gen_laguerre(T::from_f64(alpha), &mut x, &mut w, &mut vec![T::ZERO; n]).map_err(super::map)?; Ok(super::lists(x, w)) });
(gauss_gegenbauer, gauss_gegenbauer_f32, [lam, n], (lam: f64, n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_gegenbauer(T::from_f64(lam), &mut x, &mut w, &mut vec![T::ZERO; n]).map_err(super::map)?; Ok(super::lists(x, w)) });
(gauss_jacobi, gauss_jacobi_f32, [alpha, beta, n], (alpha: f64, beta: f64, n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_jacobi(T::from_f64(alpha), T::from_f64(beta), &mut x, &mut w, &mut vec![T::ZERO; n]).map_err(super::map)?; Ok(super::lists(x, w)) });
(gauss_from_recurrence, gauss_from_recurrence_f32, [alpha, beta], (alpha: Vec<f64>, beta: Vec<f64>) -> (Vec<f64>, Vec<f64>), { let n = alpha.len(); super::same("beta", n, beta.len())?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_from_recurrence(&super::values::<T>(alpha), &super::values::<T>(beta), &mut x, &mut w, &mut vec![T::ZERO; n]).map_err(super::map)?; Ok(super::lists(x, w)) });
(stieltjes, stieltjes_f32, [nodes, weights, m], (nodes: Vec<f64>, weights: Vec<f64>, m: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let m = super::count(m)?; super::same("weights", nodes.len(), weights.len())?; if m > nodes.len() { super::same("m", nodes.len(), m)?; } let (mut a, mut b) = (vec![T::ZERO; m], vec![T::ZERO; m]); super::core::stieltjes(&super::values::<T>(nodes.clone()), &super::values::<T>(weights), &mut a, &mut b, &mut vec![T::ZERO; 2 * nodes.len()]).map_err(super::map)?; Ok(super::lists(a, b)) });
(lanczos, lanczos_f32, [nodes, weights, m], (nodes: Vec<f64>, weights: Vec<f64>, m: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let m = super::count(m)?; super::same("weights", nodes.len(), weights.len())?; if m > nodes.len() { super::same("m", nodes.len(), m)?; } let (mut a, mut b) = (vec![T::ZERO; m], vec![T::ZERO; m]); super::core::lanczos(&super::values::<T>(nodes.clone()), &super::values::<T>(weights), &mut a, &mut b, &mut vec![T::ZERO; 2 * nodes.len()]).map_err(super::map)?; Ok(super::lists(a, b)) });
}
