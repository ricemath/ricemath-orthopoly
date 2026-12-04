D58: Gate SIMD behind an opt-in Cargo feature while preserving batch result bits.
I will first add regression tests, then update dispatch, lint policy, gate steps, and documentation.
I will verify default unsafe rejection and run focused tests and the project gate.
No kernel arithmetic, fixtures, dependencies, or Git metadata will change.
Initial inspection: feature dispatch and documentation already exist in the checkout; checking regression coverage and lint exactness before changes.
