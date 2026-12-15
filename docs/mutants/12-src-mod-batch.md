12 mutants not caught before this row, 9 killed by this row, 3 listed as equivalent.

| Location | Mutation | Reason |
|---|---|---|
| src/batch.rs line 137 (eval_batch) | `&` to `\|` | The scalar fallback `recur::value` runs the same recurrence as the batch kernel, so both branches write the same bits (a hand run of the change left every test green). |
| src/recurrence.rs line 122 (coefficients) | `*` to `+` in `T::TWO * T::TWO` | Two plus two and two times two are both exactly 4 in binary floating point. |

The `src/simd/mod.rs` mutants of `avx2`, `neon` and `kernel_name` are compiled only with feature `simd`; the default build leaves the module out. With `--features simd`, `batch_kernel_name_matches_the_machine` compares the kernel name with detection, and the module tests `dispatch_flags_match_the_machine` and `scalar_override_disables_both_flags` compare both flags. The `&&` to `||` mutants in `avx2` are killed only on a machine where one of the detections is false, or by the scalar override child test; where all conditions hold, the child process with the scalar override still sees the first term false, which kills the `&&` to `||` mutant on line 26.
