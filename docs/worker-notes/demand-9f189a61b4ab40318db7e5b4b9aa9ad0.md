# demand-9f189a61b4ab40318db7e5b4b9aa9ad0 worker notes
- Merge of origin/dev-002 is already committed at 7eb5902b; tests/sverif.rs has no conflict markers.
- Gate ended with "gate timed out" (not a test failure). Plan: find the slow step (likely tests/sverif.rs), make it fast without weakening checks.
- 2026-12-07T09:01:09Z launcher: no commit for 61 s; 93 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-9f189a61b4ab40318db7e5b4b9aa9ad0.md, tests/sverif.rs.
- 2026-12-07T09:02:11Z launcher: no commit for 60 s; 155 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-9f189a61b4ab40318db7e5b4b9aa9ad0.md, tests/sverif.rs.
- Found sverif debug run 23s: skipped_tables 13.5s, skipped_gauss 7.4s; cause is re-parsing gauss/moments/recurrence fixtures per rule. Added per-process caches in tests/common/{gauss,tables}.rs.
- 2026-12-07T09:03:44Z launcher: no commit for 60 s; 248 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-9f189a61b4ab40318db7e5b4b9aa9ad0.md, tests/common/gauss.rs, tests/common/tables.rs, tests/sverif.rs.
- sverif now 5.2s (was 23s); fmt, clippy, full cargo test green. Running tools/gate.sh next.
- 2026-12-07T09:05:16Z launcher: no commit for 60 s; 340 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-9f189a61b4ab40318db7e5b4b9aa9ad0.md, tests/common/gauss.rs, tests/common/tables.rs, tests/sverif.rs.
- 2026-12-07T09:06:17Z launcher: no commit for 60 s; 400 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-9f189a61b4ab40318db7e5b4b9aa9ad0.md, tests/common/gauss.rs, tests/common/tables.rs, tests/sverif.rs.
