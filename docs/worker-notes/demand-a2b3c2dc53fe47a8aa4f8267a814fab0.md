I will inspect the plan and the six target modules, then add tests for the listed surviving mutations.
I will keep production code unchanged and use exact mathematical cases or existing fixture helpers.
I will check mutations with cargo-mutants if available, otherwise with temporary manual changes.
I will run focused Rust tests and the repository gate, and document equivalent mutations and limitations.
The mutation tool is installed; the baseline scan is running with two jobs to obey the repository CPU limit.
Initial inspection suggests several survivors preserve outputs (constant 2*2 versus 2+2 and batch scalar fallback); I will verify rather than invent behavioral assertions.
Added initial regression tests for BatchError text, fresh-process scalar dispatch, exact endpoint rules and positive-zero middle nodes; focused tests are compiling.
The first focused run exposed Lobatto's negative zero at its middle node; changed that assertion to mathematical zero while retaining the Gauss-Legendre positive-zero check.
The three focused regressions pass; the full mutation baseline took 24 seconds to build and 55 seconds to test.
I am comparing numerical mutations directly to identify exact cases that distinguish them without copying the implementation into assertions.
A temporary numerical probe first failed to compile because function items need explicit function-pointer coercion; corrected the probe and retained no probe code in the final tests.
Direct comparisons show both Lobatto derivative mutants alter the exact four-node rule, and the Legendre tolerance mutant changes some larger-order outputs; I will assert independent roots and selected oracle rows.
Four-node Lobatto roots can be checked against 1/sqrt(5); targeted fixture comparisons are selecting rows whose correctly rounded oracle bits distinguish the Radau and Legendre tolerance mutants.
I will also exercise f32 orders whose first cosine rounds to an endpoint to test the nonfinite Newton guard without computing a whole large rule.
Added four-point Lobatto exact-root checks, three Radau oracle-bit checks, and a large-order f32 first-step failure boundary test.
The broad mutation scan reports the x86_64-inactive NEON=false mutant as missed; its first mutant alone took over three minutes, so a complete 495-mutant scan will exceed this session.
All six focused tests pass in 0.08 seconds and focused clippy passes; the endpoint-seed test reaches nonfinite Newton steps in both endpoint routines.
Stopped the broad scan after its first result because its per-mutant runtime exceeds the session budget; next validation will target the 23 supplied survivors explicitly.
Added an independent compensated integer-polynomial rounding-interval test for the Legendre tolerance mutant; all seven tests and clippy pass.
Documented all 23 supplied locations, distinguishing true output equivalences from the two NEON-only mutants that this x86_64 target cannot exercise.
The exact 23-survivor cargo-mutants rerun completed its unmutated baseline successfully; the full repository gate is now running against unchanged production code.
The gate has passed fixture integrity, specification checks, formatting, workspace clippy, and lint self-tests; no production-source diff remains.
Targeted mutation results confirm both NEON-only changes survive on x86_64 and AVX2=true is caught; the gate is progressing through C lint and release checks.
The targeted scan has caught all three AVX2 dispatch mutants and BatchError Display, while the batch fallback mutation survives as documented; workspace Rust tests are compiling in the gate.
- 2026-12-03T05:09:41Z launcher: no commit for 60 s; 784 s elapsed. Files changed so far: docs/mutants/4-gauss-lobatto-src-mod.md, docs/worker-notes/demand-a2b3c2dc53fe47a8aa4f8267a814fab0.md, tests/mutants_4_gauss_lobatto_src_mod.rs.
The independent P15 rounding-interval test catches the Legendre tolerance mutant; all three central-node shortcut mutants survive, consistent with the documented identical central-node output.
The targeted scan has caught both Lobatto derivative mutations and all four Radau correction mutations; the gate has compiled workspace tests and is executing them.
The targeted scan finished with 12 caught, 10 missed and one timeout, differing from the expected classification: I am investigating the Radau weight survivor and Lobatto guard timeout before finalizing counts.
A direct temporary Radau weight mutation fails the exact two-point weight test as intended; the source was restored immediately. I am checking why the parallel cargo-mutants run reported it missed.
Cargo-mutants' diff shows the supplied Radau line 174 mutation changes the degree n-1 to n, not the weight subtraction; I corrected that interpretation and am selecting an oracle-weight case for it.
The overlapping manual test replaced the shared test executable while the gate was running, causing its test run to use a temporary mutant binary; I will rerun the gate after all manual mutations are finished.
Added the order-5 index-3 Radau oracle weight and a three-second subprocess deadline for the Lobatto guard regression; production code remains unchanged.
Focused tests, clippy, and an isolated two-mutant verification are running before the clean final gate rerun.
Both corrected regressions now catch their exact supplied mutants: the Lobatto guard fails within three seconds and the Radau degree mutation fails the oracle weight check.
Fixed clippy's std-instead-of-core Duration finding; rerunning the full 23-survivor scan and the gate with final test sources.
Final survivor verification completed: 23 tested in 36 seconds, 14 caught, nine documented misses (seven output equivalences and two NEON-only changes), with no timeouts.
All seven unmutated regressions pass in 0.11 seconds, focused clippy passes, and the clean final gate is compiling workspace tests.
- 2026-12-03T05:16:45Z launcher: no commit for 61 s; 1208 s elapsed. Files changed so far: docs/mutants/4-gauss-lobatto-src-mod.md, docs/worker-notes/demand-a2b3c2dc53fe47a8aa4f8267a814fab0.md, tests/mutants_4_gauss_lobatto_src_mod.rs.
The clean gate has passed all core unit tests, including the existing SIMD random tests, and is replaying the integration suites; final mutation counts remain 14 caught and nine documented misses.
All workspace Rust tests and doctests passed in the clean gate, including the seven new regressions; the gate is checking the committed validation report before no_std and binding checks.
- 2026-12-03T05:19:46Z launcher: no commit for 60 s; 1390 s elapsed. Files changed so far: docs/mutants/4-gauss-lobatto-src-mod.md, docs/worker-notes/demand-a2b3c2dc53fe47a8aa4f8267a814fab0.md, tests/mutants_4_gauss_lobatto_src_mod.rs.
The committed validation report matches exactly; the gate is now compiling and running no-default-features tests. No further code changes are planned.
The no-default-features run has passed all seven new tests in 0.04 seconds and is finishing the remaining existing integration tests.
No_std tests, rustdoc, forced-scalar tests and C checks passed; missing aarch64 and WebAssembly targets were skipped by the gate. Go and Python binding checks remain in the running gate.
The gate reached Go staticcheck but failed because its default cache is read-only in the sandbox; rerunning with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/ requires no repository configuration change.
Adjusted the dispatch test to expect environment overrides only with the std feature, so its future aarch64 no_std execution agrees with the documented compile-time dispatch behavior; focused clippy and no_std checks verify the change.
- 2026-12-03T05:23:48Z launcher: no commit for 60 s; 1632 s elapsed. Files changed so far: docs/mutants/4-gauss-lobatto-src-mod.md, docs/worker-notes/demand-a2b3c2dc53fe47a8aa4f8267a814fab0.md, tests/mutants_4_gauss_lobatto_src_mod.rs.
- 2026-12-03T05:24:48Z launcher: no commit for 60 s; 1692 s elapsed. Files changed so far: docs/mutants/4-gauss-lobatto-src-mod.md, docs/worker-notes/demand-a2b3c2dc53fe47a8aa4f8267a814fab0.md, tests/mutants_4_gauss_lobatto_src_mod.rs.
The writable-cache gate retry has passed workspace Rust tests and validation again and is progressing through no_std; the portable dispatch expectation passes focused clippy and all seven no_std regressions.
The cache relocation resolved staticcheck and golangci-lint (zero issues); the gate is now running Go race tests, benchmarks and cross-builds. The final default-feature regression suite also passes.
- 2026-12-03T05:26:51Z launcher: no commit for 60 s; 1814 s elapsed. Files changed so far: docs/mutants/4-gauss-lobatto-src-mod.md, docs/worker-notes/demand-a2b3c2dc53fe47a8aa4f8267a814fab0.md, tests/mutants_4_gauss_lobatto_src_mod.rs.
Go cross-builds and Python lint checks passed; the gate is now running the Python ctypes package tests. The final default-feature Rust regressions passed again in 0.39 seconds.
Finished: tools/gate.sh exited 0 with final line GATE GREEN using writable tool caches; all seven regressions pass, 14 supplied mutants are caught, seven equivalences and two unavailable NEON executions are documented, and production source and fixtures are unchanged.
