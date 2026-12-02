# Copyright 2026 Kevin J. Rice
"""C ABI declarations and shared-library discovery."""

import ctypes as ct
import os
import sys
from pathlib import Path

FAMILIES = dict.fromkeys(
    ("legendre_p", "chebyshev_t", "chebyshev_u", "hermite_h", "hermite_he", "laguerre_l"),
    (),
) | {"gen_laguerre_l": ("alpha",), "gegenbauer_c": ("lam",), "jacobi_p": ("alpha", "beta")}


class LibraryNotFoundError(OSError):
    """The configured or repository library could not be loaded."""


class Detail(ct.Structure):
    """Mirror of rm_orthopoly_error, including native alignment."""

    _fields_ = list(
        zip(
            ("value", "limit", "status", "name", "reason"),
            (ct.c_uint64, ct.c_uint64, ct.c_int32, ct.c_char * 20, ct.c_char * 64),
            strict=True,
        )
    )


def load() -> ct.CDLL:
    """Load the explicit override, or the platform's repository release library."""
    filename = {
        "darwin": "libricemath_orthopoly_capi.dylib",
        "win32": "ricemath_orthopoly_capi.dll",
    }.get(sys.platform, "libricemath_orthopoly_capi.so")
    default = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    override = os.environ.get("RICEMATH_ORTHOPOLY_LIB")
    try:
        return ct.CDLL(override if override is not None else str(default))
    except OSError as exc:
        message = f"Cannot load RICEMATH_ORTHOPOLY_LIB={override!r}; repository library: {default}"
        raise LibraryNotFoundError(message) from exc


LIB = load()
for _family, _parameters in FAMILIES.items():
    for _suffix, _real in (("", ct.c_double), ("_f32", ct.c_float)):
        for _kind in ("", "_with_derivative", "_all"):
            _function = getattr(LIB, f"rm_orthopoly_{_family}{_kind}{_suffix}")
            _inputs = [_real] * (len(_parameters) + 1)
            _outputs = [ct.POINTER(_real)] * (2 if _kind == "_with_derivative" else 1)
            _function.argtypes = (
                _inputs + _outputs + [ct.c_size_t]
                if _kind == "_all"
                else [ct.c_size_t, *_inputs, *_outputs]
            ) + [ct.POINTER(Detail)]
            _function.restype = ct.c_int32
for _name, _args, _result in (
    ("status_name", [ct.c_int32], ct.c_char_p),
    ("version", [], ct.c_char_p),
    ("max_order", [], ct.c_size_t),
):
    _function = getattr(LIB, f"rm_orthopoly_{_name}")
    _function.argtypes, _function.restype = _args, _result
