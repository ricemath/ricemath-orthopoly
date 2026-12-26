# Copyright 2026 Kevin J. Rice
"""Classical orthogonal polynomial evaluation through the native C library."""

from . import _errors, _evaluate, _native, _rules, _special, _uncertain

__version__: str = _native.LIB.rm_orthopoly_version().decode()
__all__: list[str]
max_order = _evaluate.max_order
Family = _rules.Family
_public: dict[str, object] = {"OrthopolyError": _errors.OrthopolyError}
_public["LibraryNotFoundError"] = _native.LibraryNotFoundError
_public.update({cls.__name__: cls for cls in _errors.ERRORS.values()})
_public.update(_evaluate.FUNCTIONS)
_public.update(
    NearLimitWarning=_uncertain.NearLimitWarning,
    UncertainResult=_uncertain.UncertainResult,
    RecurrencePropagated=_uncertain.RecurrencePropagated,
)
_public.update(_rules.FUNCTIONS, Family=Family)
_public.update(_special.FUNCTIONS, Phase=_special.Phase, Norm=_special.Norm, Order=_special.Order)
globals().update(_public, __all__=[*_public, "max_order", "__version__"])
