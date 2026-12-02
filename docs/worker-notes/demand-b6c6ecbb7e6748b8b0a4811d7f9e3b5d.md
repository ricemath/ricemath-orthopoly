This attempt fixes the reported Python test type-check findings.
Read repository rules and inspect the two affected tests before editing.
Keep the existing task scope and runtime coverage; use explicit types and narrowing.
Run focused Python checks and the declared gate, then record the results.
Reproduced all ten pyright errors; typed family parameters and uniform partial jobs fix concurrency inference. Explicit match narrowing and runtime export lookup fix the example findings; checking lint and runtime coverage next.
Pyright reports zero errors; Ruff check and format checks pass. All 92 Python tests passed in 16.05 seconds. The full declared gate is running; no protected implementation or gate files were changed.
The full gate stopped in the existing Rust readme_sections_and_root_function_index test: its fixed heading list omits the README's existing Python section. That test is outside authorized paths; do not edit it or remove the required Python section to mask the failure.
Finished the requested type-check fixes: pyright zero errors, Ruff check/format pass, 92 Python tests pass. Full gate attempted and blocked by the unrelated README heading assertion; tools/gate.sh and Cargo.lock remain untouched.
