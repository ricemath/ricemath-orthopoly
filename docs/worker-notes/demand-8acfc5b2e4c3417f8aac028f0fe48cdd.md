Task: add # Usage, # Errors, # Examples, # See also to rustdoc of 4 functions in src/recurrence.rs, src/series.rs.
Why: ORTHOPOLY-FN-DOCS-4. Doc comments only; no code, test or fixture change.
- read AGENTS.md, PLAN.md, both sources; next: specs, then edit.
- edited docs; next: gate.
- gate: exit 1 at C lint v1 (cppcheck constVariable, capi/tests/smoke.c, not touched). fmt, clippy passed. cargo test --doc and cargo doc NOT run (approval required). Stop; docs complete, doctests unverified.
