# Worker notes: ORTHOPOLY-MUTANTS-8-RECURRENCE
- The one missed mutant is line 122 col 23: `let four = T::TWO * T::TWO` with `*` to `+`.
- 2 + 2 and 2 * 2 are both exactly 4 in binary floats, so the mutant is equivalent; no test can kill it.
- Plan: write docs/mutants/8-recurrence.md with the equivalent entry, rerun cargo mutants, run tools/gate.sh.
