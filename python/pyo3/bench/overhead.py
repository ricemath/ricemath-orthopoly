#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
# pyright: reportMissingModuleSource=false
"""Measure Python binding overhead; batch timings are per point."""

import argparse
import array
import platform
import sys
import timeit
from collections.abc import Callable
from functools import partial

from pyrmathorthopoly import _ctypes_api as ctypes_op
from pyrmathorthopoly import _native_pyo3 as pyo3_op


def nanoseconds(function: Callable[[], object], count: int, points: int = 1) -> float:
    """Return the median of five repeats in nanoseconds per call or point."""
    median = sorted(timeit.repeat(function, number=count, repeat=5))[2]
    return median * 1e9 / (count * points)


def main() -> None:
    """Print comparable scalar calls and the loop-versus-batch measurement."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--quick", action="store_true", help="use fewer timed calls")
    args = parser.parse_args()
    count = 100 if args.quick else 20_000
    sys.stdout.write("| function | ctypes ns/call | pyo3 ns/call | ratio |\n")
    sys.stdout.write("|---|---:|---:|---:|\n")
    for name, params in (
        ("legendre_p", (50, 0.3)),
        ("jacobi_p", (50, 0.5, -0.5, 0.3)),
        ("gauss_legendre", (20,)),
    ):
        ctypes_time = nanoseconds(partial(getattr(ctypes_op, name), *params), count)
        pyo3_time = nanoseconds(partial(getattr(pyo3_op, name), *params), count)
        sys.stdout.write(
            f"| {name}{params} | {ctypes_time:.2f} | {pyo3_time:.2f} | "
            f"{ctypes_time / pyo3_time:.2f} |\n",
        )
    xs = array.array("d", (-1 + 2 * k / 9999 for k in range(10_000)))
    out = array.array("d", [0]) * len(xs)
    repeats = 1 if args.quick else 30
    scalar = pyo3_op.legendre_p
    loop_time = nanoseconds(lambda: [scalar(50, x) for x in xs], repeats, len(xs))
    batch_time = nanoseconds(
        lambda: pyo3_op.eval_batch(pyo3_op.Family.LEGENDRE, 50, xs, out),
        repeats,
        len(xs),
    )
    sys.stdout.write(
        f"| eval_batch (loop / batch, ns/point) | {loop_time:.2f} | {batch_time:.2f} | "
        f"{loop_time / batch_time:.2f} |\n",
    )
    sys.stdout.write(
        f"Machine: {platform.machine()}, Python {sys.version.split()[0]}, "
        f"batch_kernel()={pyo3_op.batch_kernel()}\n",
    )


if __name__ == "__main__":
    main()
