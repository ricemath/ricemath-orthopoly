# Worker notes: ORTHOPOLY-TESTS-RUN-ON-WINDOWS-ALPINE-AND-EMULATED-SYSTEMS

- Plan: fix the lint findings on capi/tests/soname.rs (rustfmt layout, doc backticks, println! -> eprintln!), then run the focused soname test with cargo test -p ricemath-orthopoly-capi --test soname.
- Gate is not run here (too slow); focused checks only.
- Done: soname lints fixed (clippy clean, fmt clean), soname test passes (2 passed), release.yml builds the C library before tests. Stopping now.
