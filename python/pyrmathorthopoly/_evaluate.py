# Copyright 2026 Kevin J. Rice
"""Evaluation wrappers generated from the ABI family table."""

import ctypes as ct
from collections.abc import Callable
from inspect import Parameter, Signature
from typing import Any

from . import _uncertain
from ._errors import check
from ._native import FAMILIES, LIB, Detail


def max_order() -> int:
    """Return the core's largest supported order."""
    return LIB.rm_orthopoly_max_order()


def _make(name: str, parameters: tuple[str, ...], kind: str, suffix: str) -> Callable:
    real = ct.c_float if suffix else ct.c_double
    names = (*parameters, "x", "length") if kind == "_all" else ("n", *parameters, "x")
    result = list[float] if kind == "_all" else tuple[float, float] if kind else float
    typed = [(p, int if p in {"n", "length"} else float) for p in names]
    signature = Signature(
        [Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=t) for p, t in typed],
        return_annotation=result,
    )
    native = getattr(LIB, f"rm_orthopoly_{name}")

    def evaluate(*args: float, **kwargs: float) -> Any:  # noqa: ANN401
        bound = signature.bind(*args, **kwargs).arguments
        count = bound["length" if kind == "_all" else "n"]
        if not isinstance(count, int) or count < 0 or count > ct.c_size_t(-1).value:
            message = "n and length must be nonnegative integers representable as size_t"
            raise ValueError(message)
        if kind == "_all" and count > max_order() + 1:
            check(Detail(value=count - 1, limit=max_order(), status=2, name=b"n"))
        try:
            inputs = [real(bound[p]) for p in (*parameters, "x")]
        except TypeError:
            if kind == "_all":
                _uncertain.reject_batch(name)
            raw = [bound[p] for p in (*parameters, "x")]
            return _uncertain.propagate(name, kind, real, (count, (*parameters, "x")), raw)
        detail = Detail()
        if kind == "_all":
            out = (real * count)()
            native(*inputs, out, count, ct.byref(detail))
            check(detail)
            return list(out)
        value, derivative = real(), real()
        outputs = [ct.byref(value), ct.byref(derivative)] if kind else [ct.byref(value)]
        native(count, *inputs, *outputs, ct.byref(detail))
        check(detail)
        return (value.value, derivative.value) if kind else value.value

    evaluate.__name__, evaluate.__doc__ = name, f"Evaluate {name} through the C library."
    evaluate.__annotations__ = {p.name: p.annotation for p in signature.parameters.values()}
    evaluate.__annotations__["return"] = result
    evaluate.__dict__["__signature__"] = signature
    return evaluate


FUNCTIONS = {
    f"{family}{kind}{suffix}": _make(f"{family}{kind}{suffix}", params, kind, suffix)
    for family, params in FAMILIES.items()
    for kind in ("", "_with_derivative", "_all")
    for suffix in ("", "_f32")
}
globals().update(FUNCTIONS)
