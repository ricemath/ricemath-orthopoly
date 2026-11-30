Implement Hermite H and He evaluation using the existing recurrence engine.
Read the repository plan, specs, and seed implementation before editing.
Add replay tests first and verify missing APIs fail, then implement the six routines.
Run the focused tests and declared project gate; preserve fixtures and shared helpers.
Confirmed the new replay tests fail on all six missing APIs; implemented both independent recurrences with ordered input checks and documented examples. Fill replay counts exclude the order-error row and check slice errors separately.
The initial edit script stopped on a regex error before implementation; corrected it and all 12 replay tests now pass in 0.06 s. Added test module documentation for the warning-as-error gate and edge checks for validation precedence and unchanged output; running the gate next.
