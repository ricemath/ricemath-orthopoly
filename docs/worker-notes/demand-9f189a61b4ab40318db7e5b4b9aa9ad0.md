Deconflict tests/sverif.rs from merge of dev-002.
Plan: inspect conflict hunks, keep both sides, run cargo test --test sverif.
- resolved single hunk: kept HEAD D4.1-D4.5 tests and dev-002 D3 boundary tests side by side; running cargo test
- cargo test --test sverif: 38 passed; fmt/clippy checked. Done.
