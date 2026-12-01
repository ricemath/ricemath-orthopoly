Document the 17 assigned public functions with concise usage, errors, runnable examples, and related links.
Read repository rules, implementations, and specs to keep all ranges and errors grounded in the crate.
Change documentation only; preserve signatures, behavior, tests, and fixtures.
Validate with doctests, rustdoc link checks, and the declared project gate.
Added sections for all 17 functions using implementations and specs; preserved module paths for batch functions and Family methods because root aliases do not exist. Doctests are running; next check documentation links and the full gate.
All 49 doctests passed; structural checks confirm all 17 functions have ordered sections and executable code is unchanged. The gate reports existing Go lint-baseline mismatches outside this documentation scope and continues; waiting for its final result.
Gate exited at existing clang-tidy errors in the unchanged C example and smoke test, before Rust tests and rustdoc. Running those Rust gate steps directly; no changes to unrelated lint files or gate configuration.
