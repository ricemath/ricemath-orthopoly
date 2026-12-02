use pyo3::{exceptions::PyException, prelude::*};
use ricemath_orthopoly::Error;

pyo3::create_exception!(ricemath_orthopoly_pyo3, OrthopolyError, PyException);
pyo3::create_exception!(ricemath_orthopoly_pyo3, InvalidInputError, OrthopolyError);
pyo3::create_exception!(ricemath_orthopoly_pyo3, OrderTooLargeError, OrthopolyError);
pyo3::create_exception!(ricemath_orthopoly_pyo3, LengthMismatchError, OrthopolyError);
pyo3::create_exception!(ricemath_orthopoly_pyo3, EmptySliceError, OrthopolyError);
pyo3::create_exception!(ricemath_orthopoly_pyo3, NoConvergenceError, OrthopolyError);
pyo3::create_exception!(ricemath_orthopoly_pyo3, UnknownFamilyError, OrthopolyError);

pub(super) fn map(error: Error) -> PyErr {
    Python::attach(|py| {
        let (mut name, mut reason, mut value, mut limit) = ("", "", 0, 0);
        let (err, status, status_name) = match error {
            Error::InvalidInput { name: n, reason: r } => {
                (name, reason) = (n, r);
                (
                    InvalidInputError::new_err("invalid input"),
                    1,
                    "invalid_input",
                )
            }
            Error::OrderTooLarge {
                name: n,
                value: v,
                max,
            } => {
                (name, value, limit) = (n, v, max);
                (
                    OrderTooLargeError::new_err("order too large"),
                    2,
                    "order_too_large",
                )
            }
            Error::LengthMismatch {
                name: n,
                expected,
                found,
            } => {
                (name, value, limit) = (n, found, expected);
                (
                    LengthMismatchError::new_err("length mismatch"),
                    3,
                    "length_mismatch",
                )
            }
            Error::EmptySlice { name: n } => {
                name = n;
                (EmptySliceError::new_err("empty slice"), 4, "empty_slice")
            }
            Error::NoConvergence { reason: r } => {
                reason = r;
                (
                    NoConvergenceError::new_err("no convergence"),
                    5,
                    "no_convergence",
                )
            }
            _ => (OrthopolyError::new_err("unknown error"), 8, "unknown_error"),
        };
        let detail = err.value(py);
        let fields = || -> PyResult<()> {
            detail.setattr("status", status)?;
            detail.setattr("status_name", status_name)?;
            detail.setattr("name", name)?;
            detail.setattr("reason", reason)?;
            detail.setattr("value", value)?;
            detail.setattr("limit", limit)?;
            detail.setattr("found", value)?;
            detail.setattr("expected", limit)?;
            detail.setattr("family", 0)
        };
        fields().err().unwrap_or(err)
    })
}

pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    m.add("OrthopolyError", py.get_type::<OrthopolyError>())?;
    m.add("InvalidInputError", py.get_type::<InvalidInputError>())?;
    m.add("OrderTooLargeError", py.get_type::<OrderTooLargeError>())?;
    m.add("LengthMismatchError", py.get_type::<LengthMismatchError>())?;
    m.add("EmptySliceError", py.get_type::<EmptySliceError>())?;
    m.add("NoConvergenceError", py.get_type::<NoConvergenceError>())?;
    m.add("UnknownFamilyError", py.get_type::<UnknownFamilyError>())?;
    Ok(())
}
