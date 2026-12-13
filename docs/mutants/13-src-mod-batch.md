15 mutants not caught before this row, 4 killed by this row, 11 listed as equivalent.

| Location | Mutation | Reason |
|---|---|---|
| src/batch/kernel.rs line 13 (recurrence_step) | `<<` to `>>` | Killed by `recurrence_step_leaves_a_finished_lane_with_a_finite_step_unchanged` (done lane 1 or 2 must keep its state). |
| src/batch/kernel.rs line 17 (recurrence_step) | `+` to `-` | Killed by `recurrence_step_adds_b_to_a_times_x` (the old test used b = 0). |
| src/batch.rs line 137 (eval_batch) | `\|` to `&` | The test `done \| (1 << i) == 0` is never true, so every lane takes `recur::value`; with `&` a lane takes the kernel result `p`, and both equal the scalar bits (hand run: all tests stay green). |
| src/batch.rs line 137 (eval_batch) | `<<` to `>>` | Same: the mask changes only which lanes are tested, and `done \| mask` is never 0 for lane 0 only; all other lanes give `done \| 0 == 0` only when `done` is 0, and `p` equals the scalar bits there. |
| src/recurrence.rs line 122 (coefficients) | `*` to `+` in `T::TWO * T::TWO` | Two plus two and two times two are both exactly 4 in binary floating point. |
| src/simd/mod.rs lines 8, 12, 21, 25, 26, 27, 36 (neon, avx2, kernel_name) | return `true`/`false`, `!=` to `==`, `&&` to `\|\|`, name to `""` or `"xyzzy"` | Without feature `simd`, `src/simd/mod.rs` is not compiled, so no default-build test can reach it; with `--features simd` the module tests `dispatch_flags_match_the_machine` and `scalar_override_disables_both_flags` and `batch_kernel_name_matches_the_machine` compare the flags and the name with detection. |

Possible fault in the real code (not fixed here): in `eval_batch` (src/batch.rs line 137) `done | (1_u64 << i) == 0` is the wrong test; `done & (1_u64 << i) != 0` is meant, as `==` binds less than `|` but the `|` makes the test always false, so every lane takes the scalar fallback and the kernel result `p` is never used.
