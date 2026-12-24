#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
# pyright: reportMissingModuleSource=false
"""Buffer batch results and transactional errors."""

import array
from typing import Literal
from unittest import TestCase

import pytest

from pyrmathorthopoly import _native_pyo3 as op

equal = TestCase().assertEqual
NAMES = [
    "legendre_p",
    "chebyshev_t",
    "chebyshev_u",
    "hermite_h",
    "hermite_he",
    "gen_laguerre_l",
    "gegenbauer_c",
    "jacobi_p",
]


@pytest.mark.parametrize(("code", "suffix"), [("d", ""), ("f", "_f32")])
@pytest.mark.parametrize("lanes", [0, 1, 63, 64, 65, 200])
def test_batches(code: Literal["d", "f"], suffix: str, lanes: int) -> None:
    """Given all families and chunk edges, when batched, then scalar bits agree."""
    xs = array.array(code, (-3 + 6 * k / max(1, lanes - 1) for k in range(lanes)))
    out = array.array(code, [0] * lanes)
    for view, output in ((xs, out), (memoryview(xs), memoryview(out))):
        for family, name in enumerate(NAMES):
            params = (0.5, -0.25) if name == "jacobi_p" else ((0.5,) if family in (5, 6) else ())
            for n in (0, 1, 7, 60, 2000):
                getattr(op, "eval_batch" + suffix)(family, n, view, output, 0.5, -0.25)
                expected = array.array(
                    code,
                    (getattr(op, name + suffix)(n, *params, x) for x in xs),
                )
                equal(out.tobytes(), expected.tobytes())
        coeffs = array.array(code, (1 / (k + 1) for k in range(16)))
        for name in ("chebyshev_series", "legendre_series"):
            getattr(op, name + "_batch" + suffix)(coeffs, view, output)
            expected = array.array(code, (getattr(op, name + suffix)(list(coeffs), x) for x in xs))
            equal(out.tobytes(), expected.tobytes())
    equal(op.batch_kernel() in ("scalar", "x86-64-v3 avx2", "aarch64 neon"), second=True)


@pytest.mark.parametrize(("code", "suffix"), [("d", ""), ("f", "_f32")])
def test_batch_errors(code: Literal["d", "f"], suffix: str) -> None:
    """Given bad buffers or inputs, when batched, then output is unchanged."""
    xs, out = array.array(code, range(8)), array.array(code, range(8))
    original = out.tobytes()
    run = getattr(op, "eval_batch" + suffix)
    xs[5] = float("nan")
    with pytest.raises(op.InvalidInputError) as caught:
        run(0, 2, xs, out)
    equal(caught.value.lane, 5)
    xs[5] = 5
    with pytest.raises(op.OrderTooLargeError) as caught:
        run(0, op.max_order() + 1, xs, out)
    equal(caught.value.lane, None)
    with pytest.raises(op.BatchLengthError) as caught:
        run(0, 2, xs, memoryview(out)[:1])
    equal((caught.value.xs, caught.value.out), (8, 1))
    other = "f" if code == "d" else "d"
    for bad in (bytes(64), array.array(other, range(8)), memoryview(out)[::2]):
        with pytest.raises(BufferError):
            run(0, 2, xs, bad)
        with pytest.raises(BufferError):
            run(0, 2, bad, out)
    for name in ("chebyshev_series", "legendre_series"):
        with pytest.raises(op.InvalidInputError) as caught:
            getattr(op, name + "_batch" + suffix)(array.array(code, [float("nan")]), xs, out)
        equal(caught.value.lane, None)
    equal(out.tobytes(), original)


@pytest.mark.parametrize(("code", "suffix"), [("d", ""), ("f", "_f32")])
def test_empty_batch_validation(code: Literal["d", "f"], suffix: str) -> None:
    """Given empty buffers, when batched, then shared input checks still apply."""
    empty = array.array(code)
    run = getattr(op, "eval_batch" + suffix)
    # An offset empty view exercises exporters with unaligned sentinel pointers.
    unaligned = memoryview(bytearray(9))[1:1].cast(code)
    run(0, 1, unaligned, unaligned)
    with pytest.raises(op.OrderTooLargeError) as caught:
        run(0, op.max_order() + 1, empty, empty)
    equal(caught.value.lane, None)
    with pytest.raises(op.BatchLengthError) as caught:
        run(0, 1, empty, array.array(code, [7]))
    equal((caught.value.xs, caught.value.out), (0, 1))
    other = "f" if code == "d" else "d"
    for bad in (array.array(other), memoryview(b"").cast(code)):
        with pytest.raises(BufferError, match="out"):
            run(0, 1, empty, bad)
    with pytest.raises(BufferError, match="xs"):
        run(0, 1, array.array(other), empty)
    for name in ("chebyshev_series", "legendre_series"):
        getattr(op, name + "_batch" + suffix)(array.array(code, [1]), unaligned, unaligned)
        with pytest.raises(op.EmptySliceError) as caught:
            getattr(op, name + "_batch" + suffix)(empty, empty, empty)
        equal(caught.value.lane, None)
    equal(empty.tobytes(), b"")
