Plan: port src/hermite.rs and src/jacobi.rs to Ada packages, modelled on the Gegenbauer package (part 6).
Then add AUnit replay tests (eval.tsv and eval_f32.tsv rows of hermite_h, hermite_he, jacobi_p) and ports of the Rust validation tests.
Then run tools/gate.sh Ada steps.
- Read Rust sources and the Gegenbauer Ada template. Starting to write packages.
