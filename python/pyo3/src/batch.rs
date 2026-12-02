use super::{
    errors::{BatchLengthError, map},
    rules::{count, family},
};
use pyo3::{
    buffer::{Element, PyBuffer},
    exceptions::PyBufferError,
    prelude::*,
};
use ricemath_orthopoly::{Float, batch as core};
fn buffer<T: Element>(
    input: &Bound<'_, PyAny>,
    name: &str,
    writable: bool,
) -> PyResult<PyBuffer<T>> {
    let fail = || {
        PyBufferError::new_err(format!(
            "{name}: expected a C-contiguous buffer of the native float format{}",
            if writable { ", writable" } else { "" }
        ))
    };
    let buf = PyBuffer::<T>::get(input).map_err(|_| fail())?;
    if !buf.is_c_contiguous() || (writable && buf.readonly()) {
        return Err(fail());
    }
    Ok(buf)
}
fn run<T: Float + Element + Send + Sync>(
    py: Python<'_>,
    xs: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
    call: impl FnOnce(&[T], &mut [T]) -> Result<(), core::BatchError> + Send,
) -> PyResult<()> {
    let xs = buffer::<T>(xs, "xs", false)?.to_vec(py)?;
    let out = buffer::<T>(out, "out", true)?;
    let mut result = vec![T::ZERO; out.item_count()];
    py.detach(|| call(&xs, &mut result))
        .map_err(|error| match error {
            core::BatchError::LengthMismatch { xs, out } => {
                let err = BatchLengthError::new_err("xs and out lengths differ");
                let fields = || -> PyResult<()> {
                    err.value(py).setattr("xs", xs)?;
                    err.value(py).setattr("out", out)
                };
                fields().err().unwrap_or(err)
            }
            core::BatchError::Input { lane, error } => {
                let err = map(error);
                err.value(py).setattr("lane", lane).err().unwrap_or(err)
            }
            _ => PyBufferError::new_err("unknown batch error"),
        })?;
    out.copy_from_slice(py, &result)
}
macro_rules! batches {
    ($t:ty, $eval:ident, $cheb:ident, $leg:ident) => {
        #[pyfunction(signature = (family, n, xs, out, a=0.0, b=0.0))]
        fn $eval(
            py: Python<'_>,
            family: &Bound<'_, PyAny>,
            n: &Bound<'_, PyAny>,
            xs: &Bound<'_, PyAny>,
            out: &Bound<'_, PyAny>,
            a: f64,
            b: f64,
        ) -> PyResult<()> {
            let f = self::family::<$t>(family, a, b)?;
            let n = count(n)?;
            run::<$t>(py, xs, out, |xs, out| core::eval_batch(f, n, xs, out))
        }
        #[pyfunction]
        fn $cheb(
            py: Python<'_>,
            coeffs: &Bound<'_, PyAny>,
            xs: &Bound<'_, PyAny>,
            out: &Bound<'_, PyAny>,
        ) -> PyResult<()> {
            let c = buffer::<$t>(coeffs, "coeffs", false)?.to_vec(py)?;
            run::<$t>(py, xs, out, |xs, out| {
                core::chebyshev_series_batch(&c, xs, out)
            })
        }
        #[pyfunction]
        fn $leg(
            py: Python<'_>,
            coeffs: &Bound<'_, PyAny>,
            xs: &Bound<'_, PyAny>,
            out: &Bound<'_, PyAny>,
        ) -> PyResult<()> {
            let c = buffer::<$t>(coeffs, "coeffs", false)?.to_vec(py)?;
            run::<$t>(py, xs, out, |xs, out| {
                core::legendre_series_batch(&c, xs, out)
            })
        }
    };
}
batches!(
    f64,
    eval_batch,
    chebyshev_series_batch,
    legendre_series_batch
);
batches!(
    f32,
    eval_batch_f32,
    chebyshev_series_batch_f32,
    legendre_series_batch_f32
);
#[pyfunction]
fn batch_kernel() -> &'static str {
    core::batch_kernel()
}
pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(eval_batch, m)?)?;
    m.add_function(wrap_pyfunction!(eval_batch_f32, m)?)?;
    m.add_function(wrap_pyfunction!(chebyshev_series_batch, m)?)?;
    m.add_function(wrap_pyfunction!(chebyshev_series_batch_f32, m)?)?;
    m.add_function(wrap_pyfunction!(legendre_series_batch, m)?)?;
    m.add_function(wrap_pyfunction!(legendre_series_batch_f32, m)?)?;
    m.add_function(wrap_pyfunction!(batch_kernel, m)?)
}
