#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Rust-core bit patterns and error contracts of the rule, series and recurrence bindings."""

import math
import re
import struct
from pathlib import Path
from unittest import TestCase

import pytest
import ricemath_orthopoly as op

equal = TestCase().assertEqual
F = op.Family
# Rust-core output of one run (precision, function, hex bits of the flattened result).
# These are copied from that run; the calls below repeat its inputs.
ROWS = (
    """
f64 family_support 0 7ff0000000000000
f64 family_is_symmetric 1
f64 recurrence_coefficients bf6a01a01a01a01a 3fd0228a13e28ca2
f64 recurrence_table 0 0
  0 0 3ff5555555555555 3fc999999999999a
  3fcd41d41d41d41d 3fce79e79e79e79e
f64 chebyshev_series 3ff2000000000000
f64 legendre_series 3ff3800000000000
f64 gauss_legendre bfeb8e6dbcf63985 bfd5c23fd9dd3dfd
  3fd5c23fd9dd3dfd 3feb8e6dbcf63985 3fd64340f7e7b670 3fe4de5f840c24c8
  3fe4de5f840c24c8 3fd64340f7e7b670
f64 gauss_chebyshev_t bfed906bcf328d46 bfd87de2a6aea964
  3fd87de2a6aea964 3fed906bcf328d46 3fe921fb54442d18 3fe921fb54442d18
  3fe921fb54442d18 3fe921fb54442d18
f64 gauss_chebyshev_u bfe9e3779b97f4a8 bfd3c6ef372fe950
  3fd3c6ef372fe950 3fe9e3779b97f4a8 3fcbc93c3b6775ab 3fe22fac456a4fad
  3fe22fac456a4fad 3fcbc93c3b6775ab
f64 gauss_lobatto_legendre bff0000000000000 bfdc9f25c5bfedd9
  3fdc9f25c5bfedd9 3ff0000000000000 3fc5555555555555 3feaaaaaaaaaaaac
  3feaaaaaaaaaaaac 3fc5555555555555
f64 gauss_radau_legendre bff0000000000000 bfe269033b297591
  3fc72d2df86e6edb 3fea54932ac4b547 3fc0000000000000 3fe50bc90bf28ab6
  3fe8d8296b4cf128 3fdc381b1181087c
f64 gauss_hermite bffa692f8fc3f25f bfe0c9e9cffc872c
  3fe0c9e9cffc872c 3ffa692f8fc3f25f 3fb4d0eb00fdaebf 3fe9c1db31953992
  3fe9c1db31953992 3fb4d0eb00fdaebf
f64 gauss_hermite_e c002ace15c98aa9f bfe7be2ad58cb0fe
  3fe7be2ad58cb0fe 4002ace15c98aa9f 3fbd703a63d0c51b 3ff2368f79b91ab3
  3ff2368f79b91ab3 3fbd703a63d0c51b
f64 gauss_laguerre 3fd4a49f10943395 3ffbeea33141aa2d
  4012257fca86958f 4022ca46bc0fde56 3fe34d09d6130e3b 3fd6dff2a6bff6b2
  3fa3e91dae904687 3f41abee8fc80701
f64 gauss_gen_laguerre 3fe0c0b9c24635ab 400140d1111998cb
  40148caf5226d3a0 40245d687681cca2 3fdcfe1865d15adf 3fd86c698ae25b2b
  3faa01c0e07875d4 3f4a6e2d4e341efe
f64 gauss_gegenbauer bfe87b554d7d0c2e bfd2413bb0c4a9ab
  3fd2413bb0c4a9ab 3fe87b554d7d0c2f 3fc416ef4adab23d 3fe04f99829ea8c7
  3fe04f99829ea8c7 3fc416ef4adab237
f64 gauss_jacobi bfeaefbefd56c9ba bfd686de3f228851
  3fd1e566d94ab0bb 3fe998402c9a7b02 3fd2da5805b2e08d 3fe413e0866de88c
  3fe1d885f1a9de57 3fc9a0ece0cfce99
f64 gauss_from_recurrence bfe420bda9a52c87 bfba70825f8021cb
  3fdd6a6a6565b1ca 3ff35ccc61712bee 3fc55921cbd39dbd 3fc7c9dc03affe46
  3fcb2bc06ab3e2b9 3fdbd8a0e2e4409f
f64 stieltjes 3ff5fffffffffffe 3ff399999999999e
  3ff3bbbbbbbbbbb7 4000000000000000 3fcdfffffffffffe 3fceb851eb851eba
f64 lanczos 3ff6000000000002 3ff399999999999b
  3ff3bbbbbbbbbbbc 4000000000000000 3fcdfffffffffffb 3fceb851eb851eb6
f32 family_support 0 7f800000
f32 family_is_symmetric 1
f32 recurrence_coefficients bb500d01 3e811451
f32 recurrence_table 0 0
  0 0 3faaaaaa 3e4ccccd
  3e6a0ea1 3e73cf3d
f32 chebyshev_series 3f900000
f32 legendre_series 3f9c0000
f32 gauss_legendre bf5c736e beae11ff
  3eae11ff 3f5c736e 3eb21a0c 3f26f2fb
  3f26f2fb 3eb21a0c
f32 gauss_chebyshev_t bf6c835e bec3ef15
  3ec3ef15 3f6c835e 3f490fdb 3f490fdb
  3f490fdb 3f490fdb
f32 gauss_chebyshev_u bf4f1bbd be9e3779
  3e9e3779 3f4f1bbd 3e5e49e2 3f117d63
  3f117d63 3e5e49e2
f32 gauss_lobatto_legendre bf800000 bee4f92e
  3ee4f92e 3f800000 3e2aaaab 3f555556
  3f555556 3e2aaaab
f32 gauss_radau_legendre bf800000 bf13481a
  3e396970 3f52a499 3e000000 3f285e48
  3f46c14d 3ee1c0ea
f32 gauss_hermite bfd3497d bf064f4f
  3f064f4e 3fd3497d 3da68757 3f4e0ed9
  3f4e0edb 3da68757
f32 gauss_hermite_e c015670b bf3df156
  3f3df156 4015670b 3deb81d1 3f91b47b
  3f91b47b 3deb81d1
f32 gauss_laguerre 3ea524f9 3fdf751a
  40912bfe 41165236 3f1a684e 3eb6ff95
  3d1f48ef 3a0d5f73
f32 gauss_gen_laguerre 3f0605ce 400a0688
  40a4657b 4122eb44 3ee7f0c6 3ec3634e
  3d500e07 3a53716a
f32 gauss_gegenbauer bf43daab be9209dd
  3e9209dd 3f43daab 3e20b778 3f027ccc
  3f027ccc 3e20b778
f32 gauss_jacobi bf577df7 beb436f2
  3e8f2b37 3f4cc202 3e96d2be 3f209f03
  3f0ec42f 3e4d075e
f32 gauss_from_recurrence bf2105ed bdd38413
  3eeb5353 3f9ae663 3e2ac910 3e3e4ee1
  3e595e04 3edec505
f32 stieltjes 3fafffff 3f9cccce
  3f9ddddc 40000000 3e700000 3e75c290
f32 lanczos 3fb00000 3f9ccccd
  3f9dddde 40000000 3e700001 3e75c298
""".replace("\n  ", " ")
    .strip()
    .splitlines()
)
EXPECTED = {(r.split()[0], r.split()[1]): r.split()[2:] for r in ROWS}
NODES, WEIGHTS = [0.5, 1.0, 1.5, 2.0], [0.25, 0.5, 0.75, 0.5]
CALLS = {
    "family_check": (F.JACOBI, 0.5, 0.25),
    "family_support": (F.LAGUERRE, 0.5),
    "family_is_symmetric": (F.GEGENBAUER, 1.5),
    "recurrence_coefficients": (F.JACOBI, 3, 0.5, 0.25),
    "recurrence_table": (F.GEGENBAUER, 4, 1.5),
    "chebyshev_series": ([1.0, 0.5, 0.25], 0.5),
    "legendre_series": ([1.0, 0.5, 0.25], 0.5),
    "gauss_legendre": (4,),
    "gauss_chebyshev_t": (4,),
    "gauss_chebyshev_u": (4,),
    "gauss_lobatto_legendre": (4,),
    "gauss_radau_legendre": (4,),
    "gauss_hermite": (4,),
    "gauss_hermite_e": (4,),
    "gauss_laguerre": (4,),
    "gauss_gen_laguerre": (0.5, 4),
    "gauss_gegenbauer": (1.5, 4),
    "gauss_jacobi": (0.5, 0.25, 4),
    "gauss_from_recurrence": ([0.5, 0.25, 0.125, 0.0625], [1.0, 0.5, 0.25, 0.125]),
    "stieltjes": (NODES, WEIGHTS, 3),
    "lanczos": (NODES, WEIGHTS, 3),
}


