# Copyright 2026 Kevin J. Rice
"""Classical orthogonal polynomial evaluation through the native C library."""

from . import _errors, _evaluate, _native

__version__: str = _native.LIB.rm_orthopoly_version().decode()
max_order = _evaluate.max_order
_public = {
    "LibraryNotFoundError": _native.LibraryNotFoundError,
    "OrthopolyError": _errors.OrthopolyError,
}
_public.update({cls.__name__: cls for cls in _errors.ERRORS.values()})
_public.update(_evaluate.FUNCTIONS)
globals().update(_public, __all__=[*_public, "max_order", "__version__"])
