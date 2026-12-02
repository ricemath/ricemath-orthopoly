use super::errors::{UnknownFamilyError, map};
use pyo3::{exceptions::PyValueError, prelude::*, types::PyInt};
use ricemath_orthopoly::{self as core, Float};
#[pyclass(eq, eq_int)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(i32)]
pub(super) enum Family {
    #[pyo3(name = "LEGENDRE")]
    Legendre,
    #[pyo3(name = "CHEBYSHEV_T")]
    ChebyshevT,
    #[pyo3(name = "CHEBYSHEV_U")]
    ChebyshevU,
    #[pyo3(name = "HERMITE_H")]
    HermiteH,
    #[pyo3(name = "HERMITE_HE")]
    HermiteHe,
    #[pyo3(name = "LAGUERRE")]
    Laguerre,
    #[pyo3(name = "GEGENBAUER")]
    Gegenbauer,
    #[pyo3(name = "JACOBI")]
    Jacobi,
}
pub(super) fn family<T: Float>(
    input: &Bound<'_, PyAny>,
    a: f64,
    b: f64,
) -> PyResult<core::Family<T>> {
    let code = input
        .extract::<PyRef<'_, Family>>()
        .map(|v| *v as i32)
        .or_else(|_| input.extract::<i32>())?;
    Ok(match code {
        0 => core::Family::Legendre,
        1 => core::Family::ChebyshevT,
        2 => core::Family::ChebyshevU,
        3 => core::Family::HermiteH,
        4 => core::Family::HermiteHe,
        5 => core::Family::Laguerre {
            alpha: T::from_f64(a),
        },
        6 => core::Family::Gegenbauer {
            lambda: T::from_f64(a),
        },
        7 => core::Family::Jacobi {
            alpha: T::from_f64(a),
            beta: T::from_f64(b),
        },
        _ => {
            let err = UnknownFamilyError::new_err(());
            let value = err.value(input.py());
            for (key, val) in [
                ("status", 9_i64),
                ("value", i64::from(code)),
                ("found", i64::from(code)),
                ("limit", 0),
                ("expected", 0),
                ("family", i64::from(code)),
            ] {
                value.setattr(key, val)?;
            }
            for (key, val) in [
                ("status_name", "unknown_family"),
                ("name", "family"),
                ("reason", ""),
            ] {
                value.setattr(key, val)?;
            }
            return Err(err);
        }
    })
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
bind!(family_check, family_check_f32, [family, a=0.0, b=0.0], (family: &Bound<'_, PyAny>, a: f64, b: f64) -> (), { super::family::<T>(family, a, b)?.check().map_err(super::map) });
bind!(family_support, family_support_f32, [family, a=0.0, b=0.0], (family: &Bound<'_, PyAny>, a: f64, b: f64) -> (f64, f64), { Ok(super::pair(super::family::<T>(family, a, b)?.support())) });
bind!(family_is_symmetric, family_is_symmetric_f32, [family, a=0.0, b=0.0], (family: &Bound<'_, PyAny>, a: f64, b: f64) -> bool, { Ok(super::family::<T>(family, a, b)?.is_symmetric()) });
bind!(recurrence_coefficients, recurrence_coefficients_f32, [family, k, a=0.0, b=0.0], (family: &Bound<'_, PyAny>, k: &Bound<'_, PyAny>, a: f64, b: f64) -> (f64, f64), { super::core::recurrence_coefficients(super::family::<T>(family, a, b)?, super::count(k)?).map(super::pair).map_err(super::map) });
bind!(recurrence_table, recurrence_table_f32, [family, length, a=0.0, b=0.0], (family: &Bound<'_, PyAny>, length: &Bound<'_, PyAny>, a: f64, b: f64) -> (Vec<f64>, Vec<f64>), { let n = super::size(length)?; let (mut al, mut be) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::recurrence_table(super::family::<T>(family, a, b)?, &mut al, &mut be).map_err(super::map)?; Ok(super::lists(al, be)) });
bind!(chebyshev_series, chebyshev_series_f32, [coeffs, x], (coeffs: Vec<f64>, x: f64) -> f64, { super::core::chebyshev_series(&super::values::<T>(coeffs), T::from_f64(x)).map(Float::to_f64).map_err(super::map) });
bind!(legendre_series, legendre_series_f32, [coeffs, x], (coeffs: Vec<f64>, x: f64) -> f64, { super::core::legendre_series(&super::values::<T>(coeffs), T::from_f64(x)).map(Float::to_f64).map_err(super::map) });
bind!(gauss_legendre, gauss_legendre_f32, [n], (n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_legendre(&mut x, &mut w).map_err(super::map)?; Ok(super::lists(x, w)) });
bind!(gauss_chebyshev_t, gauss_chebyshev_t_f32, [n], (n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_chebyshev_t(&mut x, &mut w).map_err(super::map)?; Ok(super::lists(x, w)) });
bind!(gauss_chebyshev_u, gauss_chebyshev_u_f32, [n], (n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_chebyshev_u(&mut x, &mut w).map_err(super::map)?; Ok(super::lists(x, w)) });
bind!(gauss_lobatto_legendre, gauss_lobatto_legendre_f32, [n], (n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_lobatto_legendre(&mut x, &mut w).map_err(super::map)?; Ok(super::lists(x, w)) });
bind!(gauss_radau_legendre, gauss_radau_legendre_f32, [n], (n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_radau_legendre(&mut x, &mut w).map_err(super::map)?; Ok(super::lists(x, w)) });
bind!(gauss_hermite, gauss_hermite_f32, [n], (n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_hermite(&mut x, &mut w, &mut vec![T::ZERO; n]).map_err(super::map)?; Ok(super::lists(x, w)) });
bind!(gauss_hermite_e, gauss_hermite_e_f32, [n], (n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_hermite_e(&mut x, &mut w, &mut vec![T::ZERO; n]).map_err(super::map)?; Ok(super::lists(x, w)) });
bind!(gauss_laguerre, gauss_laguerre_f32, [n], (n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_laguerre(&mut x, &mut w, &mut vec![T::ZERO; n]).map_err(super::map)?; Ok(super::lists(x, w)) });
bind!(gauss_gen_laguerre, gauss_gen_laguerre_f32, [alpha, n], (alpha: f64, n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_gen_laguerre(T::from_f64(alpha), &mut x, &mut w, &mut vec![T::ZERO; n]).map_err(super::map)?; Ok(super::lists(x, w)) });
bind!(gauss_gegenbauer, gauss_gegenbauer_f32, [lam, n], (lam: f64, n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_gegenbauer(T::from_f64(lam), &mut x, &mut w, &mut vec![T::ZERO; n]).map_err(super::map)?; Ok(super::lists(x, w)) });
bind!(gauss_jacobi, gauss_jacobi_f32, [alpha, beta, n], (alpha: f64, beta: f64, n: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let n = super::size(n)?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_jacobi(T::from_f64(alpha), T::from_f64(beta), &mut x, &mut w, &mut vec![T::ZERO; n]).map_err(super::map)?; Ok(super::lists(x, w)) });
bind!(gauss_from_recurrence, gauss_from_recurrence_f32, [alpha, beta], (alpha: Vec<f64>, beta: Vec<f64>) -> (Vec<f64>, Vec<f64>), { let n = alpha.len(); super::same("beta", n, beta.len())?; let (mut x, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]); super::core::gauss_from_recurrence(&super::values::<T>(alpha), &super::values::<T>(beta), &mut x, &mut w, &mut vec![T::ZERO; n]).map_err(super::map)?; Ok(super::lists(x, w)) });
bind!(stieltjes, stieltjes_f32, [nodes, weights, m], (nodes: Vec<f64>, weights: Vec<f64>, m: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let m = super::count(m)?; super::same("weights", nodes.len(), weights.len())?; if m > nodes.len() { super::same("m", nodes.len(), m)?; } let (mut a, mut b) = (vec![T::ZERO; m], vec![T::ZERO; m]); super::core::stieltjes(&super::values::<T>(nodes.clone()), &super::values::<T>(weights), &mut a, &mut b, &mut vec![T::ZERO; 2 * nodes.len()]).map_err(super::map)?; Ok(super::lists(a, b)) });
bind!(lanczos, lanczos_f32, [nodes, weights, m], (nodes: Vec<f64>, weights: Vec<f64>, m: &Bound<'_, PyAny>) -> (Vec<f64>, Vec<f64>), { let m = super::count(m)?; super::same("weights", nodes.len(), weights.len())?; if m > nodes.len() { super::same("m", nodes.len(), m)?; } let (mut a, mut b) = (vec![T::ZERO; m], vec![T::ZERO; m]); super::core::lanczos(&super::values::<T>(nodes.clone()), &super::values::<T>(weights), &mut a, &mut b, &mut vec![T::ZERO; 2 * nodes.len()]).map_err(super::map)?; Ok(super::lists(a, b)) });
pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Family>()?;
    family_check::register(m)?;
    family_support::register(m)?;
    family_is_symmetric::register(m)?;
    recurrence_coefficients::register(m)?;
    recurrence_table::register(m)?;
    chebyshev_series::register(m)?;
    legendre_series::register(m)?;
    gauss_legendre::register(m)?;
    gauss_chebyshev_t::register(m)?;
    gauss_chebyshev_u::register(m)?;
    gauss_lobatto_legendre::register(m)?;
    gauss_radau_legendre::register(m)?;
    gauss_hermite::register(m)?;
    gauss_hermite_e::register(m)?;
    gauss_laguerre::register(m)?;
    gauss_gen_laguerre::register(m)?;
    gauss_gegenbauer::register(m)?;
    gauss_jacobi::register(m)?;
    gauss_from_recurrence::register(m)?;
    stieltjes::register(m)?;
    lanczos::register(m)?;
    Ok(())
}
