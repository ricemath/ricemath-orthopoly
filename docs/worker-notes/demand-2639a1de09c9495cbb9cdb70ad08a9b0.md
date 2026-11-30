Implement the C99 smoke program and deterministic concurrent C API test within the assigned file set.
Read the repository plan, provenance rules, header, implementation, and gate before writing checks.
Verify the tests fail before implementation, exercise a temporary incorrect header argument type, then restore it.
Run the project gate and record smoke checks, thread runtime, and added gate runtime for the launcher commit.
- 2026-11-30T09:02:42Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-2639a1de09c9495cbb9cdb70ad08a9b0.md.
Baseline focused test fails because the threads integration target is absent. Added the macro-based smoke checks, including typed value pointers for detecting the requested wrong scalar argument type.
The thread test passed in 0.007803 seconds, including scratch-array and error-detail comparisons. Initial C compile exposed a macro cast expansion issue; corrected parameter constants and made discrete scratch exactly four items; next verify all 99 calls and the header mutation.
All 99 exports confirmed called after C preprocessing; smoke passes 569 checks. Wrong-header trial changed only legendre_p x from double to float: exact smoke gate step failed at compile with incompatible function-pointer types (exit 1); original header restored byte for byte. No existing header/Rust declaration discrepancy found. Missing-cc smoke branch prints SKIPPED and reaches GATE GREEN. Added smoke gate step measured 0.199420 seconds; thread computation previously measured 0.007803 seconds.
