# Copyright 2026 Kevin J. Rice
"""Print the state of the interpreter lock before and after the import of the package.

Run in a fresh process: ``python gil_probe.py``. The output is one line of JSON: [before, after].
"""

import json
import sys


def lock_state() -> bool:
    """Return True when the interpreter lock is on (older Python has no switch: always on)."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def main() -> None:
    """Read the state, import the package, read the state again."""
    before = lock_state()
    import pyrmathorthopoly  # noqa: F401, PLC0415 (the import is the thing measured)

    print(json.dumps([before, lock_state()]))


if __name__ == "__main__":
    main()
