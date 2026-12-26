# Copyright 2026 Kevin J. Rice
"""Measured scalar inputs: objects with numeric ``nominal`` and ``std_dev`` attributes.

Reached only after the plain number conversion fails, so plain calls never come here. An object may
also offer ``covariance(other) -> float``; the correlation matrix is then passed to C.
No third-party package is imported.
"""

import ctypes as ct
import warnings
from collections.abc import Iterator
from numbers import Real

from ._errors import check
from ._native import LIB, Detail

UNKNOWN_FAMILY = 9


class NearLimitWarning(UserWarning):
    """An input interval of two standard deviations reaches a limit or a corner."""


class UncertainResult:
    """Value and derivative of a measured call; an unavailable field is None with a reason."""

    def __init__(self, value: object, derivative: object, unavailable: dict[str, str]) -> None:
        """Keep the fields; ``unavailable`` maps a field name to a printable reason."""
        self.value, self.derivative, self.unavailable = value, derivative, unavailable

    def __iter__(self) -> Iterator[object]:
        """Unpack like the plain ``(value, derivative)`` pair."""
        return iter((self.value, self.derivative))

    def __repr__(self) -> str:
        """Print the fields and the reasons."""
        return (
            f"UncertainResult(value={self.value!r}, derivative={self.derivative!r}, "
            f"unavailable={self.unavailable!r})"
        )


def _is_number(item: object) -> bool:
    return isinstance(item, Real) and not isinstance(item, bool)


def _measured(arg: object) -> tuple[float, float, object | None]:
    """Return nominal, std_dev and the object (None for a plain number)."""
    if _is_number(arg):
        return float(arg), 0.0, None  # type: ignore[arg-type]
    nominal, std = getattr(arg, "nominal", None), getattr(arg, "std_dev", None)
    if not (_is_number(nominal) and _is_number(std)):
        message = f"expected a number or an object with numeric nominal and std_dev, got {arg!r}"
        raise TypeError(message)
    return float(nominal), float(std), arg  # type: ignore[arg-type]


def _correlation(objs: list[object | None], stds: list[float]) -> list[float] | None:
    size = len(objs)
    if not any(callable(getattr(o, "covariance", None)) for o in objs):
        return None
    matrix = [0.0] * (size * size)
    for i in range(size):
        matrix[i * size + i] = 1.0
        for j in range(i):
            a, b = objs[i], objs[j]
            if a is None or b is None or 0.0 in (stds[i], stds[j]):
                continue
            if a is b:
                value = 1.0
            else:
                cov = getattr(a, "covariance", None)
                cov = cov(b) if callable(cov) else b.covariance(a)  # type: ignore[attr-defined]
                value = float(cov) / (stds[i] * stds[j])
            matrix[i * size + j] = matrix[j * size + i] = value
    return matrix


def propagate(
    name: str,
    kind: str,
    real: type,
    call: tuple[int, tuple[str, ...]],
    args: list[object],
) -> object:
    """Call the C ``_propagate`` function; ``call`` is the order and the input names."""
    count, names = call
    suffix = "_f32" if real == ct.c_float else ""
    base = name.removesuffix(suffix)
    native = getattr(LIB, f"rm_orthopoly_{base}_propagate{suffix}")
    triples = [_measured(a) for a in args]
    size, outs = len(triples), 2 if kind else 1
    value = (real * size)(*[t[0] for t in triples])
    std = (real * size)(*[t[1] for t in triples])
    corr = _correlation([t[2] for t in triples], [t[1] for t in triples])
    corr_c = (real * (size * size))(*corr) if corr is not None else None
    out_v, out_s = (real * outs)(), (real * outs)()
    out_note, out_g = (ct.c_uint32 * outs)(), (real * (outs * size))()
    detail = Detail()
    native.argtypes = [
        ct.c_size_t, *[ct.POINTER(real)] * 3, *[ct.POINTER(real)] * 2, ct.POINTER(ct.c_uint32),
        ct.POINTER(real), ct.POINTER(Detail),
    ]  # fmt: skip
    native.restype = ct.c_int32
    native(count, value, std, corr_c, out_v, out_s, out_note, out_g, ct.byref(detail))
    if detail.status == 12:
        detail.name = b"derivative" if outs == 2 else b"value"
    check(detail)
    fields = ("value", "derivative")[:outs]
    results: list[object] = []
    unavailable: dict[str, str] = {}
    for k, field in enumerate(fields):
        note = out_note[k]
        if note & 0xFF == 2:
            unavailable[field] = LIB.rm_orthopoly_note_text(note).decode()
            results.append(None)
            continue
        if note & 0xFF == 1:
            index = (note >> 8) - 1
            text = f"{name}: input {names[index]} is within 2 standard deviations of its limit"
            warnings.warn(text, NearLimitWarning, stacklevel=3)
        total: object = out_v[k]
        for i, (_, _, obj) in enumerate(triples):
            if obj is not None:
                total = total + out_g[k * size + i] * (obj - obj.nominal)  # type: ignore[attr-defined]
        results.append(total)
    if not outs - 1:
        return results[0]
    return UncertainResult(results[0], results[1], unavailable)


