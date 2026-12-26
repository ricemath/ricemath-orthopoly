# Copyright 2026 Kevin J. Rice
"""Associated Legendre functions, spherical harmonics and Zernike polynomials."""

import ctypes as ct
import enum
import inspect
from collections.abc import Callable, Sequence
from typing import cast

from ._errors import check
from ._native import LIB, Detail

Real = type[ct.c_double] | type[ct.c_float]
Arg = float | Sequence[float]


class Phase(enum.IntEnum):
    """Sign convention of the associated Legendre functions."""

    CONDON_SHORTLEY = 0
    OMITTED = 1


class Norm(enum.IntEnum):
    """Normalisation of the Zernike polynomials."""

    UNIT = 0
    ORTHONORMAL = 1


class Order(enum.IntEnum):
    """Order of the single index of the Zernike terms."""

    OSA = 0
    NOLL = 1


# Input tokens: n size_t, z ptrdiff_t, i int32, r real, c sequence of reals (pointer and length).
# Output tokens: r real, n size_t, z ptrdiff_t.
_SHAPES = {
    **{
        f"assoc_legendre_p{norm}{kind}": ("nnri", "r" if kind == "" else "rr")
        for norm in ("", "_orthonormal", "_schmidt")
        for kind in ("", "_with_dtheta")
    },
    "complex_spherical_harmonic": ("nzrri", "rr"),
    "real_spherical_harmonic": ("nzrri", "r"),
    "zernike_radial": ("nzr", "r"),
    "zernike_radial_with_derivative": ("nzr", "rr"),
    "zernike": ("nzrri", "r"),
    "zernike_with_gradient": ("nzrri", "rrr"),
    "zernike_wavefront": ("ciirr", "r"),
    "zernike_wavefront_with_gradient": ("ciirr", "rrr"),
    "zernike_rms": ("cii", "r"),
    "zernike_rms_total": ("cii", "r"),
}


def _params(name: str) -> list[str]:
    """Return the argument names of a function, as in the C header."""
    base = name.removesuffix("_f32")
    if base.startswith("assoc_legendre_p"):
        return ["l", "m", "theta" if "dtheta" in base else "x", "phase"]
    table = {
        "complex_spherical_harmonic": ["l", "m", "theta", "phi", "phase"],
        "real_spherical_harmonic": ["l", "m", "theta", "phi", "phase"],
        "zernike_radial": ["n", "m", "rho"],
        "zernike_radial_with_derivative": ["n", "m", "rho"],
        "zernike": ["n", "m", "rho", "theta", "norm"],
        "zernike_with_gradient": ["n", "m", "x", "y", "norm"],
        "zernike_wavefront": ["coeffs", "order", "norm", "rho", "theta"],
        "zernike_wavefront_with_gradient": ["coeffs", "order", "norm", "x", "y"],
        "zernike_rms": ["coeffs", "order", "norm"],
        "zernike_rms_total": ["coeffs", "order", "norm"],
        "zernike_osa_to_nm": ["j"],
        "zernike_noll_to_nm": ["j"],
        "zernike_nm_to_osa": ["n", "m"],
        "zernike_nm_to_noll": ["n", "m"],
    }
    return table[base]


def _sign(function: Callable, names: list[str]) -> Callable:
    """Give the function the named arguments of the C header."""
    kind = inspect.Parameter.POSITIONAL_OR_KEYWORD
    vars(function)["__signature__"] = inspect.Signature(
        [inspect.Parameter(n, kind) for n in names]
    )
    return function


def _prepare(real: Real, shape: tuple[str, str], name: str) -> Callable:
    native = getattr(LIB, f"rm_orthopoly_{name}")
    ins, outs = shape[0].replace(" ", ""), shape[1]
    kinds = {"n": ct.c_size_t, "z": ct.c_ssize_t, "i": ct.c_int32, "r": real}
    argtypes: list = []
    for code in ins:
        argtypes += [ct.POINTER(real), ct.c_size_t] if code == "c" else [kinds[code]]
    argtypes += [ct.POINTER(kinds[code]) for code in outs] + [ct.POINTER(Detail)]
    native.argtypes = argtypes

    def call(*args: Arg) -> float | tuple[float, ...]:
        if len(args) != len(ins):
            message = f"{name} takes {len(ins)} arguments"
            raise TypeError(message)
        values: list = []
        for code, arg in zip(ins, args, strict=True):
            if code == "c":
                seq = cast("Sequence[float]", arg)
                values += [(real * len(seq))(*seq), len(seq)]
            elif code == "r":
                values.append(real(cast("float", arg)))
            else:
                values.append(kinds[code](int(cast("float", arg))))
        outputs = [kinds[code]() for code in outs]
        detail = Detail()
        native(*values, *(ct.byref(o) for o in outputs), ct.byref(detail))
        check(detail)
        result = tuple(o.value for o in outputs)
        return result[0] if len(result) == 1 else result

    return _sign(call, _params(name))