def flat(result: object) -> list[float]:
    """Flatten a result into one list of floats."""
    if isinstance(result, bool):
        return [int(result)]
    if isinstance(result, float):
        return [result]
    return [v for part in result for v in (part if isinstance(part, list) else [part])]


@pytest.mark.parametrize("precision", ["f64", "f32"])
@pytest.mark.parametrize("name", CALLS)
def test_core_bits(name: str, precision: str) -> None:
    """Given a Rust-core call, when run through the package, then every bit agrees."""
    function = getattr(op, name + ("_f32" if precision == "f32" else ""))
    result = function(*CALLS[name])
    if name == "family_check":
        equal(result, None)
        return
    packed, code = ("<d", "Q") if precision == "f64" else ("<f", "I")
    if name == "family_is_symmetric":
        equal(result, second=True)
        return
    bits = []
    for value in flat(result):
        raw = struct.pack(packed, value)
        equal(struct.unpack(packed, raw)[0], value)
        bits.append(format(struct.unpack("<" + code, raw)[0], "x"))
    equal(bits, EXPECTED[precision, name])


def test_documented_example() -> None:
    """Given the C example, when run through the package, then the text equals the document."""
    text = (Path(__file__).resolve().parents[2] / "docs" / "c-api.md").read_text()
    block = text.split("<!-- expected output of capi/examples/example.c -->")[1].split("```")[1]
    lines = block.splitlines()
    nodes, weights = op.gauss_legendre(3)
    got = [
        f"Legendre: node = {x:.15g}, weight = {w:.15g}" for x, w in zip(nodes, weights, strict=True)
    ]
    nodes, weights = op.gauss_hermite(5)
    integral = sum(w * x**4 for x, w in zip(nodes, weights, strict=True))
    got.append(f"Integral x^4 exp(-x^2) = {integral:.15g}")
    alpha, beta = op.recurrence_coefficients(F.LAGUERRE, 2, 0.5)
    got.append(f"Laguerre: alpha_2 = {alpha:.15g}, beta_2 = {beta:.15g}")
    for line in got:
        equal(line in lines, second=True, msg=line)


