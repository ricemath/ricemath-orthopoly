#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Concurrent calls must preserve the serial floating-point bits and errors."""

import struct
import time
from concurrent.futures import ThreadPoolExecutor
from functools import partial
from typing import TYPE_CHECKING
from unittest import TestCase

import pyrmathorthopoly as op
import pytest

if TYPE_CHECKING:
    from collections.abc import Callable

# docs/c-api.md: no global state; calls on separate data may run at the same time.
# ctypes.CDLL releases the Python lock during each C call.
equal = TestCase().assertEqual
less = TestCase().assertLess
FAMILIES: tuple[tuple[str, tuple[float, ...]], ...] = (
    ("legendre_p", ()),
    ("chebyshev_t", ()),
    ("chebyshev_u", ()),
    ("hermite_h", ()),
    ("hermite_he", ()),
    ("laguerre_l", ()),
    ("gen_laguerre_l", (0.5,)),
    ("gegenbauer_c", (1.5,)),
    ("jacobi_p", (0.5, -0.5)),
)


def evaluation_bits(name: str, parameters: tuple[float, ...], suffix: str) -> bytes:
    """Evaluate all orders 0 through 60 at 50 equally spaced points."""
    scalar = getattr(op, name + suffix)
    derivative = getattr(op, name + "_with_derivative" + suffix)
    all_orders = getattr(op, name + "_all" + suffix)
    pack = struct.Struct("<f" if suffix else "<d").pack
    result = bytearray()
    for point in range(50):
        x = -1.0 + 2.0 * point / 49
        for n in range(61):
            result.extend(pack(scalar(n, *parameters, x)))
            for value in derivative(n, *parameters, x):
                result.extend(pack(value))
        for value in all_orders(*parameters, x, 61):
            result.extend(pack(value))
    return bytes(result)


def rule_bits(suffix: str) -> bytes:
    """Evaluate both rules and their full Stieltjes recurrences for sizes 1 to 40."""
    pack = struct.Struct("<f" if suffix else "<d").pack
    result = bytearray()
    stieltjes = getattr(op, "stieltjes" + suffix)
    for name, parameters in (("gauss_legendre", ()), ("gauss_jacobi", (0.5, -0.5))):
        rule = getattr(op, name + suffix)
        for n in range(1, 41):
            nodes, weights = rule(*parameters, n)
            alpha, beta = stieltjes(nodes, weights, n)
            for values in (nodes, weights, alpha, beta):
                for value in values:
                    result.extend(pack(value))
    return bytes(result)


def test_threads() -> None:
    """Given eight threads, when calls repeat four times, then serial bits and errors persist."""
    start = time.monotonic()
    jobs: list[Callable[[], bytes]] = [
        partial(evaluation_bits, name, parameters, suffix)
        for suffix in ("", "_f32")
        for name, parameters in FAMILIES
    ]
    jobs.extend(partial(rule_bits, suffix) for suffix in ("", "_f32"))
    serial = [job() for job in jobs]
    with ThreadPoolExecutor(max_workers=8) as pool:
        futures = [pool.submit(job) for _ in range(4) for job in jobs]
        invalid = pool.submit(op.legendre_p, 3, float("nan"))
        with pytest.raises(op.InvalidInputError) as caught:
            invalid.result()
        equal(caught.value.name, "x")
        for index, future in enumerate(futures):
            equal(future.result(), serial[index % len(jobs)])
    less(time.monotonic() - start, 120)  # hang guard; the gate may run under load
