Plan: fix R test-uncertain.R:140 list->double coercion in .check/C_eval (uncertain batch element must be a clear type error); then check gate timeout (XLL cross build).
Finding: 203804d5 likely fixes line 140 (accessor failure -> type error). Verifying via cargo build capi + r/run-tests.sh.
