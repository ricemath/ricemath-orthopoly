# Copyright 2026 Kevin J. Rice
"""C ABI declarations and shared-library discovery."""

import ctypes as ct
import importlib.util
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

    _types = (ct.c_uint64, ct.c_uint64, ct.c_int32, ct.c_char * 20, ct.c_char * 64)
    _fields_ = list(zip(["value", "limit", "status", "name", "reason"], _types, strict=True))


def load() -> ct.CDLL:
    """Load the explicit override, else the bundled library, the repository one, the module file.

    The last step is the compiled pyo3 module, found without importing it: it keeps the C exports.

    A set ``RICEMATH_ORTHOPOLY_LIB`` is the only candidate, so a bad override is never hidden.
    """
    suffix = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
    filename = f"{'' if sys.platform == 'win32' else 'lib'}ricemath_orthopoly_capi{suffix}"
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    default = here.parents[1] / "target" / "release" / filename
    override = os.environ.get("RICEMATH_ORTHOPOLY_LIB")
    spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    module_file = spec.origin if spec is not None and spec.origin else None
    candidates = [override] if override is not None else [str(bundled), str(default)]
    if override is None and module_file is not None:
        candidates.append(module_file)
    errors = []
    for candidate in candidates:
        try:
            return ct.CDLL(candidate)
        except OSError as exc:
            errors.append(f"{candidate}: {exc}")
    message = (
        f"Cannot load RICEMATH_ORTHOPOLY_LIB={override!r}; installed library: {bundled}; "
        f"repository library: {default}; module file: {module_file} ({'; '.join(errors)})"
    )
    raise LibraryNotFoundError(message)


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
_TOKENS = {"i": ct.c_int32, "n": ct.c_size_t, "q": ct.POINTER(ct.c_int32), "d": ct.POINTER(Detail)}
RULES = {
    "family_check": "irrd",
    "family_support": "irrpp",
    "family_is_symmetric": "irrq",
    "recurrence_coefficients": "irrnppd",
    "recurrence_table": "irrppnd",
    "chebyshev_series": "pnrpd",
    "legendre_series": "pnrpd",
    "gauss_legendre": "ppnd",
    "gauss_chebyshev_t": "ppnd",
    "gauss_chebyshev_u": "ppnd",
    "gauss_lobatto_legendre": "ppnd",
    "gauss_radau_legendre": "ppnd",
    "gauss_hermite": "pppnd",
    "gauss_hermite_e": "pppnd",
    "gauss_laguerre": "pppnd",
    "gauss_gen_laguerre": "rpppnd",
    "gauss_gegenbauer": "rpppnd",
    "gauss_jacobi": "rrpppnd",
    "gauss_from_recurrence": "pppppnd",
    "stieltjes": "ppnppnpd",
    "lanczos": "ppnppnpd",
}
for _name, _shape in RULES.items():
    for _suffix, _real in (("", ct.c_double), ("_f32", ct.c_float)):
        _function = getattr(LIB, f"rm_orthopoly_{_name}{_suffix}")
        _kinds = {**_TOKENS, "r": _real, "p": ct.POINTER(_real)}
        _function.argtypes = [_kinds[_token] for _token in _shape]
        _function.restype = ct.c_int32
