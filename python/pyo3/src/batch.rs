use super::{
    errors::{BatchLengthError, map},
    rules::{count, family},
};
use pyo3::{
    buffer::{Element, PyBuffer},
    exceptions::PyBufferError,
    prelude::*,
    types::PyMemoryView,
};
use ricemath_orthopoly::batch as core;
fn buffer<T: Element>(
    input: &Bound<'_, PyAny>,
    name: &str,
    writable: bool,
) -> PyResult<Option<PyBuffer<T>>> {
    let fail =
        || PyBufferError::new_err(format!("{name}: expected contiguous native float buffer"));
    // Empty exporters may use an unaligned sentinel pointer; no element is read.
    let view = PyMemoryView::from(input).map_err(|_| fail())?;
    if view.getattr("nbytes")?.extract::<usize>()? == 0 {
        let format = if ::core::mem::size_of::<T>() == 8 {
            "d"
        } else {
            "f"
        };
        if view.getattr("format")?.extract::<&str>()? != format
            || !view.getattr("c_contiguous")?.extract::<bool>()?
            || (writable && view.getattr("readonly")?.extract::<bool>()?)
        {
            return Err(fail());
        }
        return Ok(None);
    }
    let buf = PyBuffer::<T>::get(view.as_any()).map_err(|_| fail())?;
    if !buf.is_c_contiguous() || (writable && buf.readonly()) {
        return Err(fail());
    }
    Ok(Some(buf))
}
fn values<T: Element + Copy>(input: Option<PyBuffer<T>>, py: Python<'_>) -> PyResult<Vec<T>> {
    input.map_or_else(|| Ok(Vec::new()), |buf| buf.to_vec(py))
}
macro_rules! execute {
    ($t:ty, $py:ident, $xs:ident, $out:ident, $call:expr) => {{
        let xs = values(buffer::<$t>($xs, "xs", false)?, $py)?;
        let out = buffer::<$t>($out, "out", true)?;
        let mut result = vec![0.0; out.as_ref().map_or(0, |buf| buf.item_count())];
        $py.detach(|| $call(&xs, &mut result))
            .map_err(|error| match error {
                core::BatchError::LengthMismatch { xs, out } => {
                    let err = BatchLengthError::new_err("xs and out lengths differ");
                    let fields = || -> PyResult<()> {
                        err.value($py).setattr("xs", xs)?;
                        err.value($py).setattr("out", out)
                    };
                    fields().err().unwrap_or(err)
                }
                core::BatchError::Input { lane, error } => {
                    let err = map(error);
                    err.value($py).setattr("lane", lane).err().unwrap_or(err)
                }
                _ => PyBufferError::new_err("unknown batch error"),
            })?;
        out.map_or(Ok(()), |buf| buf.copy_from_slice($py, &result))
    }};
}
macro_rules! batches {
    ($($t:ty, $eval:ident, [$($series:ident => $native:ident),*]);* $(;)?) => {
        $(#[pyfunction(signature = (family, n, xs, out, a=0.0, b=0.0))]
        fn $eval(py: Python<'_>, family: &Bound<'_, PyAny>, n: &Bound<'_, PyAny>, xs: &Bound<'_, PyAny>, out: &Bound<'_, PyAny>, a: f64, b: f64) -> PyResult<()> {
            let f = self::family::<$t>(family, a, b)?; let n = count(n)?;
            execute!($t, py, xs, out, |xs, out| core::eval_batch(f, n, xs, out))
        }
        $(#[pyfunction]
        fn $series(py: Python<'_>, coeffs: &Bound<'_, PyAny>, xs: &Bound<'_, PyAny>, out: &Bound<'_, PyAny>) -> PyResult<()> {
            let c = values(buffer::<$t>(coeffs, "coeffs", false)?, py)?;
            execute!($t, py, xs, out, |xs, out| core::$native(&c, xs, out))
        })*)*
        pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(m.add_function(wrap_pyfunction!($eval, m)?)?;
            $(m.add_function(wrap_pyfunction!($series, m)?)?;)*)*
            m.add_function(wrap_pyfunction!(batch_kernel, m)?)
        }
    };
}
batches! {
    f64, eval_batch, [chebyshev_series_batch => chebyshev_series_batch, legendre_series_batch => legendre_series_batch];
    f32, eval_batch_f32, [chebyshev_series_batch_f32 => chebyshev_series_batch, legendre_series_batch_f32 => legendre_series_batch];
}
#[pyfunction]
fn batch_kernel() -> &'static str {
    core::batch_kernel()
}
