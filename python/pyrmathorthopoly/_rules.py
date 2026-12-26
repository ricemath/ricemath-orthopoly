# Copyright 2026 Kevin J. Rice
"""Family helpers, recurrences, series, Gauss rules and discrete measures."""

import ctypes as ct
import dataclasses
from collections.abc import Callable, Sequence
from inspect import Signature, signature

from . import _uncertain
from ._errors import ERRORS, OrthopolyError
from ._family import Family
from ._native import LIB, RULES, Detail

Pair = tuple[float, float]
Lists = tuple[list[float], list[float]]
UNKNOWN_FAMILY = 9


@dataclasses.dataclass(frozen=True)
class Kit:
    """Real type and native function of one binding."""

    real: type
    native: Callable


def _fail(status: int, detail: Detail, family: int = 0) -> None:
    """Raise the part 1 error class for a nonzero status."""
    if not status:
        return
    detail.status = status
    if status == UNKNOWN_FAMILY:
        detail.value, detail.name = family % 2**64, detail.name or b"family"
    raise ERRORS.get(status, OrthopolyError)(detail, family)


def _count(value: int, *, limit: bool = False) -> int:
    """Check a size_t argument before any C call."""
    if not isinstance(value, int) or value < 0 or value > ct.c_size_t(-1).value:
        message = "counts must be nonnegative integers representable as size_t"
        raise ValueError(message)
    if limit and value > LIB.rm_orthopoly_max_order() + 1:
        _fail(2, Detail(value=value - 1, limit=LIB.rm_orthopoly_max_order(), name=b"n"))
    return value


def _same(first: Sequence[float], second: Sequence[float], name: bytes) -> int:
    if len(first) != len(second):
        _fail(3, Detail(value=len(second), limit=len(first), name=name))
    return len(first)


def family_check(
    kit: Kit,
    family: Family | int,
    a: float = 0.0,
    b: float = 0.0,
) -> None:
    """Check family parameters."""
    detail = Detail()
    _fail(kit.native(int(family), kit.real(a), kit.real(b), ct.byref(detail)), detail, int(family))


def family_support(
    kit: Kit,
    family: Family | int,
    a: float = 0.0,
    b: float = 0.0,
) -> Pair:
    """Return the support endpoints."""
    low, high = kit.real(), kit.real()
    _fail(
        kit.native(int(family), kit.real(a), kit.real(b), ct.byref(low), ct.byref(high)),
        Detail(),
        int(family),
    )
    return low.value, high.value


def family_is_symmetric(
    kit: Kit,
    family: Family | int,
    a: float = 0.0,
    b: float = 0.0,
) -> bool:
    """Return whether the weight is symmetric."""
    out = ct.c_int32()
    _fail(kit.native(int(family), kit.real(a), kit.real(b), ct.byref(out)), Detail(), int(family))
    return bool(out.value)


def recurrence_coefficients(
    kit: Kit,
    family: Family | int,
    k: int,
    a: float = 0.0,
    b: float = 0.0,
) -> Pair:
    """Return the monic recurrence pair at k."""
    alpha, beta, detail = kit.real(), kit.real(), Detail()
    args = (
        int(family),
        kit.real(a),
        kit.real(b),
        _count(k),
        ct.byref(alpha),
        ct.byref(beta),
        ct.byref(detail),
    )
    _fail(kit.native(*args), detail, int(family))
    return alpha.value, beta.value


def recurrence_table(
    kit: Kit,
    family: Family | int,
    length: int,
    a: float = 0.0,
    b: float = 0.0,
) -> Lists:
    """Return the monic recurrence pairs for orders below length."""
    alpha, beta, detail = (kit.real * _count(length, limit=True))(), (kit.real * length)(), Detail()
    args = (int(family), kit.real(a), kit.real(b), alpha, beta, length, ct.byref(detail))
    _fail(kit.native(*args), detail, int(family))
    return list(alpha), list(beta)


def _series(kit: Kit, coeffs: Sequence[float], x: float) -> float:
    out, detail = kit.real(), Detail()
    _fail(
        kit.native(
            (kit.real * len(coeffs))(*coeffs),
            len(coeffs),
            kit.real(x),
            ct.byref(out),
            ct.byref(detail),
        ),
        detail,
    )
    return out.value


def chebyshev_series(kit: Kit, coeffs: Sequence[float], x: float) -> float:
    """Sum a Chebyshev T series."""
    return _series(kit, coeffs, x)


def legendre_series(kit: Kit, coeffs: Sequence[float], x: float) -> float:
    """Sum a Legendre P series."""
    return _series(kit, coeffs, x)


def _rule(kit: Kit, n: int, args: tuple[float, ...], *, work: bool) -> Lists:
    nodes, weights, scratch, detail = (
        (kit.real * _count(n, limit=True))(),
        (kit.real * n)(),
        (kit.real * n)(),
        Detail(),
    )
    arrays = (nodes, weights, scratch) if work else (nodes, weights)
    _fail(kit.native(*map(kit.real, args), *arrays, n, ct.byref(detail)), detail)
    return list(nodes), list(weights)


def plain_rule(kit: Kit, n: int) -> Lists:
    """Return nodes and weights of a rule without work storage."""
    return _rule(kit, n, (), work=False)


def worked_rule(kit: Kit, n: int) -> Lists:
    """Return nodes and weights of a rule that needs work storage."""
    return _rule(kit, n, (), work=True)


