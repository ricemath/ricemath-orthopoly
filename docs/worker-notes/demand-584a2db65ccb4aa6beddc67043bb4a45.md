Read the repository plan and rules before changing the lint implementation.
Resolve the reported lint-checker findings within the existing lint standard.
Keep oracle calculations and fixture bytes unchanged; verify fixture hashes.
Run focused lint self-tests and the declared project gate before handing in.

The existing lint self-test passes with 80 Rust exceptions; optional oracle packages are absent. Next: reduce checker helpers and verify the Ruff subprocess finding.

Reduced the checker to eight functions; required mutation tests pass. Offline oracle dependency setup failed because mpmath is not cached; the approved S603 baseline remains exact.

Added edge-case mutations for cfg_attr, missing reasons and C suppression markers. Guarded both optional oracle arrays before indexing and refreshed only the generator source hash; fixtures still match. Gate is running.
