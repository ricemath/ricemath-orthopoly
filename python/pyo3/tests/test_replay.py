#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
# pyright: reportMissingModuleSource=false
"""Replay Rust fixture bits through scalar and buffer PyO3 calls."""

import array
import importlib.util
import sys
from collections import defaultdict
from collections.abc import Callable
from pathlib import Path
from unittest import TestCase

import pytest

from pyrmathorthopoly import _native_pyo3 as op

HELPER = Path(__file__).resolve().parents[2] / "tests" / "_transcript.py"
SPEC = importlib.util.spec_from_file_location("_pyo3_transcript", HELPER)
if SPEC is None or SPEC.loader is None:
    message = "could not load the shared transcript helper"
    raise ImportError(message)
transcript = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = transcript
SPEC.loader.exec_module(transcript)
FAMILIES = dict(zip(transcript.EVALUATIONS, (0, 1, 2, 3, 4, 5, 5, 6, 7), strict=True))
SERIES = {"chebyshev_series", "legendre_series"}
equal = TestCase().assertEqual


def test_transcript_pyo3() -> None:
    """Given Rust CALLs, when replayed, then both precisions match status and bits."""
    path = transcript.transcript_path()
    calls = transcript.read_transcript(path)
    for precision in ("f64", "f32"):
        equal(
            {call.routine for call in calls if call.precision == precision},
            set(transcript.ADAPTERS),
        )
    failures = transcript.replay(op, path)
    if failures:
        pytest.fail(f"{len(failures)} replay failures:\n" + "\n".join(failures[:10]))


def test_transcript_batch() -> None:
    """Given successful value and series CALLs, when batched, then each lane matches."""
    groups = defaultdict(list)
    for call in transcript.read_transcript(transcript.transcript_path()):
        if call.status == 0 and call.routine in FAMILIES.keys() | SERIES:
            tokens = call.args.split()
            groups[call.precision, call.routine, tuple(tokens[:-1])].append(call)
    failures = []
    for (precision, routine, shared), calls in groups.items():
        codec = transcript.Codec(precision)
        code, suffix = ("d", "") if precision == "f64" else ("f", "_f32")
        xs = array.array(code, (codec.token(call.args.split()[-1]) for call in calls))
        out = array.array(code, [0]) * len(calls)
        args = [codec.token(token) for token in shared]
        if routine in SERIES:
            getattr(op, routine + "_batch" + suffix)(array.array(code, args[0]), xs, out)
        else:
            n, *params = args
            getattr(op, "eval_batch" + suffix)(FAMILIES[routine], n, xs, out, *params)
        for call, value in zip(calls, out, strict=True):
            if codec.output(value) != call.output:
                failures.append(f"line {call.line}: {precision} {routine}: lane bits differ")
    equal(
        {(precision, routine) for precision, routine, _ in groups},
        {(p, r) for p in ("f64", "f32") for r in FAMILIES.keys() | SERIES},
    )
    if failures:
        pytest.fail(f"{len(failures)} batch failures:\n" + "\n".join(failures[:10]))


@pytest.mark.parametrize("missing", [False, True], ids=["unset", "missing-file"])
@pytest.mark.parametrize("test", [test_transcript_pyo3, test_transcript_batch])
def test_transcript_required(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
    test: Callable[[], None],
    *,
    missing: bool,
) -> None:
    """Given no usable transcript, when either replay runs, then it fails by name."""
    monkeypatch.delenv(transcript.VARIABLE, raising=False)
    if missing:
        monkeypatch.setenv(transcript.VARIABLE, str(tmp_path / "missing.tsv"))
    with pytest.raises(ValueError, match=transcript.VARIABLE):
        test()


SELECTORS = (
    "LEGENDRE",
    "CHEBYSHEV_T",
    "CHEBYSHEV_U",
    "HERMITE_H",
    "HERMITE_HE",
    "LAGUERRE",
    "GEGENBAUER",
    "JACOBI",
)


@pytest.mark.parametrize(("code", "suffix"), [("d", ""), ("f", "_f32")])
@pytest.mark.parametrize("lanes", [0, 1, 3])
def test_batch_selectors_agree_with_scalars(code: str, suffix: str, lanes: int) -> None:
    """Given 0/1/3-lane buffers, when each selector runs, then lanes equal scalar calls."""
    run = getattr(op, "eval_batch" + suffix)
    xs = array.array(code, [0.25, -0.5, 0.75][:lanes])
    for number, selector in enumerate(SELECTORS):
        by_int = array.array(code, [9] * lanes)
        by_enum = array.array(code, [9] * lanes)
        run(number, 3, xs, by_int, 0.5, 0.25)
        run(getattr(op.Family, selector), 3, xs, by_enum, 0.5, 0.25)
        equal(by_int.tobytes(), by_enum.tobytes())
        name = [name for name, value in FAMILIES.items() if value == number][-1]
        params = {5: (0.5,), 6: (0.5,), 7: (0.5, 0.25)}.get(number, ())
        scalar = getattr(op, name + suffix)
        expected = array.array(code, (scalar(3, *params, x) for x in xs))
        equal(by_int.tobytes(), expected.tobytes())


@pytest.mark.parametrize(("code", "suffix"), [("d", ""), ("f", "_f32")])
def test_batch_selector_and_payload_errors(code: str, suffix: str) -> None:
    """Given bad selectors, counts or lanes, when batched, then payloads hold, out is kept."""
    run = getattr(op, "eval_batch" + suffix)
    xs, out = array.array(code, [0.5, 0.25]), array.array(code, [9, 9])
    original = out.tobytes()
    for selector in (-1, 8, 2**31 - 1):
        with pytest.raises(op.UnknownFamilyError) as caught:
            run(selector, 2, xs, out)
        equal(
            (caught.value.status, caught.value.status_name, caught.value.family),
            (9, "unknown_family", selector),
        )
    for selector in (1.5, "0", None):
        with pytest.raises(TypeError):
            run(selector, 2, xs, out)
    for count in (-1, 2.0):
        with pytest.raises(ValueError, match="nonnegative"):
            run(0, count, xs, out)
    xs[1] = float("inf")
    with pytest.raises(op.InvalidInputError) as caught:
        run(0, 2, xs, out)
    equal(
        (caught.value.status, caught.value.status_name, caught.value.lane),
        (1, "invalid_input", 1),
    )
    with pytest.raises(op.OrderTooLargeError) as caught:
        run(0, op.max_order() + 1, xs, out)
    equal(
        (caught.value.status, caught.value.value, caught.value.limit),
        (2, op.max_order() + 1, op.max_order()),
    )
    for name in ("chebyshev_series", "legendre_series"):
        series = getattr(op, name + "_batch" + suffix)
        with pytest.raises(op.BatchLengthError) as length:
            series(array.array(code, [1]), xs, array.array(code, [9]))
        equal((length.value.xs, length.value.out), (2, 1))
        with pytest.raises(BufferError, match="coeffs"):
            series(array.array("d" if code == "f" else "f", [1]), xs, out)
    equal(out.tobytes(), original)
