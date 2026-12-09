# ORTHOPOLY-PYPI-VERSION-0-1-1
Plan: set 0.1.1 in every package, version constant and lock entry of this repo; keep 0.1.0 history text.
Add a gate check that python/pyproject.toml version equals the root Cargo.toml version, with a test.
Why: the wheels run fails when the packages differ from the crate version.
Edited versions, locks, gate check, release doc; metadata --locked checked; next full gate.
Gate failed on ruff rules for the new script; rewrote it; rerunning gate.
