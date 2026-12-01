# Worker notes
- Plan: the SIMD work is committed already and 60d00cf is merged. Review the diff against the task, run the focused tests and tools/gate.sh, fix what fails.
- Focused tests pass (AVX2 selected). Fixed: dispatch_matches_scalar_routines now uses the fixture points, not four hand points.
- Scalar-override run: both `env VAR=scalar cargo` and `cargo --config env...` needed approval and were refused; not run, will report.
- Next: commit, tools/gate.sh.
