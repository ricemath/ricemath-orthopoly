# Copyright 2026 Kevin J. Rice
"""Classical orthogonal polynomial evaluation through the native C library."""

from . import _errors, _evaluate
from ._native import LIB, LibraryNotFoundError

__version__: str = LIB.rm_orthopoly_version().decode()
_errors_public = [
    "OrthopolyError",
    "InvalidInputError",
    "OrderTooLargeError",
    "LengthMismatchError",
    "EmptySliceError",
    "NoConvergenceError",
    "UnknownFamilyError",
]
globals().update({name: getattr(_errors, name) for name in _errors_public})
globals().update(_evaluate.FUNCTIONS)
max_order = _evaluate.max_order
_function_names = list(_evaluate.FUNCTIONS)
__all__ = ["LibraryNotFoundError", "__version__", "max_order"]
__all__ += _errors_public
__all__ += _function_names
