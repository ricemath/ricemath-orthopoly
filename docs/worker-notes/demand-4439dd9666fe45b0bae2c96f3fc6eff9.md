# Worker notes: demand-4439dd9666fe45b0bae2c96f3fc6eff9

- 2026-12-07T00:11:01Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: none.
- Plan: perl/t/lib/Replay.pm (reader, bit helpers, call plans) and perl/t/10-replay.t; replay every CALL line through the public Perl subs.
- The transcript uses `CALL` lines (not `R`); the Perl dist has no family_check/support/is_symmetric subs, so Replay.pm binds those C exports through the FFI loader.
- Done: 29256 lines replayed (14724 f64, 14532 f32), 0 differences; perl/t all pass (prove ~2 s); perltidy and perlcritic clean.
- MANIFEST needs two lines (t/10-replay.t and t/lib/Replay.pm) because 00-dist.t checks every file; tools/gate.sh not run (needs env prefix commands that the sandbox refuses).
