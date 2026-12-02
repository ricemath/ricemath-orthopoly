use super::errors::map;
use pyo3::{exceptions::PyValueError, prelude::*, types::PyInt};
use ricemath_orthopoly::{self as core, Float};

fn count(input: &Bound<'_, PyAny>) -> PyResult<usize> {
    if input.is_instance_of::<PyInt>() {
        if let Ok(value) = input.extract::<usize>() {
            return Ok(value);
        }
    }
    Err(PyValueError::new_err(
        "n and length must be nonnegative integers representable as size_t",
    ))
}

macro_rules! evaluation {
    ($v:ident, $d:ident, $a:ident, $vf:ident, $df:ident, $af:ident, [$($p:ident),*]) => {
        mod $v {
            use super::{core, count, map, Float};
            use pyo3::prelude::*;
            evaluation!(@impl $v, $d, $a, $v, $d, $a, f64, [$($p),*]);
            evaluation!(@impl $vf, $df, $af, $v, $d, $a, f32, [$($p),*]);
            pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
                m.add_function(wrap_pyfunction!($v, m)?)?;
                m.add_function(wrap_pyfunction!($d, m)?)?;
                m.add_function(wrap_pyfunction!($a, m)?)?;
                m.add_function(wrap_pyfunction!($vf, m)?)?;
                m.add_function(wrap_pyfunction!($df, m)?)?;
                m.add_function(wrap_pyfunction!($af, m)?)
            }
        }
    };
    (@impl $v:ident, $d:ident, $a:ident, $cv:ident, $cd:ident, $ca:ident, $t:ty, [$($p:ident),*]) => {
        #[pyfunction]
        fn $v(n: &Bound<'_, PyAny>, $($p: f64,)* x: f64) -> PyResult<f64> {
            core::$cv(count(n)?, $(<$t as Float>::from_f64($p),)* <$t as Float>::from_f64(x))
                .map(Float::to_f64).map_err(map)
        }
        #[pyfunction]
        fn $d(n: &Bound<'_, PyAny>, $($p: f64,)* x: f64) -> PyResult<(f64, f64)> {
            core::$cd(count(n)?, $(<$t as Float>::from_f64($p),)* <$t as Float>::from_f64(x))
                .map(|(v, d)| (v.to_f64(), d.to_f64())).map_err(map)
        }
        #[pyfunction]
        fn $a($($p: f64,)* x: f64, length: &Bound<'_, PyAny>) -> PyResult<Vec<f64>> {
            let length = count(length)?;
            if length > core::MAX_ORDER + 1 {
                return Err(map(core::Error::OrderTooLarge { name: "n", value: length - 1, max: core::MAX_ORDER }));
            }
            let mut out = vec![<$t as Float>::ZERO; length];
            core::$ca($(<$t as Float>::from_f64($p),)* <$t as Float>::from_f64(x), &mut out).map_err(map)?;
            Ok(out.into_iter().map(Float::to_f64).collect())
        }
    };
}
evaluation!(
    legendre_p,
    legendre_p_with_derivative,
    legendre_p_all,
    legendre_p_f32,
    legendre_p_with_derivative_f32,
    legendre_p_all_f32,
    []
);
evaluation!(
    chebyshev_t,
    chebyshev_t_with_derivative,
    chebyshev_t_all,
    chebyshev_t_f32,
    chebyshev_t_with_derivative_f32,
    chebyshev_t_all_f32,
    []
);
evaluation!(
    chebyshev_u,
    chebyshev_u_with_derivative,
    chebyshev_u_all,
    chebyshev_u_f32,
    chebyshev_u_with_derivative_f32,
    chebyshev_u_all_f32,
    []
);
evaluation!(
    hermite_h,
    hermite_h_with_derivative,
    hermite_h_all,
    hermite_h_f32,
    hermite_h_with_derivative_f32,
    hermite_h_all_f32,
    []
);
evaluation!(
    hermite_he,
    hermite_he_with_derivative,
    hermite_he_all,
    hermite_he_f32,
    hermite_he_with_derivative_f32,
    hermite_he_all_f32,
    []
);
evaluation!(
    laguerre_l,
    laguerre_l_with_derivative,
    laguerre_l_all,
    laguerre_l_f32,
    laguerre_l_with_derivative_f32,
    laguerre_l_all_f32,
    []
);
evaluation!(
    gen_laguerre_l,
    gen_laguerre_l_with_derivative,
    gen_laguerre_l_all,
    gen_laguerre_l_f32,
    gen_laguerre_l_with_derivative_f32,
    gen_laguerre_l_all_f32,
    [alpha]
);
evaluation!(
    gegenbauer_c,
    gegenbauer_c_with_derivative,
    gegenbauer_c_all,
    gegenbauer_c_f32,
    gegenbauer_c_with_derivative_f32,
    gegenbauer_c_all_f32,
    [lam]
);
evaluation!(
    jacobi_p,
    jacobi_p_with_derivative,
    jacobi_p_all,
    jacobi_p_f32,
    jacobi_p_with_derivative_f32,
    jacobi_p_all_f32,
    [alpha, beta]
);

#[pyfunction]
fn max_order() -> usize {
    core::MAX_ORDER
}

pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(max_order, m)?)?;
    legendre_p::register(m)?;
    chebyshev_t::register(m)?;
    chebyshev_u::register(m)?;
    hermite_h::register(m)?;
    hermite_he::register(m)?;
    laguerre_l::register(m)?;
    gen_laguerre_l::register(m)?;
    gegenbauer_c::register(m)?;
    jacobi_p::register(m)?;
    Ok(())
}