def test_family_helpers() -> None:
    """Given family codes, when asked, then support and symmetry follow the table."""
    equal(op.family_support(F.HERMITE_H), (-math.inf, math.inf))
    equal(op.family_is_symmetric(F.JACOBI, 2.0, 2.0), second=True)
    equal(op.family_is_symmetric(F.LAGUERRE, 0.5), second=False)
    equal(op.family_support(int(F.LEGENDRE)), (-1.0, 1.0))


ERRORS = [
    (op.family_check, (99,), op.UnknownFamilyError, "family"),
    (op.gauss_legendre, (0,), op.EmptySliceError, "nodes"),
    (op.chebyshev_series, ([], 0.5), op.EmptySliceError, "coeffs"),
    (op.legendre_series, ([math.nan], 0.5), op.InvalidInputError, "coeffs"),
    (op.gauss_lobatto_legendre, (1,), op.InvalidInputError, "nodes"),
    (op.stieltjes, ([1.0], [1.0], 0), op.LengthMismatchError, "alpha"),
    (op.gauss_jacobi, (-1.0, 0.0, 4), op.InvalidInputError, "alpha"),
    (op.recurrence_table, (F.LEGENDRE, 0), op.EmptySliceError, "alpha"),
]


@pytest.mark.parametrize(("function", "args", "error", "field"), ERRORS)
def test_errors(function: object, args: tuple, error: type, field: str) -> None:
    """Given a bad input, when called, then the typed error carries the C detail."""
    with pytest.raises(error) as caught:
        function(*args)
    equal(caught.value.name, field)
    if error is op.UnknownFamilyError:
        equal(caught.value.value, 99)


def test_argument_checks() -> None:
    """Given a negative count, when called, then ValueError precedes the C call."""
    for call in (lambda: op.gauss_hermite(-1), lambda: op.recurrence_coefficients(F.LEGENDRE, -1)):
        with pytest.raises(ValueError, match="size_t"):
            call()
    with pytest.raises(op.UnknownFamilyError):
        op.family_support(99)
    with pytest.raises(op.LengthMismatchError):
        op.gauss_from_recurrence([1.0], [1.0, 2.0])
    equal(re.fullmatch(r"[a-z_0-9]+", op.stieltjes_f32.__name__) is not None, second=True)


if __name__ == "__main__":
    raise SystemExit(pytest.main([__file__]))
