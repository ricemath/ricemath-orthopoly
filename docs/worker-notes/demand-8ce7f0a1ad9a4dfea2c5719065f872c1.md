Implement the remaining PyO3 rules and buffer batch API within the assigned binding files.
Read the repository plan, provenance, existing ctypes contracts and PyO3 helpers first.
Add failing parity and buffer tests, implement the bindings, and run focused checks and the gate.
Preserve the core API, dependency locks, fixtures, and task plan.

Read ctypes contracts and added parity and buffer tests before implementation.
Implemented rule wrappers, family conversion, typed batch errors, and detached buffer computation; building for the first compile check.
Baseline native build succeeded; the new tests fail on missing APIs as expected. Resolving macro naming and strict lint findings before parity replay.
