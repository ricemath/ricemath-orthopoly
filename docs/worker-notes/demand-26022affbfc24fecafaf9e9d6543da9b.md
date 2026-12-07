# demand-26022aff notes
- Goal: fix bloat finding (tests/sverif.rs +638 lines > 400 budget) by compacting the new R2 boundary tests into table-driven helpers, keep all D3 assertions.
- Then run tools/gate.sh, commit.
- compacting sverif.rs R2 section with ck/ckn helpers and a both_types! macro
- part 1 (D3.1-D3.5) rewritten; next part 2 then fmt/test
- tests pass (22), sverif +396 lines; trimming more for margin
- at() helper added; running gate
- clippy fixed; running full gate
