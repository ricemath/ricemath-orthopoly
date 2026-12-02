# Copyright 2026 Kevin J. Rice
"""Classical orthogonal polynomial evaluation through the native C library."""

from . import _errors, _evaluate
from ._errors import OrthopolyError as OrthopolyError
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

__version__: str = LIB.rm_orthopoly_version().decode()
_errors_public = {cls.__name__: cls for cls in _errors.ERRORS.values()}
globals().update(_errors_public)
globals().update(_evaluate.FUNCTIONS)
max_order = _evaluate.max_order
globals().update(
    __all__=[
        "__version__",
        "max_order",
        "LibraryNotFoundError",
        "OrthopolyError",
        *_errors_public,
        *_evaluate.FUNCTIONS,
    ]
)
