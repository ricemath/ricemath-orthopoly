Task: clear lint v1 findings in tests/common/mod.rs (dead_code 1) and tests/properties.rs (cast_precision_loss 1), then lower tools/lint/baseline.txt.
Why: refactory row 16; behaviour unchanged, test files only.
Removed both expects: const _ anchor in common/mod.rs; u32-halves conversion in properties.rs; baseline lowered. Next: clippy.
clippy -D warnings clean; running gate.