def gauss_gen_laguerre(kit: Kit, alpha: float, n: int) -> Lists:
    """Return the generalized Gauss-Laguerre rule."""
    return _rule(kit, n, (alpha,), work=True)


def gauss_gegenbauer(kit: Kit, lam: float, n: int) -> Lists:
    """Return the Gauss-Gegenbauer rule."""
    return _rule(kit, n, (lam,), work=True)


def gauss_jacobi(kit: Kit, alpha: float, beta: float, n: int) -> Lists:
    """Return the Gauss-Jacobi rule."""
    return _rule(kit, n, (alpha, beta), work=True)


def gauss_from_recurrence(
    kit: Kit,
    alpha: Sequence[float],
    beta: Sequence[float],
) -> Lists:
    """Return the Gauss rule of a recurrence."""
    n, detail = _same(alpha, beta, b"beta"), Detail()
    nodes, weights, scratch = (kit.real * n)(), (kit.real * n)(), (kit.real * n)()
    args = (
        (kit.real * n)(*alpha),
        (kit.real * n)(*beta),
        nodes,
        weights,
        scratch,
        n,
        ct.byref(detail),
    )
    _fail(kit.native(*args), detail)
    return list(nodes), list(weights)


def _discrete(
    kit: Kit,
    nodes: Sequence[float],
    weights: Sequence[float],
    m: int,
) -> Lists:
    n, detail = _same(nodes, weights, b"weights"), Detail()
    if _count(m) > n:
        _fail(3, Detail(value=m, limit=n, name=b"m"))
    alpha, beta, scratch = (kit.real * m)(), (kit.real * m)(), (kit.real * (2 * n))()
    args = (
        (kit.real * n)(*nodes),
        (kit.real * n)(*weights),
        n,
        alpha,
        beta,
        m,
        scratch,
        ct.byref(detail),
    )
    _fail(kit.native(*args), detail)
    return list(alpha), list(beta)


def stieltjes(
    kit: Kit,
    nodes: Sequence[float],
    weights: Sequence[float],
    m: int,
) -> Lists:
    """Return Stieltjes monic pairs of a discrete measure."""
    return _discrete(kit, nodes, weights, m)


def lanczos(
    kit: Kit,
    nodes: Sequence[float],
    weights: Sequence[float],
    m: int,
) -> Lists:
    """Return Lanczos monic pairs of a discrete measure."""
    return _discrete(kit, nodes, weights, m)


def _bind(name: str, run: Callable, suffix: str) -> Callable:
    real = ct.c_float if suffix else ct.c_double
    kit = Kit(real, getattr(LIB, f"rm_orthopoly_{name}{suffix}"))
    parameters = list(signature(run).parameters.values())[1:]
    sig = Signature(parameters, return_annotation=signature(run).return_annotation)

    def call(*args: object, **kwargs: object) -> object:
        bound = sig.bind(*args, **kwargs)
        bound.apply_defaults()
        return run(kit, *bound.args, **bound.kwargs)

    call.__name__, call.__doc__ = f"{name}{suffix}", run.__doc__
    call.__dict__["__signature__"] = sig
    call.__annotations__ = {p.name: p.annotation for p in parameters}
    call.__annotations__["return"] = sig.return_annotation
    return call


_RUNNERS = {name: globals().get(name, plain_rule) for name in RULES}
_RUNNERS |= {
    "gauss_hermite": worked_rule,
    "gauss_hermite_e": worked_rule,
    "gauss_laguerre": worked_rule,
}
FUNCTIONS = {
    f"{name}{suffix}": _bind(name, run, suffix)
    for name, run in _RUNNERS.items()
    for suffix in ("", "_f32")
}


def _recurrence_u(real: type, suffix: str) -> Callable:
    def recurrence_coefficients_u(
        family: Family | int, k: int, a: object = 0.0, b: object = 0.0
    ) -> tuple[object | None, object | None]:
        """Return alpha_k and beta_k as measured results; a and b may be measured objects."""
        return _uncertain.recurrence_measured(real, int(family), k, (a, b))

    def recurrence_coefficients_propagate(
        family: Family | int, k: int, a: object = 0.0, b: object = 0.0
    ) -> tuple[_uncertain.RecurrencePropagated | None, _uncertain.RecurrencePropagated | None]:
        """Return alpha_k and beta_k with std_dev and gradient over the parameters (a, b)."""
        alpha, beta, _ = _uncertain.recurrence_propagate(real, int(family), k, (a, b))
        return alpha, beta

    recurrence_coefficients_u.__name__ = f"recurrence_coefficients_u{suffix}"
    recurrence_coefficients_propagate.__name__ = f"recurrence_coefficients_propagate{suffix}"
    return recurrence_coefficients_u, recurrence_coefficients_propagate  # type: ignore[return-value]


for _real, _suffix in ((ct.c_double, ""), (ct.c_float, "_f32")):
    _u, _prop = _recurrence_u(_real, _suffix)
    FUNCTIONS[_u.__name__] = _u
    FUNCTIONS[_prop.__name__] = _prop
RECURRENCE_UNCERTAIN = {
    n: f
    for n, f in FUNCTIONS.items()
    if n.startswith("recurrence_coefficients_") and (n[23:].startswith(("_u", "_propagate")))
}
globals().update(FUNCTIONS)
