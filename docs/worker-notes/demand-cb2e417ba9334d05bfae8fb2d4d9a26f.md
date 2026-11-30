Will add the single C fixture replay test for both float types and all routine exports.
Will compare C results and errors directly with the Rust core using the existing fixture inputs.
Will verify a deliberate output mutation is detected, restore it, and run the project gate.
Will record replay coverage and measured timings here for the launcher commit.
- 2026-11-30T09:15:56Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-cb2e417ba9334d05bfae8fb2d4d9a26f.md.

Started the replay reader and shared comparison helper; baseline gate is running. Next add all dispatch routes and run the focused test.

Implemented all five fixture routes, including grouped oracle inputs for discrete methods; started the focused replay test.

Focused replay passed: f64 14737 calls, f32 14545 calls, all 96 exports; combined test time 0.38s. Clippy passed. Deliberate f32 Jacobi derivative mutation was detected and the source was restored. Baseline gate passed in 123.77s.

Mutation proof: forcing the f32 Jacobi derivative to zero caused 1182 differences, first eval_f32.tsv:2704, naming rm_orthopoly_jacobi_p_with_derivative_f32. Correct C source restored; full final gate is running.

Reviewed all routes and strengthened coverage to check every explicit export name, beyond the count of 48 per type. C source matches the dependency base byte for byte.

Full gate has passed formatting, workspace clippy, and workspace tests; its validation-report comparison is still running. Final coverage assertions name every expected export explicitly.
- 2026-11-30T09:20:27Z launcher: no commit for 60 s; 360 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/demand-cb2e417ba9334d05bfae8fb2d4d9a26f.md.
- 2026-11-30T09:21:27Z launcher: no commit for 60 s; 420 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/demand-cb2e417ba9334d05bfae8fb2d4d9a26f.md.
- 2026-11-30T09:22:27Z launcher: no commit for 60 s; 480 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/demand-cb2e417ba9334d05bfae8fb2d4d9a26f.md.
- 2026-11-30T09:23:27Z launcher: no commit for 60 s; 541 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/demand-cb2e417ba9334d05bfae8fb2d4d9a26f.md.
- 2026-11-30T09:24:27Z launcher: no commit for 60 s; 601 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/demand-cb2e417ba9334d05bfae8fb2d4d9a26f.md.
- 2026-11-30T09:25:27Z launcher: no commit for 60 s; 661 s elapsed. Files changed so far: capi/tests/replay.rs, docs/worker-notes/demand-cb2e417ba9334d05bfae8fb2d4d9a26f.md.

Final full gate exited successfully with GATE GREEN. Rechecking the focused test and clippy after the explicit per-export coverage assertions.
Final measured replay: f64 14737 calls / 48 exports / 0.405s; f32 14545 calls / 48 exports / 0.289s; two tests combined 0.41s. Per-file MANIFEST counts passed for all ten input files.
Gate timing: baseline 123.77s; with replay 76.72s; observed total delta -47.05s, affected by build caching and run variation, so it does not isolate overhead. The added replay execution itself measured 0.41s. Gate exited 0 with GATE GREEN; final targeted clippy also passed.
Completed: only capi/tests/replay.rs and these required notes differ from the checkout base; no core/C source, fixture, helper, dependency, or gate changes remain. Mutation test failure and all measured counts/timings above are ready for the launcher commit message.
