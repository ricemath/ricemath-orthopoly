# Worker notes: ORTHOPOLY-C-ERROR-TEXT-WITHOUT-ALLOCATION

- Plan: the gate is red only on clippy in capi/tests/uncertain_no_alloc.rs (std-instead-of-core, borrow-as-ptr, cast-sign-loss).
- Check whether capi/src/uncertain.rs already has the no-heap error text (commit 220f1e69 says yes).
- Fix the 5 clippy errors in the test file only, without weakening lints.
- Run the focused cargo test and clippy for capi, not the whole gate.
