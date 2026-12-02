use pyo3::{
    exceptions::{PyException, PyValueError},
    prelude::*,
};
use ricemath_orthopoly::Error;
pyo3::create_exception!(ricemath_orthopoly_pyo3, OrthopolyError, PyException);
pyo3::create_exception!(ricemath_orthopoly_pyo3, InvalidInputError, OrthopolyError);
pyo3::create_exception!(ricemath_orthopoly_pyo3, OrderTooLargeError, OrthopolyError);
pyo3::create_exception!(ricemath_orthopoly_pyo3, LengthMismatchError, OrthopolyError);
pyo3::create_exception!(ricemath_orthopoly_pyo3, EmptySliceError, OrthopolyError);
pyo3::create_exception!(ricemath_orthopoly_pyo3, NoConvergenceError, OrthopolyError);
pyo3::create_exception!(ricemath_orthopoly_pyo3, UnknownFamilyError, OrthopolyError);
pyo3::create_exception!(ricemath_orthopoly_pyo3, BatchLengthError, PyValueError);
pub(super) fn map(error: Error) -> PyErr {
    Python::attach(|py| {
        let (mut nm, mut rs, mut val, mut lim) = ("", "", 0, 0);
        let (err, status, status_name) = match error {
            Error::InvalidInput { name, reason } => {
                (nm, rs) = (name, reason);
                (InvalidInputError::new_err(()), 1, "invalid_input")
            }
            Error::OrderTooLarge { name, value, max } => {
                (nm, val, lim) = (name, value, max);
                (OrderTooLargeError::new_err(()), 2, "order_too_large")
            }
            Error::LengthMismatch {
                name,
                expected,
                found,
            } => {
                (nm, val, lim) = (name, found, expected);
                (LengthMismatchError::new_err(()), 3, "length_mismatch")
            }
            Error::EmptySlice { name } => {
                nm = name;
                (EmptySliceError::new_err(()), 4, "empty_slice")
            }
            Error::NoConvergence { reason } => {
                rs = reason;
                (NoConvergenceError::new_err(()), 5, "no_convergence")
            }
            _ => (OrthopolyError::new_err(()), 8, "unknown_error"),
        };
        let detail = err.value(py);
        let fields = || -> PyResult<()> {
            detail.setattr("status", status)?;
            detail.setattr("status_name", status_name)?;
            detail.setattr("name", nm)?;
            detail.setattr("reason", rs)?;
            detail.setattr("value", val)?;
            detail.setattr("limit", lim)?;
            detail.setattr("found", val)?;
            detail.setattr("expected", lim)?;
            detail.setattr("family", 0)?;
            Ok(())
        };
        fields().err().unwrap_or(err)
    })
}
pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    m.add("BatchLengthError", py.get_type::<BatchLengthError>())?;
    m.add("OrthopolyError", py.get_type::<OrthopolyError>())?;
    m.add("InvalidInputError", py.get_type::<InvalidInputError>())?;
    m.add("OrderTooLargeError", py.get_type::<OrderTooLargeError>())?;
    m.add("LengthMismatchError", py.get_type::<LengthMismatchError>())?;
    m.add("EmptySliceError", py.get_type::<EmptySliceError>())?;
    m.add("NoConvergenceError", py.get_type::<NoConvergenceError>())?;
    m.add("UnknownFamilyError", py.get_type::<UnknownFamilyError>())?;
    Ok(())
}
