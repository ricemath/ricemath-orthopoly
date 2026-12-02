Implement the Python thread proof, checked example, and user documentation within the assigned file set.
Read PLAN.md and repository rules first, then inspect the existing binding and C example.
Start with failing tests; verify ruff, Python tests, and the configured project gate.
Keep fixture sources, library code, gate, and dependency lock unchanged; the launcher handles commits.
Inspected the binding signatures, error mapping, gate configuration, and C example; added example/API tests first and confirmed they fail before the new example and document exist.
Built the native C library after the initial test run exposed its absence; example tests now fail for the intended missing files. The thread test exercises scalar, derivative, and all-order forms plus rules and Stieltjes in both precisions; measuring its runtime before finalizing.
Thread proof passed in the focused run (11.46 s including expected example failures); wrote the example, full export tables, usage/error/thread documentation, and the isolated README section. Resolving strict ruff findings using existing unittest and subprocess conventions.
The three focused tests pass in 11.24 s. Strict ruff and format checks now pass without exceptions; running the complete Python suite with the generated Rust transcript before the full gate.
All 92 Python tests passed in 15.41 s, with strict ruff and format checks green. The full gate is running; verified the initial base and checking the complete diff against it for scope and README-only insertion.
The base README names its licence section “Check citations and licence”; inserted the requested Python section directly before that existing heading, preserving every existing line. Gate has passed initial lint checks and is running Rust tests.
Final diff contains only the assigned example, tests, document, README insertion, and required notes. Git diff confirms gate and lock unchanged; direct git-show comparisons were unsuitable because repository tooling truncates their output. Continuing the gate through the existing Rust suite.
