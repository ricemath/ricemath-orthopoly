D58: Gate SIMD behind an opt-in Cargo feature while preserving batch result bits.
I will first add regression tests, then update dispatch, lint policy, gate steps, and documentation.
I will verify default unsafe rejection and run focused tests and the project gate.
No kernel arithmetic, fixtures, dependencies, or Git metadata will change.
Initial inspection: feature dispatch and documentation already exist in the checkout; checking regression coverage and lint exactness before changes.
Regression reproduced: lint self-test accepted duplicate unsafe-policy attributes; require each policy attribute exactly once. Existing SIMD implementation and bit-comparison tests are retained.
Required unsafe probe: temporarily inserted unsafe {} in scalar batch_kernel; default cargo build failed with usage of an unsafe block and forbid(unsafe_code). Restored the source immediately. Include this result in the launcher commit message.
Default focused batch tests passed (10 tests); lint self-tests now reject duplicate policy attributes and old deny-only policy. SIMD focused tests and the full gate are next.
SIMD focused tests passed (11 tests), including child-process forced-scalar bit equality. Full gate passed formatting, workspace clippy, lint policy self-tests, and fixture/spec checks; remaining gate steps continue.
Gate continues through workspace tests; default batch and integration tests pass. No arithmetic, dependency, fixture, or lockfile changes were needed.
Workspace tests passed. Gate is computing the committed validation report comparison; waiting for no_std and SIMD matrix steps.
Gate passed validation report comparison, no_std host tests, thumb microcontroller build, docs, and SIMD clippy. SIMD full tests and cross-target checks continue.
SIMD full tests, forced-scalar tests, and aarch64 NEON clippy/no_std builds passed. The gate is now testing aarch64 batches under qemu-user.
Gate passed SIMD aarch64 qemu, C, and WebAssembly checks, then exited in Go staticcheck/golangci-lint. Reproducing the tool failure before deciding the narrow next step.
Failure is environmental: staticcheck and golangci-lint try writing read-only home caches. Rerun the unchanged gate with STATICCHECK_CACHE and GOLANGCI_LINT_CACHE under /tmp.
Gate rerun with writable Go lint caches continues; no source changes during verification.
Gate rerun with writable Go lint caches continues; no source changes during verification.
Gate rerun with writable Go lint caches continues; no source changes during verification.
Gate rerun with writable Go lint caches continues; no source changes during verification.
Gate rerun with writable Go lint caches continues; no source changes during verification.
COMPLETE: tools/gate.sh exited 0 with last line GATE GREEN using writable temporary Go lint caches. Default/SIMD tests, no_std, aarch64 QEMU, C/Wasm/Go/Python integration checks all passed. Unsafe scalar probe failed as required and was restored. Final changes tighten exact lint-policy enforcement and default scalar regression coverage; launcher owns Git commits.
