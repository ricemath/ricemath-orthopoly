#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Replay every Rust fixture call through the public Python package."""

from pathlib import Path
from unittest import TestCase

import pytest
import ricemath_orthopoly as op
from _transcript import ADAPTERS, read_transcript, replay, transcript_path

equal = TestCase().assertEqual


def test_transcript_replays_with_equal_bits() -> None:
    """Given the core transcript, when replayed, then statuses and all bits agree."""
    failures = replay(op, transcript_path())
    if failures:
        pytest.fail(f"{len(failures)} replay failures:\n" + "\n".join(failures[:10]))


def test_every_routine_is_replayed() -> None:
    """Given the transcript, when counted, then both types cover exactly the adapters."""
    calls = read_transcript(transcript_path())
    for precision in ("f64", "f32"):
        equal({call.routine for call in calls if call.precision == precision}, set(ADAPTERS))


@pytest.mark.parametrize(
    "text",
    [
        "END\t1\n",
        "",
        "CALL\tf16\tbad\t\t0\t\nEND\t1\n",
        "CALL\tf64\tbad\txzz\t0\t\nEND\t1\n",
        "CALL\tf32\tbad\t\t1\txnan\nEND\t1\n",
        "END\t0\nEND\t0\n",
        "CALL\tf64\tbad\tFunknown\t0\t\nEND\t1\n",
        "CALL\tf32\tbad\ta00000000,zz\t0\t\nEND\t1\n",
        "CALL\tf64\tbad\t\t0\tx00000000\nEND\t1\n",
        "CALL\tf64\tbad\t\t9\t-\nEND\t1\n",
        "END\t0\textra\n",
    ],
    ids=[
        "wrong-count",
        "missing-end",
        "malformed-call",
        "bad-bits",
        "error-output",
        "after-end",
        "unknown-family",
        "bad-array-bits",
        "wrong-bit-width",
        "unknown-status",
        "extra-end-field",
    ],
)
def test_reader_rejects_bad_transcripts(tmp_path: Path, text: str) -> None:
    """Given an invalid transcript, when read, then validation raises ValueError."""
    path = tmp_path / "transcript.tsv"
    path.write_text(text, encoding="utf-8")
    with pytest.raises(ValueError, match=r"END|malformed|invalid|error output"):
        read_transcript(path)


@pytest.mark.parametrize("missing", [False, True], ids=["unset", "missing-file"])
def test_transcript_is_required(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
    *,
    missing: bool,
) -> None:
    """Given no usable transcript, when located, then the error names the variable."""
    monkeypatch.delenv("RICEMATH_ORTHOPOLY_TRANSCRIPT", raising=False)
    if missing:
        monkeypatch.setenv("RICEMATH_ORTHOPOLY_TRANSCRIPT", str(tmp_path / "missing.tsv"))
    with pytest.raises(ValueError, match="RICEMATH_ORTHOPOLY_TRANSCRIPT"):
        transcript_path()


if __name__ == "__main__":
    raise SystemExit(pytest.main([__file__]))
