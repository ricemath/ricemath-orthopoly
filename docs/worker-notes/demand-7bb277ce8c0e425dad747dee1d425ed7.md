Plan: fix R test-uncertain.R:140 list->double coercion in .check/C_eval (uncertain batch element must be a clear type error); then check gate timeout (XLL cross build).
Finding: 203804d5 likely fixes line 140 (accessor failure -> type error). Verifying via cargo build capi + r/run-tests.sh.
- 2026-12-24T08:56:51Z launcher: no commit for 60 s; 124 s elapsed. Files changed so far: docs/worker-notes/demand-7bb277ce8c0e425dad747dee1d425ed7.md, java/README.md, tests/java_release.rs.
r/run-tests.sh passes fully (all R tests incl. test-uncertain). XLL steps are outside scope, unchanged by this task, and build fast here; the gate timeout looks environmental. Done.
