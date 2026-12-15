Plan: port src/hermite.rs and src/jacobi.rs to Ada packages, modelled on the Gegenbauer package (part 6).
Then add AUnit replay tests (eval.tsv and eval_f32.tsv rows of hermite_h, hermite_he, jacobi_p) and ports of the Rust validation tests.
Then run tools/gate.sh Ada steps.
- Read Rust sources and the Gegenbauer Ada template. Wrote the Hermite and Jacobi packages and hermite_jacobi_tests.
- Library and tests build with gprbuild (warnings as errors, style on). One long line fixed.
- Running target/ada/bin/run_tests was refused (permission), so the replay is built but not run here. Next: gnatformat check, commit.
- Last line: work committed; replay result unverified on this machine.
