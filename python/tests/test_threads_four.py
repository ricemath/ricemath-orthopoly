# Copyright 2026 Kevin J. Rice
"""Four threads replay the fixtures with the bits of one thread; the import keeps the GIL state."""

import subprocess  # the GIL check needs a fresh interpreter
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import pyrmathorthopoly as op
from _transcript import replay, transcript_path

THREADS = 4


def run_rows(path: Path) -> list[str]:
    """Replay every row through the package and return the located failures."""
    return replay(op, path)


def test_four_threads_replay_with_the_bits_of_one_thread() -> None:
    """Given the replay rows, when 4 threads run them, then each result equals the serial one."""
    path = transcript_path()
    serial = run_rows(path)
    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        results = list(pool.map(run_rows, [path] * THREADS))
    assert serial == []
    assert results == [serial] * THREADS


def test_import_keeps_the_gil_state() -> None:
    """Given a GIL state before the import, when the package loads, then the state is unchanged."""
    subprocess.check_output(
        [
            sys.executable,
            "-c",
            (
                "import sys\n"
                "check = getattr(sys, '_is_gil_enabled', None)\n"
                "before = check() if check else None\n"
                "import pyrmathorthopoly\n"
                "after = sys._is_gil_enabled() if check else None\n"
                "ok = before is not False or after is False\n"
                "raise SystemExit(0 if ok else 'the import turned the GIL on')\n"
            ),
        ],
        stderr=subprocess.STDOUT,
        timeout=60,
    )
