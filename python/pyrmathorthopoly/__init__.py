# Copyright 2026 Kevin J. Rice
# pyright: reportMissingModuleSource=false
"""Classical orthogonal polynomials: the compiled pyo3 module, else the ctypes layer.

The wheel holds the compiled module ``pyrmathorthopoly._native_pyo3``. A source tree without it
falls back to the ctypes layer over a self-built C library (``RICEMATH_ORTHOPOLY_LIB``).
Both expose the same public names, signatures and error classes.
"""

try:
    from . import _native_pyo3 as _backend
except ImportError:
    from . import _ctypes_api as _backend

from typing import Any

from ._family import Family

BACKEND: str = "pyo3" if _backend.__name__.endswith("_native_pyo3") else "ctypes"
_extra: dict[str, Any] = {}
if BACKEND == "pyo3":
    # The compiled module has no Legendre or Zernike calls yet; use the ctypes ones.
    try:
        from . import _rules, _special

        _extra = (
            _special.FUNCTIONS
            | _rules.RECURRENCE_UNCERTAIN
            | {"Phase": _special.Phase}
            | {"Norm": _special.Norm}
            | {"Order": _special.Order}
        )
    except (ImportError, OSError):
        _extra = {}
_names = sorted(
    {n for n in dir(_backend) if not n.startswith("_") and n != "BACKEND"}
    | {"Family"}
    | set(_extra)
)
_public = (
    {name: getattr(_backend, name) for name in _names if name not in _extra}
    | {"Family": Family}
    | _extra
)
from ._number_forms import _install

_install(_public)
globals().update(_public, __version__=_backend.__version__, __all__=[*_names, "__version__"])