def _tables(real: Real, norm: str, suffix: str) -> Callable:
    name = f"assoc_legendre_p{norm}_all{suffix}"
    native = getattr(LIB, f"rm_orthopoly_{name}")
    native.argtypes = [
        ct.c_size_t,
        real,
        ct.c_int32,
        ct.POINTER(real),
        ct.c_size_t,
        ct.POINTER(Detail),
    ]

    def table(lmax: int, x: float, phase: int) -> list[float]:
        size = (lmax + 1) * (lmax + 2) // 2
        out, detail = (real * size)(), Detail()
        native(lmax, real(x), phase, out, size, ct.byref(detail))
        check(detail)
        return list(out)

    return _sign(table, ["lmax", "x", "phase"])


def _fit(real: Real, suffix: str) -> Callable:
    native = getattr(LIB, f"rm_orthopoly_zernike_fit{suffix}")
    pointer = ct.POINTER(real)
    native.argtypes = [
        ct.c_int32, ct.c_int32, pointer, pointer, pointer, ct.c_size_t,
        pointer, ct.c_size_t, pointer, ct.c_size_t, ct.POINTER(Detail),
    ]  # fmt: skip

    def fit(*args: Arg) -> list[float]:
        order, norm, xs, ys, values, ncoeffs = args
        if not isinstance(ncoeffs, int):
            message = "ncoeffs must be an int"
            raise TypeError(message)
        seqs = [cast("Sequence[float]", a) for a in (xs, ys, values)]
        points, work_len = len(seqs[2]), (ncoeffs + 1) ** 2
        arrays = [(real * len(s))(*s) for s in seqs]
        coeffs, work, detail = (real * ncoeffs)(), (real * work_len)(), Detail()
        native(
            cast("int", order),
            cast("int", norm),
            *arrays,
            points,
            coeffs,
            ncoeffs,
            work,
            work_len,
            ct.byref(detail),
        )
        check(detail)
        return list(coeffs)

    return _sign(fit, ["order", "norm", "xs", "ys", "values", "ncoeffs"])


FUNCTIONS: dict[str, Callable] = {}
for _suffix, _real in (("", ct.c_double), ("_f32", ct.c_float)):
    for _name, _shape in _SHAPES.items():
        FUNCTIONS[f"{_name}{_suffix}"] = _prepare(_real, _shape, f"{_name}{_suffix}")
    for _norm in ("", "_orthonormal", "_schmidt"):
        FUNCTIONS[f"assoc_legendre_p{_norm}_all{_suffix}"] = _tables(
            _real, _norm, _suffix
        )
    FUNCTIONS[f"zernike_fit{_suffix}"] = _fit(_real, _suffix)
for _name, _shape in {
    "zernike_osa_to_nm": ("n", "nz"),
    "zernike_noll_to_nm": ("n", "nz"),
    "zernike_nm_to_osa": ("nz", "n"),
    "zernike_nm_to_noll": ("nz", "n"),
}.items():
    FUNCTIONS[_name] = _prepare(ct.c_double, _shape, _name)


def zernike_fit_work_len(ncoeffs: int) -> int:
    """Return the length of the work buffer of the fit, (ncoeffs + 1) ** 2."""
    native = ct.CFUNCTYPE(ct.c_size_t, ct.c_size_t)(
        ("rm_orthopoly_zernike_fit_work_len", LIB)
    )
    return native(ncoeffs)


FUNCTIONS["zernike_fit_work_len"] = zernike_fit_work_len
for _function_name, _function in FUNCTIONS.items():
    vars(_function).update(
        __name__=_function_name,
        __qualname__=_function_name,
        __doc__=f"Call {_function_name} of the C library.",
    )
