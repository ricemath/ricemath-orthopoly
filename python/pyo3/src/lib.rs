#![forbid(unsafe_code)]
//! Compiled Python bindings for classical polynomial evaluation.
mod batch;
mod errors;
mod evaluate;
mod rules;
use pyo3::prelude::*;
#[pymodule]
#[pyo3(name = "_native_pyo3")]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", ricemath_orthopoly::VERSION)?;
    errors::register(m)?;
    evaluate::register(m)?;
    rules::register(m)?;
    batch::register(m)
}
