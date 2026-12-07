# demand-8e6068da notes
Merge of dev-002 already in HEAD (no conflict markers left). Gate reported timeout after aarch64 qemu tests.
Plan: find the slow step after the aarch64 run, fix the cause, rerun gate.
Checked: no conflict markers, dev-002 is ancestor of HEAD. C smoke test runs fast (569 checks). Running full gate to target/gate-8e60.log to find stall.
Merge verified: report rows D4.1-D4.5 and tests/sverif.rs additions kept over base; harness.c equals base. Gate progressing (C lint).
- 2026-12-07T08:14:36Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/excel.md, docs/worker-notes/demand-8e6068da3cc24e4fa8da7fd1ae2537d7.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c, excel/examples/example.ts, excel/tests/docs.test.ts.
- 2026-12-07T08:15:36Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/excel.md, docs/worker-notes/demand-8e6068da3cc24e4fa8da7fd1ae2537d7.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c, excel/examples/example.ts, excel/tests/docs.test.ts.
- 2026-12-07T08:16:37Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/excel.md, docs/worker-notes/demand-8e6068da3cc24e4fa8da7fd1ae2537d7.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c, excel/examples/example.ts, excel/tests/docs.test.ts.
- 2026-12-07T08:17:37Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/excel.md, docs/worker-notes/demand-8e6068da3cc24e4fa8da7fd1ae2537d7.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c, excel/examples/example.ts, excel/tests/docs.test.ts.
- 2026-12-07T08:18:37Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/excel.md, docs/worker-notes/demand-8e6068da3cc24e4fa8da7fd1ae2537d7.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c, excel/examples/example.ts, excel/tests/docs.test.ts.
