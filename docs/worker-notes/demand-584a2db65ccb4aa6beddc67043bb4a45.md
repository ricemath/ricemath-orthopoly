Read the repository plan and rules before changing the lint implementation.
Resolve the reported lint-checker findings within the existing lint standard.
Keep oracle calculations and fixture bytes unchanged; verify fixture hashes.
Run focused lint self-tests and the declared project gate before handing in.

The existing lint self-test passes with 80 Rust exceptions; optional oracle packages are absent. Next: reduce checker helpers and verify the Ruff subprocess finding.

Reduced the checker to eight functions; required mutation tests pass. Offline oracle dependency setup failed because mpmath is not cached; the approved S603 baseline remains exact.

Added edge-case mutations for cfg_attr, missing reasons and C suppression markers. Guarded both optional oracle arrays before indexing and refreshed only the generator source hash; fixtures still match. Gate is running.

Focused checks pass: Ruff baseline exact, eight-function budget, all mutation tests and 14 fixture hashes. Pyright now reports only seven missing-import diagnostics for unavailable oracle dependencies; optional-array diagnostic is gone.

Workspace tests passed; gate reached validation-report comparison. Fixture TSV files and Cargo.lock are unchanged from the supplied starting commit.

Validation-report bytes match; no_std tests, documentation, microcontroller build and C smoke checks passed. Waiting for the final WebAssembly replay checks.
Finished: tools/gate.sh ended GATE GREEN, including validation-report comparison and WebAssembly bit-equal fixture replays. Eight checker functions and 80 baseline exceptions remain; Cargo.lock and fixture TSV bytes are unchanged. Pyright's only remaining diagnostics require optional mpmath/numpy/scipy packages unavailable offline; S603 is covered by the required exact Ruff baseline. No publish or git write was performed.
