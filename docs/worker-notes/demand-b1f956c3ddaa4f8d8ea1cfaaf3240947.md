Implement the assigned WebAssembly wrapper crate within the specified file set.
Read the plan and C ABI, then write one shared-buffer test before implementation.
Validate native parity, the WebAssembly import/export contract when available, and the project gate.
The launcher owns commits; this record preserves validation results and limitations.
Read the C dispatch signatures; support/symmetry omit detail, so the wrapper will clear and set their shared error record itself. Preparing the single macro-driven parity test first.
The test-first run failed with missing wrapper symbols, as expected. It covers every selector in both precisions plus allocation, metadata and failure preservation; implementing the shared dispatch now.
Native parity passes and focused clippy is clean after consolidating boundary safety documentation. Reducing repetition to meet the 400-line row budget before the full gate and WebAssembly build.
Release wasm32 build succeeded. Node reports [] 32 (zero imports, 32 wrapper exports); module size is 173368 bytes before final cleanup. Unknown-selector tests now inspect each error immediately.
Strengthened evaluation parity to compare value, derivative and array forms against their corresponding core functions. Native test remains green; final gate and release artifact checks follow the cleanup.
Final: focused tests and tools/gate.sh pass (GATE GREEN); release wasm32 build and Node verify [] 32, 173368 bytes. Diff totals 400 added lines in the five task files plus this required note; no C/core/tools/fixture changes. Microcontroller target check skipped because that target is absent.