def reject_batch(name: str) -> None:
    """Raise the TypeError for a measured element in a batch call."""
    message = f"{name}: a measured input is not supported in a batch call; use plain numbers"
    raise TypeError(message)


class RecurrencePropagated:
    """One monic recurrence coefficient with its std_dev and gradient over the parameters (a, b)."""

    def __init__(
        self, value: float, std_dev: float, gradient: tuple[float, float], note: int
    ) -> None:
        """Keep the fields; a NaN value means the coefficient is unavailable."""
        self.value, self.std_dev, self.gradient, self.note = value, std_dev, gradient, note

    def __repr__(self) -> str:
        """Print the fields."""
        return (
            f"RecurrencePropagated(value={self.value!r}, std_dev={self.std_dev!r}, "
            f"gradient={self.gradient!r})"
        )


def recurrence_propagate(
    real: type,
    family: int,
    k: int,
    params: tuple[object, object],
    *,
    name: str = "recurrence_coefficients_propagate",
) -> tuple[RecurrencePropagated | None, RecurrencePropagated | None, list[object | None]]:
    """Call the C recurrence propagate function; return alpha, beta and the measured objects."""
    if not isinstance(k, int) or k < 0 or k > ct.c_size_t(-1).value:
        message = "counts must be nonnegative integers representable as size_t"
        raise ValueError(message)
    suffix = "_f32" if real == ct.c_float else ""
    native = getattr(LIB, f"rm_orthopoly_recurrence_coefficients_propagate{suffix}")
    triples = [_measured(a) for a in params]
    value = (real * 2)(*[t[0] for t in triples])
    std = (real * 2)(*[t[1] for t in triples])
    corr = _correlation([t[2] for t in triples], [t[1] for t in triples])
    corr_c = (real * 4)(*corr) if corr is not None else None
    out_v, out_s, out_g = (real * 2)(), (real * 2)(), (real * 4)()
    out_note = (ct.c_uint32 * 2)()
    detail = Detail()
    native.argtypes = [
        ct.c_int32, ct.c_size_t, *[ct.POINTER(real)] * 3, *[ct.POINTER(real)] * 2,
        ct.POINTER(ct.c_uint32), ct.POINTER(real), ct.POINTER(Detail),
    ]  # fmt: skip
    native.restype = ct.c_int32
    status = native(
        int(family), k, value, std, corr_c, out_v, out_s, out_note, out_g, ct.byref(detail)
    )
    detail.status = status
    if status == UNKNOWN_FAMILY:
        detail.value, detail.name = int(family) % 2**64, detail.name or b"family"
    check(detail)
    results: list[RecurrencePropagated | None] = []
    for j in range(2):
        note = out_note[j]
        if note & 0xFF == 2:
            results.append(None)
            continue
        if note & 0xFF == 1:
            which = ("a", "b")[(note >> 8) - 1]
            text = f"{name}: input {which} is within 2 standard deviations of its limit"
            warnings.warn(text, NearLimitWarning, stacklevel=3)
        results.append(
            RecurrencePropagated(out_v[j], out_s[j], (out_g[2 * j], out_g[2 * j + 1]), note)
        )
    return results[0], results[1], [t[2] for t in triples]


def recurrence_measured(
    real: type, family: int, k: int, params: tuple[object, object]
) -> tuple[object | None, object | None]:
    """Return alpha_k and beta_k as measured objects (nominal + gradient * delta)."""
    alpha, beta, objs = recurrence_propagate(
        real, family, k, params, name="recurrence_coefficients_u"
    )
    out: list[object | None] = []
    for item in (alpha, beta):
        if item is None:
            out.append(None)
            continue
        total: object = item.value
        for i, obj in enumerate(objs):
            if obj is not None:
                total = total + item.gradient[i] * (obj - obj.nominal)  # type: ignore[attr-defined]
        out.append(total)
    return out[0], out[1]
