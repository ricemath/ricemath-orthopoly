# Worker notes: ORTHOPOLY-PYTHON-WHEEL-PYRMORTHOPOLY (attempt for pyright finding)
- Plan: fix pyright reportArgumentType at python/setup.py:45 (spawn wants MutableSequence[StrPath | bytes]).
- Fix: annotate the cargo command list with that type; then run ruff, pyright and tools/gate.sh.
