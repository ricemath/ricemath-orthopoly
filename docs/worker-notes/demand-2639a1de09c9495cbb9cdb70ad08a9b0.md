Implement the C99 smoke program and deterministic concurrent C API test within the assigned file set.
Read the repository plan, provenance rules, header, implementation, and gate before writing checks.
Verify the tests fail before implementation, exercise a temporary incorrect header argument type, then restore it.
Run the project gate and record smoke checks, thread runtime, and added gate runtime for the launcher commit.
- 2026-11-30T09:02:42Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-2639a1de09c9495cbb9cdb70ad08a9b0.md.
Baseline focused test fails because the threads integration target is absent. Added the macro-based smoke checks, including typed value pointers for detecting the requested wrong scalar argument type.
