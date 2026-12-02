This attempt fixes the reported Python test type-check findings.
Read repository rules and inspect the two affected tests before editing.
Keep the existing task scope and runtime coverage; use explicit types and narrowing.
Run focused Python checks and the declared gate, then record the results.
Reproduced all ten pyright errors; typed family parameters and uniform partial jobs fix concurrency inference. Explicit match narrowing and runtime export lookup fix the example findings; checking lint and runtime coverage next.
Pyright reports zero errors; Ruff check and format checks pass. All 92 Python tests passed in 16.05 seconds. The full declared gate is running; no protected implementation or gate files were changed.
