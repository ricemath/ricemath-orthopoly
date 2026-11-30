Will add the single C fixture replay test for both float types and all routine exports.
Will compare C results and errors directly with the Rust core using the existing fixture inputs.
Will verify a deliberate output mutation is detected, restore it, and run the project gate.
Will record replay coverage and measured timings here for the launcher commit.
- 2026-11-30T09:15:56Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-cb2e417ba9334d05bfae8fb2d4d9a26f.md.

Started the replay reader and shared comparison helper; baseline gate is running. Next add all dispatch routes and run the focused test.

Implemented all five fixture routes, including grouped oracle inputs for discrete methods; started the focused replay test.
