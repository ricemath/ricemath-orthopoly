Implement the monic recurrence row within its assigned module, tests, and spec.
Read the plan and approved formulas, then add replay tests and verify they fail on the stub.
Implement allocation-free coefficients and table filling, preserving validation order.
Run focused tests and the declared gate; report any fixture-bound failure without changing fixtures.
Replay tests now use the helpers' usize counts; the baseline fails because both public routines are absent. Implementing formulas with cancelled Jacobi alpha_0 and beta_1 and Gegenbauer beta_1.
Both coefficient replays (1533 rows each) and table replays (1430 rows each) pass in f32 and f64. Added validation-precedence and unchanged-output checks; next run the full declared gate.
Complete: gate exited zero with GATE GREEN, including clippy, default/no_std host tests and doctests; microcontroller target check skipped because target is absent. Protected paths match seed; only the assigned three files and this required work note changed.
