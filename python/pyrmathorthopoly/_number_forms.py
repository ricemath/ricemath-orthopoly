# Copyright 2027 Kevin J. Rice
"""Shared checked dispatch for generated Python number forms."""

import ctypes as ct
import inspect
import math
import sys
from collections.abc import Callable
from fractions import Fraction
from functools import wraps
from itertools import chain
from typing import Any, SupportsFloat

from ._errors import OrthopolyError, check
from ._native import LIB, Detail
from ._number_catalog import CATALOG


class _Ratio(ct.Structure):
    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


def _is_float32(value: object) -> bool:
    """Recognize numpy's scalar only when numpy is already loaded."""
    module = sys.modules.get("numpy")
    return module is not None and isinstance(value, module.float32)


def _checked_float(value: Fraction | float) -> float:
    """Convert without losing any integer bits."""
    result = float(value)
    integral = isinstance(value, int) or (isinstance(value, Fraction) and value.denominator == 1)
    if integral and (not math.isfinite(result) or int(result) != value):
        message = "integer is not representable exactly as float"
        raise ValueError(message)
    return result


def _single(value: SupportsFloat) -> float:
    """Reject a finite value that overflows the single precision input range."""
    number = _checked_float(value) if isinstance(value, int | Fraction) else float(value)
    result = ct.c_float(number).value
    if math.isfinite(number) and not math.isfinite(result):
        message = "input is above the range of f32"
        raise ValueError(message)
    return result


def _ratio_call(name: str, entry: dict, bound: inspect.BoundArguments, public: dict) -> object:
    """Call the generated scalar C ratio ABI with separate output storage."""
    types = {
        "size_t": ct.c_size_t,
        "ptrdiff_t": ct.c_ssize_t,
        "int32_t": ct.c_int32,
        "double": _Ratio,
        "double *": ct.POINTER(ct.c_double),
        "rm_orthopoly_error *": ct.POINTER(Detail),
    }
    detail, outputs, arguments = Detail(), [], []
    for kind, parameter in entry["params"]:
        if parameter == "detail":
            arguments.append(ct.byref(detail))
        elif kind == "double *":
            out = ct.c_double()
            outputs.append(out)
            arguments.append(ct.byref(out))
        else:
            value = bound.arguments["lam" if parameter == "lambda" else parameter]
            if kind == "double":
                ratio = Fraction(value)
                if not all(-(2**63) <= v < 2**63 for v in (ratio.numerator, ratio.denominator)):
                    message = "ratio components must fit signed 64-bit integers"
                    raise ValueError(message)
                arguments.append(_Ratio(ratio.numerator, ratio.denominator))
            else:
                if not isinstance(value, int):
                    message = "orders and enum values must be integers"
                    raise TypeError(message)
                if types[kind](value).value != value:
                    message = "integer argument is outside the C binding range"
                    raise ValueError(message)
                arguments.append(value)
    prototype = ct.CFUNCTYPE(ct.c_int32, *(types[kind] for kind, _ in entry["params"]))
    native = prototype((f"rm_orthopoly_{name}_ratio", LIB))
    native(*arguments)
    try:
        check(detail)
    except OrthopolyError as error:
        error_type = public.get(type(error).__name__, type(error))
        if error_type is type(error):
            raise
        converted = error_type(str(error))
        vars(converted).update(vars(error))
        raise converted from None
    values = tuple(out.value for out in outputs)
    return values[0] if len(values) == 1 else values


def _mixed(value: object) -> object:
    """Convert exact arguments beside floats, preserving measured objects."""
    return _checked_float(value) if isinstance(value, int | Fraction) else value


def _convert(
    bound: inspect.BoundArguments, reals: list[str], lists: list[str], convert: Callable
) -> None:
    """Convert each real input while retaining the existing call signature."""
    for name in reals:
        bound.arguments[name] = convert(bound.arguments[name])
    for name in lists:
        bound.arguments[name] = [convert(value) for value in bound.arguments[name]]


def _wrap(name: str, original: Callable, public: dict[str, Any], entry: dict) -> Callable:
    """Build one dispatcher without changing its parameter names or defaults."""
    signature = inspect.signature(original)
    explicit = name.endswith("_f32")
    base = name.removesuffix("_f32")
    real_names = ["lam" if n == "lambda" else n for n in entry["reals"]]
    list_names = ["coeffs" if n == "coefficients" else n for n in entry["lists"]]
    real_names = [n for n in real_names if n in signature.parameters]
    list_names = [n for n in list_names if n in signature.parameters]

    @wraps(original)
    def dispatch(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        scalars = [bound.arguments[n] for n in real_names]
        sequences = [bound.arguments[n] for n in list_names]
        values = [*scalars, *chain.from_iterable(sequences)]
        if any(isinstance(v, bool) for v in bound.arguments.values()) or any(
            isinstance(v, bool) for v in values
        ):
            message = "bool is not a numeric input"
            raise TypeError(message)
        if not values:
            return original(*args, **kwargs)
        single = explicit or all(_is_float32(v) for v in values)
        exact = any(isinstance(v, int | Fraction) for v in values)
        if single and all(isinstance(v, int | Fraction | float) or _is_float32(v) for v in values):
            _convert(bound, real_names, list_names, _single)
            target = original if explicit else public.get(base + "_f32")
            if target is None or not entry["f32"]:
                message = f"{base} has no f32 form; see Number types"
                raise TypeError(message)
            return target(*bound.args, **bound.kwargs)
        if exact and all(isinstance(v, int | Fraction) for v in values):
            if not entry["ratio"]:
                message = f"{base} has no ratio form; see Number types"
                raise TypeError(message)
            return _ratio_call(base, entry, bound, public)
        if exact:
            _convert(bound, real_names, list_names, _mixed)
        return original(*bound.args, **bound.kwargs)

    return dispatch


def _install(public: dict[str, Any]) -> None:
    """Install generated dispatch for the present backend's public functions."""
    originals = public.copy()
    for base, entry in CATALOG.items():
        for name in (base, base + "_f32"):
            if name in originals:
                public[name] = _wrap(name, originals[name], originals, entry)
