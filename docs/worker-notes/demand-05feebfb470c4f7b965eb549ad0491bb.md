# ORTHOPOLY-PYPI-VERSION-0-1-1
Plan: set 0.1.1 in every package, version constant and lock entry of this repo; keep 0.1.0 history text.
Add a gate check that python/pyproject.toml version equals the root Cargo.toml version, with a test.
Why: the wheels run fails when the packages differ from the crate version.
Edited versions, locks, gate check, release doc; metadata --locked checked; next full gate.
Gate failed on ruff rules for the new script; rewrote it; rerunning gate.
- 2026-12-09T00:18:39Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, docs/python-release.md, docs/worker-notes/demand-05feebfb470c4f7b965eb549ad0491bb.md, excel/manifest.xml, excel/package.json, go/orthopoly.go, matlab/pkg/DESCRIPTION, perl/lib/Math/RiceMath/Orthopoly.pm, python/pyo3/Cargo.lock.
