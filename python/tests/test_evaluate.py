#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Independent Rust-core bit patterns and evaluation error contracts."""

import struct
from typing import TYPE_CHECKING
from unittest import TestCase

import pyrmathorthopoly as op
import pytest

if TYPE_CHECKING:
    from collections.abc import Callable

# Rust-core fixture_results output, one run; trailing zero nibbles omitted.
CASES = """
chebyshev_t xbff|x3ff|x3ff xc01|a3ff,bff,3ff;xbf8|x3f8|x3f8 xc08|a3f8,bf8,3f8
chebyshev_u xbff|x4008|x4008 xc02|a3ff,c,4008;xbf8|x404|x404 xc1|a3f8,c,404
gegenbauer_c xbfd xbff|xbfc|xbfc x3fe8|a3ff,3fe,bfc;xbe8 xbf8|xbe|xbe x3f4|a3f8,3f,be
gen_laguerre_l xbfe x0|x3fd8|x3fd8 xbff8|a3ff,3fe,3fd8;xbf x0|x3ec|x3ec xbfc|a3f8,3f,3ec
hermite_h x0|xc|xc x0|a3ff,0,c;x0|xc|xc x0|a3f8,0,c
hermite_he x0|xbff|xbff x0|a3ff,0,bff;x0|xbf8|xbf8 x0|a3f8,0,bf8
jacobi_p x0 x0 xbff|x3ff|x3ff xc008|a3ff,bff,3ff;x0 x0 xbf8|x3f8|x3f8 xc04|a3f8,bf8,3f8
laguerre_l x0|x3ff|x3ff xc|a3ff,3ff,3ff;x0|x3f8|x3f8 xc|a3f8,3f8,3f8
legendre_p xbff|x3ff|x3ff xc008|a3ff,bff,3ff;xbf8|x3f8|x3f8 xc04|a3f8,bf8,3f8
""".strip().splitlines()
equal = TestCase().assertEqual


@pytest.mark.parametrize("row", CASES)
@pytest.mark.parametrize("precision", [0, 1])
def test_core_bits(row: str, precision: int) -> None:
    """Given a Rust call, when evaluated, then every output bit agrees."""
    base, packed = row.split(" ", 1)
    call, *expected = packed.split(";")[precision].split("|")
    tokens = call.split()
    suffix = "_f32" if precision else ""
    code, width = ("<f", 8) if suffix else ("<d", 16)
    args = [struct.unpack(code, bytes.fromhex(t[1:].ljust(width, "0"))[::-1])[0] for t in tokens]
    for kind, bits in zip(("", "_with_derivative", "_all"), expected, strict=True):
        result = (
            getattr(op, base + kind + suffix)(*args, 3)
            if kind == "_all"
            else getattr(op, base + kind + suffix)(2, *args)
        )
        values = result if isinstance(result, list | tuple) else [result]
        equal(
            [struct.pack(code, v)[::-1].hex() for v in values],
            [v.ljust(width, "0") for token in bits.split() for v in token[1:].split(",")],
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
    cases: tuple[tuple[Callable[..., object], tuple[object, ...], type[Exception], str], ...] = (
        (op.legendre_p, (2, float("nan")), op.InvalidInputError, "x"),
        (op.legendre_p_all, (0.5, 0), op.EmptySliceError, "out"),
        (op.gen_laguerre_l, (2, -1.0, 0.5), op.InvalidInputError, "alpha"),
    )
    for call, args, error, name in cases:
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
