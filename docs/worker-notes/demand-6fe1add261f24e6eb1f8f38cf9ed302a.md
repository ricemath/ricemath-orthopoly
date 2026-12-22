I will compare the current platform workflows with the supplied pinned templates.
I will preserve the library wheel replay and PyPI publish job, and resolve any remaining portability issues.
I will use focused Rust tests and the declared project gate to verify the result.
The pinned workflow copies are available offline. I added Rust workflow contracts before replacing the older workflows; the replay must be adapted in both image and native builds.
The new Rust contracts failed on the old workflows as expected. I copied the three pinned sources, adapted the library values and both replay paths, preserved the publish job, and updated the obsolete release gate assertion to test the template jobs.
Focused Rust tests and all 83 Node prerequisite tests pass. The full gate has passed workflow, publish, fixture and spec checks and is running the compiled-code checks.
The saved template bytes match all three pinned source hashes, and the publish job matches the retained source head exactly. A direct Rust test run with no Python on PATH printed the required SKIP reason. Formatting and Clippy passed in the gate.
- 2026-12-22T17:41:29Z launcher: no commit for 60 s; 247 s elapsed. Files changed so far: .github/workflows/c-release.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/release-ci.yml, .github/workflows/wheels.yml, docs/ci-template.md, docs/sources/ci-template/c-release.yml, docs/sources/ci-template/release-ci.yml, docs/sources/ci-template/wheels.yml, docs/worker-notes/demand-6fe1add261f24e6eb1f8f38cf9ed302a.md, tests/oracle_density.rs, tests/wheels_manylinux.rs.
The gate passed the C, JavaScript, Python and shell lint stages. Workspace test compilation is still running; no new failure has been reported.
The full workspace tests and all 61 Rust doctests passed. The gate is comparing the generated validation report before it continues through the binding checks.
The no-default-features build compiled successfully and its tests are passing so far. The gate continues without a reported failure.
The no-default-features integration tests passed, including all three new workflow contracts. The gate is finishing that mode and continuing to the platform and language bindings.
No-default-features tests, documentation and the microcontroller build passed. SIMD Clippy passed; SIMD tests are compiling next.
SIMD compilation completed successfully. Its unit tests are passing so far; I am waiting for the remaining gate stages.
SIMD tests and forced-scalar comparisons passed. ARM NEON checks are running next; no change to the implementation is needed.
ARM QEMU tests, 569 C smoke checks, C and C++ headers, and WebAssembly build and type checks passed. The language-binding stages remain in progress.
WebAssembly passed 40,695 smoke checks and 29,262 bit-equal fixture replays. The Go build and vet stages are running now.
Go formatting, static analysis and race tests passed with zero issues. I am waiting for the remaining binding checks to finish.
The gate stopped after Go tests and cross builds passed: the module-isolation step rejected git archive output as an invalid tar archive. I will inspect that existing step and determine whether the sandbox caused the failure.
The failure is specific to piped git archive output in this environment: writing the same archive with -o produces a valid archive, while piping it produces a truncated archive. The project gate itself has not been changed.
The temporary adapter now passes all 68 archive entries to tar. It uses the normal git command with -o, then streams the file through Python to avoid binary truncation. The unchanged full gate is running again.
The gate rerun passed workflow checks, lint and the workspace tests again, including the existing C release workflow tests. It is continuing with cached builds and the archive adapter.
The gate rerun passed the no-default-features checks again and reached SIMD tests. The temporary archive adapter is the only environment adjustment; no repository gate change was made.
SIMD and ARM unit tests passed on the gate rerun. I am waiting for the Go isolation step to confirm the archive workaround in the complete gate.
C and WebAssembly checks passed again. Go static analysis reports zero issues, and the race tests are running before module isolation.
The Go module-isolation check passed with the adapter. Ada build, formatting and lint passed; proof checks are running next.
Ada proved all 38 checks and passed all 15 AUnit tests. Python formatting and lint passed; its binding tests are running now.
Python passed 106 package tests. The compiled wheel built, installed with the pyo3 backend, and passed all 15 replay tests. The pyo3-specific checks continue.
The pyo3-specific suite passed 140 tests. Perl tests and distribution checks passed. MATLAB generated-file, style and lint checks passed; MEX checks are running.
MATLAB MEX build and initial Octave tests passed. The fixture replay has completed over 25,000 calls and is still running.
Octave replay completed 29,262 calls with zero differences. Excel passed all 29 tests and built successfully. XLL cross-build and lint checks are running next.
Final result: the unchanged tools/gate.sh exited 0 with last line GATE GREEN. The run used an exported shell adapter only for git archive: write with -o, then stream the same bytes with Python. All requested workflow changes and focused tests are complete.
