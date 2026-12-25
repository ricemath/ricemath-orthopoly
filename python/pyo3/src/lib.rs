#![forbid(unsafe_code)]
//! Compiled Python bindings for classical polynomial evaluation.
mod batch;
mod errors;
mod evaluate;
mod keep;
mod rules;
use pyo3::prelude::*;
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", ricemath_orthopoly::VERSION)?;
    errors::register(m)?;
    evaluate::register(m)?;
    rules::register(m)?;
    batch::register(m)
}
