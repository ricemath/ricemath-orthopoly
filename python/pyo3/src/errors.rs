use pyo3::exceptions::{PyOSError, PyUserWarning, PyValueError};
use pyo3::{exceptions::PyException, prelude::*};
use ricemath_orthopoly::Error;
pyo3::create_exception!(pyrmathorthopoly, OrthopolyError, PyException);
pyo3::create_exception!(pyrmathorthopoly, InvalidInputError, OrthopolyError);
pyo3::create_exception!(pyrmathorthopoly, OrderTooLargeError, OrthopolyError);
pyo3::create_exception!(pyrmathorthopoly, LengthMismatchError, OrthopolyError);
pyo3::create_exception!(pyrmathorthopoly, EmptySliceError, OrthopolyError);
pyo3::create_exception!(pyrmathorthopoly, NoConvergenceError, OrthopolyError);
pyo3::create_exception!(pyrmathorthopoly, UnknownFamilyError, OrthopolyError);
pyo3::create_exception!(pyrmathorthopoly, BadStdDevError, OrthopolyError);
pyo3::create_exception!(pyrmathorthopoly, BadCorrelationError, OrthopolyError);
pyo3::create_exception!(pyrmathorthopoly, UnavailableError, OrthopolyError);
pyo3::create_exception!(pyrmathorthopoly, NearLimitWarning, PyUserWarning);
pyo3::create_exception!(pyrmathorthopoly, BatchLengthError, PyValueError);

/// Value and derivative of a measured call; an unavailable field is None with a reason.
#[pyclass(module = "pyrmathorthopoly", get_all)]
pub(super) struct UncertainResult {
    value: Py<PyAny>,
    derivative: Py<PyAny>,
    unavailable: Py<PyAny>,
}
#[pymethods]
impl UncertainResult {
    #[new]
    fn new(value: Py<PyAny>, derivative: Py<PyAny>, unavailable: Py<PyAny>) -> Self {
        Self {
            value,
            derivative,
            unavailable,
        }
    }
    fn __iter__(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let pair = pyo3::types::PyTuple::new(py, [&self.value, &self.derivative])?;
        Ok(pair.try_iter()?.into_any().unbind())
    }
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        Ok(format!(
            "UncertainResult(value={}, derivative={}, unavailable={})",
            self.value.bind(py).repr()?,
            self.derivative.bind(py).repr()?,
            self.unavailable.bind(py).repr()?
        ))
    }
}
pyo3::create_exception!(pyrmathorthopoly, LibraryNotFoundError, PyOSError);
pub(super) fn map(error: Error) -> PyErr {
    detail(Some(error), 0)
}
pub(super) fn unknown(family: i32) -> PyErr {
    detail(None, family)
}
fn detail(error: Option<Error>, family: i32) -> PyErr {
    Python::attach(|py| {
        let (mut nm, mut rs, mut val, mut lim) = ("", "", 0, 0);
        let (err, status, status_name) = match error {
            Some(Error::InvalidInput { name, reason }) => {
                (nm, rs) = (name, reason);
                (InvalidInputError::new_err(()), 1, "invalid_input")
            }
            Some(Error::OrderTooLarge { name, value, max }) => {
                (nm, val, lim) = (name, value, max);
                (OrderTooLargeError::new_err(()), 2, "order_too_large")
            }
            Some(Error::LengthMismatch {
                name,
                expected,
                found,
            }) => {
                (nm, val, lim) = (name, found, expected);
                (LengthMismatchError::new_err(()), 3, "length_mismatch")
            }
            Some(Error::EmptySlice { name }) => {
                nm = name;
                (EmptySliceError::new_err(()), 4, "empty_slice")
            }
            Some(Error::NoConvergence { reason }) => {
                rs = reason;
                (NoConvergenceError::new_err(()), 5, "no_convergence")
            }
            None => {
                nm = "family";
                (UnknownFamilyError::new_err(()), 9, "unknown_family")
            }
            _ => (OrthopolyError::new_err(()), 8, "unknown_error"),
        };
        let detail = err.value(py);
        let fields = || -> PyResult<()> {
            detail.setattr("status", status)?;
            detail.setattr("status_name", status_name)?;
            detail.setattr("name", nm)?;
            detail.setattr("reason", rs)?;
            let val = if error.is_none() {
                u64::from_ne_bytes(i64::from(family).to_ne_bytes())
            } else {
                u64::try_from(val).unwrap_or(0)
            };
            detail.setattr("value", val)?;
            detail.setattr("limit", lim)?;
            detail.setattr("found", val)?;
            detail.setattr("expected", lim)?;
            detail.setattr("family", family)?;
            Ok(())
        };
        fields().err().unwrap_or(err)
    })
}
pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    m.add("BatchLengthError", py.get_type::<BatchLengthError>())?;
    m.add(
        "LibraryNotFoundError",
        py.get_type::<LibraryNotFoundError>(),
    )?;
    m.add("OrthopolyError", py.get_type::<OrthopolyError>())?;
    m.add("InvalidInputError", py.get_type::<InvalidInputError>())?;
    m.add("OrderTooLargeError", py.get_type::<OrderTooLargeError>())?;
    m.add("LengthMismatchError", py.get_type::<LengthMismatchError>())?;
    m.add("EmptySliceError", py.get_type::<EmptySliceError>())?;
    m.add("NoConvergenceError", py.get_type::<NoConvergenceError>())?;
    m.add("UnknownFamilyError", py.get_type::<UnknownFamilyError>())?;
    m.add("BadStdDevError", py.get_type::<BadStdDevError>())?;
    m.add("BadCorrelationError", py.get_type::<BadCorrelationError>())?;
    m.add("UnavailableError", py.get_type::<UnavailableError>())?;
    m.add("NearLimitWarning", py.get_type::<NearLimitWarning>())?;
    m.add_class::<UncertainResult>()?;
    Ok(())
}
