Continue the existing C number forms implementation without changing the task plan.
Reproduce the retained COBOL and binding inventory coverage failures, then repair their handling of generated C forms.
Run focused regression tests, generator checks and relevant lint commands; leave the full gate to factory merge tests as instructed.
The COBOL page and coverage check already account for deferred forms; reproducing SVERIF before adding an explicit number-form audit disposition.
Reproduced the SVERIF missing ratio entry; added a report row with explicit unreplayed C coverage and deferred other bindings, guarded by existence of the plain C export.
C number-form tests (95), plain C fixture replay (2), COBOL and Fortran/R page tests pass. Generator checks exposed that gen_fortran_measured.py ignores --check and removes existing declarations; restore that unintended rewrite before repeating coverage.
Restored the Fortran module from the declared base after its generator ignored --check. Split audit name matching into a helper and added regression cases for orphan forms and unknown suffixes to satisfy Clippy without lint exceptions.
Focused regressions pass: 57 Rust audit/coverage tests and 97 C number-form/fixture tests. All 13 languages pass the 279-function inventory; generator, page, fixture-integrity and lint checks have passed so far. Waiting for final Clippy result.
Final: all 154 focused tests pass; cargo fmt, workspace Clippy -D warnings, Ruff, lint checks, header-dependent generator checks, language inventories, pages and fixture integrity pass. Implementation complete; full tools/gate.sh is reserved for the factory by the session instructions.
