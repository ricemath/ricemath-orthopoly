# Claude notes: ORTHOPOLY-ADA-4

- gauss_chebyshev is ported in Ada (spec, body, test). gauss_classical is not ported yet.
- It needs the Golub-Welsch solver (450 Rust lines) and the family recurrence table (187 lines): over the 400-line limit.
- Plan: run the gate to find the failing step (review said one AUnit test with an unexpected error), fix it, then commit.
- The rest (shared solver, gauss_classical) goes to a continuation row.
