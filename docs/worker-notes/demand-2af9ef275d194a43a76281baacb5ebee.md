I will document the existing WebAssembly ABI and JavaScript API from repository sources.
I will add the Node example and generate its documented output by running it.
I will add the gate comparison, prove a changed expected value fails, and restore it.
I will run the project gate and record validation and timing for the launcher commit.
Initial example invocation failed as expected before the example existed; added the gate step and example.
- 2026-11-30T10:06:07Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-2af9ef275d194a43a76281baacb5ebee.md, tools/gate.sh, wasm/js/example.mjs.
Drafted ABI, selectors, all wrapper signatures, memory/error rules and validation documentation from repository sources.
Example and replay passed: captured stdout and replay counts directly; changed one documented expected number for the required negative gate run.
Verified the compiled module exposes the 32 documented ABI functions; negative full gate is still running through existing checks.
Full negative gate has reached Rust replay-guard tests; waiting for its example comparison before the final restored gate run.
Commit message evidence: full gate with one expected number changed exited 1 at the WebAssembly example diff; correct output restored. Added gate step measured 0.054 seconds.
Verified all required document sections, all 48 wrapper members, README link, changelog and PLAN row; scope comparison shows only six task files plus mandated worker notes.
Finished: tools/gate.sh exited 0 with final line GATE GREEN; all three WebAssembly steps ran without SKIPPED. Smoke: 40665 checks; types: 48 members; replay: 14724 f64 and 14532 f32 calls. Negative-test result and added 0.054 seconds above are ready for the launcher commit message.
