# Copyright 2026 Kevin J. Rice
"""The compiled module says gil_used = false: importing it must not switch the lock on."""

import json
import os
import subprocess
import sys
import sysconfig
from pathlib import Path

PROBE = Path(__file__).with_name("gil_probe.py")


def same_or_free(states: tuple[bool, bool], *, free_threaded: bool) -> bool:
    """Compare the two states: equal with a lock; both off with a free-threaded Python."""
    before, after = states
    return (not before and not after) if free_threaded else before == after


def probe() -> list[bool]:
    """Run the probe in a fresh process with the import path of this process."""
    path = os.pathsep.join(str(Path(p).resolve()) for p in sys.path if p)
    env = {**os.environ, "PYTHONPATH": path}
    done = subprocess.run(  # noqa: S603
        [sys.executable, str(PROBE)], capture_output=True, text=True, check=True, env=env
    )
    return json.loads(done.stdout.splitlines()[-1])


def test_import_keeps_the_lock_state() -> None:
    """The state before and after the import is the same, and off on a free-threaded Python."""
    before, after = probe()
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert same_or_free((before, after), free_threaded=free)
    if free:
        assert before is False
        assert after is False


def test_compare_rejects_a_wrong_pair() -> None:
    """A lock that comes on after the import, or is on in a free-threaded build, fails."""
    assert not same_or_free((False, True), free_threaded=False)
    assert not same_or_free((True, False), free_threaded=False)
    assert not same_or_free((True, True), free_threaded=True)
    assert not same_or_free((False, True), free_threaded=True)
    assert same_or_free((True, True), free_threaded=False)
