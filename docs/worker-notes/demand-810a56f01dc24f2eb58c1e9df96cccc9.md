I will inspect the existing C number forms and their generated coverage before changing code.
I will preserve the existing API and fixtures and fix only task-related gaps.
I will run focused C tests, generator checks and required lint checks; the factory runs the full gate.
The C API already exposes native f32 calls but has no ratio or integer forms. I am checking the shared list and generator interfaces before adding generated exports.
Generated scalar ratio and integer exports now use checked conversions; list and structured exceptions are generated on the C page. Next: generator execution, boundary tests and dependent-language checks.
- 2027-01-01T02:22:21Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: capi/include/ricemath_orthopoly.h, capi/src/lib.rs, capi/src/number_forms.rs, capi/src/number_forms_generated.rs, capi/tests/number_forms.rs, capi/tests/number_forms_generated.rs, docs/c-number-forms.md, docs/worker-notes/demand-810a56f01dc24f2eb58c1e9df96cccc9.md, tools/gen_c_number_forms.py.
The initial declaration test failed as expected. Generated exports compile; the header coverage test needs the generated export source included. Added boundary tests, documentation, and language-specific deferrals.
Boundary tests pass except a pre-existing native f32 arithmetic-overflow behavior; that behavior remains unchanged. Narrowed the new test to out-of-range input rejection and fixed raw-pointer lint findings.
All 60 generated ratio/integer example tests and boundary tests pass. Existing C fixture replay passes for f32 and f64. Shared language coverage and header-reading generator checks pass; adding scalar f32 example coverage and completing dependent checks.
All affected header-reading generators pass their --check mode, and PHP plus shared language coverage pass. I am verifying Java, Kotlin, Swift and C# coverage and the final Rust/lint checks.
The generated suite now has 90 scalar examples across f32, ratio and i64. Java coverage passes; mw-test cannot dispatch Rust correctly on this machine (--collect-only), so focused cargo tests provide the execution evidence.
Java, Kotlin, PHP and C# coverage pass. C# also passes 29,262 replay calls with no differences. C and C++ headers compile; fixture checks and parts checks pass. Final checks cover generated artifacts and the pyo3 export keeper.
Swift coverage passes. The final root coverage test exposed two missing Fortran recurrence propagation interfaces after the legacy measured generator ran; I am restoring those existing interfaces and fixing its check mode before the final rerun.
