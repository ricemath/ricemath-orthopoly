I will inspect Python bindings and existing tests for Family behavior.
I will define shared enum behavior, align compiled and ctypes paths, and add targeted parity and stub checks.
I will run only focused Python tests and relevant gate steps because the full gate exceeds the session limit.
Inspected Python enum and pyo3 conversion. Found root exports shared IntEnum but direct compiled module has separate class; stub had non-IntEnum class.
Changed compiled stub base to enum.IntEnum and added user-facing changelog note. Next add regression checks for API and stub drift.
Focused pytest import failed because this checkout lacks built pyo3 extension and C shared library. Maturin/cargo attempts did not yield a runnable wheel in allotted time.
Ruff check, Ruff format check, Python syntax parse, and git diff whitespace check pass. Next: leave implementation/test ready for factory gate runtime verification.
