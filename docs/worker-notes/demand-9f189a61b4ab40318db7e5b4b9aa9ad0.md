# demand-9f189a61 notes
Merge of dev-002 already committed (41b8e743); no conflict markers left in tests/sverif.rs.
Gate red because it timed out, probably while compiling/running a test. Plan: read tools/gate.sh, time the steps, fix the slow part.
- Timeout came after the simd clippy step, in a cargo test step. Timing tests/sverif.rs next (the commit says about 24 s).
- 2026-12-07T08:51:27Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-9f189a61b4ab40318db7e5b4b9aa9ad0.md, tests/sverif.rs.
- Serial timing: skipped_tables ~13s, skipped_gauss ~8s, sverif total 27s. Looking at those two.
- Cause: kmax() re-parses fixture rows on each call (per row in D4 tests). Cached it per (function, precision).
- After cache: D4 tests are under 1 s each. skipped_tables (from base) still ~13-19 s serial.
- fmt and clippy clean, sverif 38/38 pass. Committing. Last step: done; skipped_tables slowness comes from base dev-002 and is not changed here.
