# Copyright 2026 Kevin J. Rice
"""Classical orthogonal polynomial evaluation through the native C library."""

from . import _errors, _evaluate, _native, _rules

__version__: str = _native.LIB.rm_orthopoly_version().decode()
max_order = _evaluate.max_order
_public = {"OrthopolyError": _errors.OrthopolyError}
_public["LibraryNotFoundError"] = _native.LibraryNotFoundError
_public.update({cls.__name__: cls for cls in _errors.ERRORS.values()})
_public.update(_evaluate.FUNCTIONS)
_public.update(_rules.FUNCTIONS, Family=_rules.Family)
globals().update(_public, __all__=[*_public, "max_order", "__version__"])
