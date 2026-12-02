#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Independent Rust-core bit patterns and evaluation error contracts."""

import struct
from unittest import TestCase

import pytest
import ricemath_orthopoly as op

# Copied from one run of the Rust core's fixture_results example, not ctypes.
CASES = """
chebyshev_t i4 xbff|x3ff
chebyshev_t_A xbff i4|a3ff,bff,3ff,bff
chebyshev_t_A_f32 xbf8 i4|a3f8,bf8,3f8,bf8
chebyshev_t_f32 i4 xbf8|x3f8
chebyshev_t_D i4 xbff|x3ff xc03
chebyshev_t_D_f32 i4 xbf8|x3f8 xc18
chebyshev_u i4 xbff|x4014
chebyshev_u_A xbff i4|a3ff,c,4008,c01
chebyshev_u_A_f32 xbf8 i4|a3f8,c,404,c08
chebyshev_u_f32 i4 xbf8|x40a
chebyshev_u_D i4 xbff|x4014 xc044
chebyshev_u_D_f32 i4 xbf8|x40a xc22
gegenbauer_c i4 xbfd xbff|xbfa4000000000002
gegenbauer_c_A xbfd xbff i4|a3ff,3fe,bfc,3fb0000000000001
gegenbauer_c_A_f32 xbe8 xbf8 i4|a3f8,3f,be,3d7ffffe
gegenbauer_c_f32 i4 xbe8 xbf8|xbd1ffffe
gegenbauer_c_D i4 xbfd xbff|xbfa4000000000002 x3ff17fffffffffff
gegenbauer_c_D_f32 i4 xbe8 xbf8|xbd1ffffe x3f8c0001
gen_laguerre_l i4 xbfe x0|x3fd18
gen_laguerre_l_A xbfe x0 i4|a3ff,3fe,3fd8,3fd4
gen_laguerre_l_A_f32 xbf x0 i4|a3f8,3f,3ec,3ea
gen_laguerre_l_f32 i4 xbf x0|x3e8c
gen_laguerre_l_D i4 xbfe x0|x3fd18 xc0018
gen_laguerre_l_D_f32 i4 xbf x0|x3e8c xc00c
hermite_h i4 x0|x4028
hermite_h_A x0 i4|a3ff,0,c,8
hermite_h_A_f32 x0 i4|a3f8,0,c,8
hermite_h_f32 i4 x0|x414
hermite_h_D i4 x0|x4028 x8
hermite_h_D_f32 i4 x0|x414 x8
hermite_he i4 x0|x4008
hermite_he_A x0 i4|a3ff,0,bff,8
hermite_he_A_f32 x0 i4|a3f8,0,bf8,8
hermite_he_f32 i4 x0|x404
hermite_he_D i4 x0|x4008 x8
hermite_he_D_f32 i4 x0|x404 x8
jacobi_p i4 x0 x0 xbff|x3ff
jacobi_p_A x0 x0 xbff i4|a3ff,bff,3ff,bff
jacobi_p_A_f32 x0 x0 xbf8 i4|a3f8,bf8,3f8,bf7fffff
jacobi_p_f32 i4 x0 x0 xbf8|x3f7ffffe
jacobi_p_D i4 x0 x0 xbff|x3ff xc024
jacobi_p_D_f32 i4 x0 x0 xbf8|x3f7ffffe xc12
laguerre_l i4 x0|x3ff
laguerre_l_A x0 i4|a3ff,3ff,3ff,3ff
laguerre_l_A_f32 x0 i4|a3f8,3f8,3f8,3f7fffff
laguerre_l_f32 i4 x0|x3f7ffffe
laguerre_l_D i4 x0|x3ff xc010000000000001
laguerre_l_D_f32 i4 x0|x3f7ffffe xc07ffffe
legendre_p i4 xbff|x3ff
legendre_p_A xbff i4|a3ff,bff,3ff,bff
legendre_p_A_f32 xbf8 i4|a3f8,bf8,3f8,bf7fffff
legendre_p_f32 i4 xbf8|x3f7ffffe
legendre_p_D i4 xbff|x3ff xc024
legendre_p_D_f32 i4 xbf8|x3f7ffffe xc12
""".strip().splitlines()


equal = TestCase().assertEqual


@pytest.mark.parametrize("row", CASES)
def test_core_bits(row: str) -> None:
    """Given a Rust call, when evaluated, then every output bit agrees."""
    call, expected = row.split("|")
    name, *tokens = call.split()
    name = name.replace("_D", "_with_derivative").replace("_A", "_all")
    precision = "f32" if name.endswith("_f32") else "f64"
    width = 8 if precision == "f32" else 16
    code = "<f" if precision == "f32" else "<d"
    args = [
        int(t[1:])
        if t[0] == "i"
        else struct.unpack(code, bytes.fromhex(t[1:].ljust(width, "0"))[::-1])[0]
        for t in tokens
    ]
    result = getattr(op, name)(*args)
    values = result if isinstance(result, list | tuple) else [result]
    equal(
        [struct.pack(code, v)[::-1].hex() for v in values],
        [v.ljust(width, "0") for token in expected.split() for v in token[1:].split(",")],
    )


def test_examples_and_errors() -> None:
    """Given documented calls and invalid inputs, then values and details agree."""
    equal(op.legendre_p(2, 0.5), -0.125)
    equal(op.chebyshev_t(3, 0.5), -1.0)
    equal(op.hermite_h(2, 1.0), 2.0)
    equal(op.legendre_p_with_derivative(2, 1.0), (1.0, 3.0))
    equal(op.hermite_h_with_derivative(2, 1.0), (2.0, 8.0))
    equal(op.legendre_p_all(0.5, 3), [1.0, 0.5, -0.125])
    equal(op.chebyshev_t(2000, 3.0), float("inf"))
    with pytest.raises(op.OrderTooLargeError) as caught:
        op.legendre_p(op.max_order() + 1, 0.5)
    equal(
        (caught.value.name, caught.value.value, caught.value.limit),
        ("n", op.max_order() + 1, op.max_order()),
    )
    for call, args, error, name in (
        (op.legendre_p, (2, float("nan")), op.InvalidInputError, "x"),
        (op.legendre_p_all, (0.5, 0), op.EmptySliceError, "out"),
        (op.gen_laguerre_l, (2, -1.0, 0.5), op.InvalidInputError, "alpha"),
    ):
        with pytest.raises(error) as caught:
            call(*args)
        equal(caught.value.name, name)
    for invalid in (-1, 1.5, "2"):
        with pytest.raises(ValueError, match="nonnegative integers"):
            op.legendre_p(invalid, 0.5)
        with pytest.raises(ValueError, match="nonnegative integers"):
            op.legendre_p_all(0.5, invalid)


if __name__ == "__main__":
    raise SystemExit(pytest.main([__file__]))
