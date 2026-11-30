Implement the C Gauss-rule and discrete-measure wrappers in capi/src/lib.rs.
Read the repository plan and boundary conventions, then add tests before implementation.
Verify bit equality and boundary errors for f64 and f32, then run the declared gate.
Only the authorized C source and this required progress record will change.
Read the plan, boundary helpers and core signatures; existing guards can be reused. Adding shared f64/f32 table tests first, including empty/null arrays and discrete overflow.
The new tests failed with missing-export errors before implementation. All 11 C-library tests now pass with the 28 wrappers implemented; extending null-array checks before the full gate.
Full gate is passing through workspace tests; symbol inspection confirms 99 exports, including all 28 new functions. Base comparison confirms previous C functions/tests and all protected paths are unchanged.
