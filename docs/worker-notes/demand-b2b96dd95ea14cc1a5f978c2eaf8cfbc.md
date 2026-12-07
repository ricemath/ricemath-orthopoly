# Worker notes: ORTHOPOLY-MUTANTS-8-RECURRENCE
- The one missed mutant is line 122 col 23: `let four = T::TWO * T::TWO` with `*` to `+`.
- 2 + 2 and 2 * 2 are both exactly 4 in binary floats, so the mutant is equivalent; no test can kill it.
- Plan: write docs/mutants/8-recurrence.md with the equivalent entry, rerun cargo mutants, run tools/gate.sh.
- 2026-12-07T11:49:53Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/mutants/8-recurrence.md, docs/worker-notes/demand-b2b96dd95ea14cc1a5f978c2eaf8cfbc.md.
- 2026-12-07T11:50:53Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/mutants/8-recurrence.md, docs/worker-notes/demand-b2b96dd95ea14cc1a5f978c2eaf8cfbc.md.
- 2026-12-07T11:51:54Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/mutants/8-recurrence.md, docs/worker-notes/demand-b2b96dd95ea14cc1a5f978c2eaf8cfbc.md.
- 2026-12-07T11:52:54Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/mutants/8-recurrence.md, docs/worker-notes/demand-b2b96dd95ea14cc1a5f978c2eaf8cfbc.md.
- 2026-12-07T11:53:55Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/mutants/8-recurrence.md, docs/worker-notes/demand-b2b96dd95ea14cc1a5f978c2eaf8cfbc.md.
- 2026-12-07T11:54:55Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/mutants/8-recurrence.md, docs/worker-notes/demand-b2b96dd95ea14cc1a5f978c2eaf8cfbc.md.
