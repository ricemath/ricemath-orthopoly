I will add the authorized PyO3 replay, wheel, and benchmark checks without changing Rust or Cargo files.
I will reuse the existing transcript helper and verify scalar and buffer batch results against Rust bits.
I will measure overhead, add the requested Python documentation section, and run focused checks and the project gate.
The launcher owns commits; I will leave all changes on disk and record validation here.
The existing helper validates every transcript line and supplies codecs; the gate already builds and extracts the abi3 wheel. CodeGraph has no relevant indexed source, so direct reads supply the missing context.
Added scalar and grouped batch replays, missing-transcript checks, wheel inspection, and the quick benchmark test. The benchmark test failed before its script existed; builds now prepare the real fixtures and abi3 package.
Focused validation passed: all eight new tests in 3.03 seconds; all Python Ruff checks and formatting pass. The offline maturin build produced the cp311-abi3 wheel with the existing stub; the full benchmark is running for documentation.
Measured all four benchmark rows without --quick and documented the table and architecture/Python/kernel line. The transcript contains 29,256 CALL lines. A shell extraction of the focused gate step failed before checks ran; rerunning the exact section through Python avoids filtered shell text.
Documentation diff is confined to Status and the new section before Example. Rust sources, Cargo manifests, both lockfiles, and tools/gate.sh remain unchanged; the focused step has passed fmt and clippy and is finishing wheel rebuild and package tests.
The exact focused PyO3 gate step passed all 125 tests in 4.33 seconds after fmt, clippy, offline release build, and wheel extraction. The complete project gate is now running.
The full gate passed fixture/spec checks, Rust clippy, lint self-tests, C analysis, and Python/shell lint. It is running the Rust tests; git diff --check is clean.
Full gate continues through the project checks; no blocking failure reported. Waiting for completion.
Full gate continues through the project checks; no blocking failure reported. Waiting for completion.
Full gate continues through the project checks; no blocking failure reported. Waiting for completion.
Full gate continues through the project checks; no blocking failure reported. Waiting for completion.
The full gate passed Rust, C, SIMD, and WebAssembly checks, including equal-bit replay, but Go staticcheck could not write its default cache outside the sandbox. Rerunning unchanged tools/gate.sh with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE in writable target/cache.
Rerun continues with writable caches; waiting for remaining gate checks.
Rerun continues with writable caches; waiting for remaining gate checks.
Rerun continues with writable caches; waiting for remaining gate checks.
Rerun continues with writable caches; waiting for remaining gate checks.
Rerun continues with writable caches; waiting for remaining gate checks.
Rerun continues with writable caches; waiting for remaining gate checks.
Final result: COMPLETE. With writable XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/cache, tools/gate.sh exited 0 and ended GATE GREEN. All 92 ctypes and 125 PyO3 tests passed; scalar replay matched 29,256 CALL lines and grouped batch lanes matched their Rust bits. The full benchmark table is in docs/python.md. No Rust, Cargo, fixture, or gate files were changed; the launcher owns commits.
