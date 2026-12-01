# Worker notes
- Plan: the SIMD work is committed already and 60d00cf is merged. Review the diff against the task, run the focused tests and tools/gate.sh, fix what fails.
- Focused tests pass (AVX2 selected). Fixed: dispatch_matches_scalar_routines now uses the fixture points, not four hand points.
- Scalar-override run: both `env VAR=scalar cargo` and `cargo --config env...` needed approval and were refused; not run, will report.
- Next: commit, tools/gate.sh.
- 2026-12-01T15:03:33Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/commit-message-e80c2a3e.txt, docs/worker-notes/demand-e80c2a3ece274819b28c7b1dd70ab7ff.md, go/chebyshev.go, go/chebyshev_legendre_test.go, go/eval_test.go, go/float.go, go/legendre.go, go/recur.go, tests/batch_kernels.rs, tools/lint/check_lints.py, tools/lint/ruff-baseline.toml.
