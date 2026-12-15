Review the Ada fixture reader, float helpers, and replay changes against the plan.
Reduce the reported 650 lines to the 400-line budget while retaining required behavior.
Run focused Ada validation and the declared project gate; record any tool limits.
Baseline AUnit passed all four tests. Simplifying repeated diagnostics and synthetic TSV setup before measuring the budget again.
Replaced repeated test scaffolding with a generic float/replay check and a shared malformed-row loop; retained both precisions and generated-fixture replay.
Reader now shares tab/list splitting and omits an optional-value record; replay handles the dash sentinel directly. Rebuilding focused tests after the reduction.
Focused AUnit tests pass after the reader/replay refactor. Running the declared gate; further budget reduction is still required.
Using Ada native abs, conversions, and Copy_Sign directly removes redundant trait wrappers. Reader keeps raw comma fields; scalar parsing and replay remain native Ada.
Simplified replay tests to exercise fixture-row bounds directly. Continued reducing helper scaffolding; the full gate is still running.
- 2026-12-15T07:07:44Z launcher: no commit for 60 s; 555 s elapsed. Files changed so far: ada/src/ricemath_orthopoly_floats.adb, ada/src/ricemath_orthopoly_floats.ads, ada/tests/fixture_reader.adb, ada/tests/fixture_reader.ads, ada/tests/fixture_replay.adb, ada/tests/fixture_replay.ads, ada/tests/helper_tests.adb, ada/tests/helper_tests.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-828d4cccecf648a6a0344ebe1c5cd329.md.
Reused the existing AUnit fixture rather than maintaining a second fixture type. Moved short math expressions to their declarations and preserved exceptional numeric behavior.
- 2026-12-15T07:09:18Z launcher: no commit for 60 s; 650 s elapsed. Files changed so far: ada/src/ricemath_orthopoly_floats.adb, ada/src/ricemath_orthopoly_floats.ads, ada/tests/fixture_reader.adb, ada/tests/fixture_reader.ads, ada/tests/fixture_replay.adb, ada/tests/fixture_replay.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-828d4cccecf648a6a0344ebe1c5cd329.md.
Reused each existing precision-specific crate test to invoke float helper checks. Removed the extra AUnit test fixture and registration layer.
The full gate stopped in the existing Go standalone-copy step with a tar archive error, before reaching Ada. Reusing the existing generic constant checker reduces more test scaffolding.
Fixed the malformed-width test scope so it catches initialization errors. Removed redundant replay dependencies and simplified the gamma polynomial without changing its coefficients.
All three AUnit cases pass, including both precisions through the existing crate contract. Removed unnecessary local forward declarations and measured the final diff against the dependency head.
Kept the replay API to row-bound checks and explicit bounded comparisons, without an unused route-specific convenience parameter. Restored forward declarations required by GNAT style.
Finalizing the row-bound replay API and running Ada compiler, format, lint, and proof steps directly because the full gate stopped before Ada.
Final source budget: 399 added Ada lines against the dependency head. Three AUnit cases pass; full gate remains blocked by the Go standalone-copy tar error.
Finished: Ada build, gnatformat, both gnatcheck steps, and gnatprove pass (34 checks proved). AUnit passes in 0.11 s. The full gate did not reach GATE GREEN because its Go archive step failed.
