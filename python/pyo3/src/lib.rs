#![forbid(unsafe_code)]
//! Compiled Python bindings for classical polynomial evaluation.
mod errors;
mod rules;
mod batch;
mod evaluate;
use pyo3::prelude::*;
#[pymodule]
fn ricemath_orthopoly_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", ricemath_orthopoly::VERSION)?;
    errors::register(m)?;
    evaluate::register(m)?;
    rules::register(m)?;
    batch::register(m)
}
