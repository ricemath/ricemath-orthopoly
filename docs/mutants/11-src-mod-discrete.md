Mutants not caught before this row: 15; killed by this row: 3; listed as equivalent: 12 (2 equal in every build, 10 equal only to the default-feature command, which does not compile `src/simd/`).

## Method

`cargo mutants` was installed but was not run for this record (the session did not permit the command). Each result below is from a change made by hand in a copy of the tree, or from reading the code where the table says so. The step 1 command must still be run to confirm the list of MISSED mutants.

## Killed by this row

| Location | Mutation | Test |
|---|---|---|
| `src/discrete.rs` `lanczos`, `if j + 1 < m` | `+` to `*` | `lanczos_keeps_the_signs_of_zero_recurrence_centres` |
| `src/discrete.rs` `lanczos`, `if j + 1 < m` | `<` to `<=` | `lanczos_keeps_the_signs_of_zero_recurrence_centres` |
| `src/golub_welsch.rs` `gauss_in_place`, node sort | `>` to `>=` | `sort_keeps_the_order_of_equal_nodes` |

## Equal in every build

| Location | Mutation | Reason |
|---|---|---|
| `src/batch.rs` `eval_batch`, `done & (1_u64 << i) == 0` | `&` to `\|` | Every lane then takes the `recur::value` branch, which runs the same recurrence with the same coefficients as the lane kernel and so returns the same bits (only the run time differs). |
| `src/recurrence.rs` `coefficients`, `let four = T::TWO * T::TWO` | `*` to `+` | `2 + 2` and `2 * 2` are both exactly 4 in `f32` and `f64`. |

## Equal only to the default-feature command

`src/lib.rs` compiles `mod simd` only with the `simd` feature. These mutants are not equal with that feature: the tests that exist in `src/simd/mod.rs` catch the first 8 on an x86-64 CPU with AVX2 and FMA (`cargo test --features simd --lib simd`, checked by hand).

| Location | Mutation | Reason |
|---|---|---|
| `src/simd/mod.rs` `neon` | replace with `true` | The default build does not compile this function. |
| `src/simd/mod.rs` `avx2` | replace with `false` | The default build does not compile this function. |
| `src/simd/mod.rs` `avx2` | replace with `true` | The default build does not compile this function. |
| `src/simd/mod.rs` `avx2`, override test | `!=` to `==` | The default build does not compile this function. |
| `src/simd/mod.rs` `avx2`, before the `avx2` detection | `&&` to `\|\|` | The default build does not compile this function. |
| `src/simd/mod.rs` `avx2`, before the `fma` detection | `&&` to `\|\|` | The default build does not compile this function. |
| `src/simd/mod.rs` `kernel_name` | replace with `""` | The default build does not compile this function, and `batch_kernel` returns `"scalar"` itself. |
| `src/simd/mod.rs` `kernel_name` | replace with `"xyzzy"` | The default build does not compile this function, and `batch_kernel` returns `"scalar"` itself. |
| `src/simd/mod.rs` `neon` | replace with `false` | The default build does not compile this function, and on x86-64 `false` is also the real result (only an aarch64 NEON test run can tell them apart; by reading, not run by hand). |
| `src/simd/mod.rs` `neon`, override test | `!=` to `==` | The line is compiled only for aarch64 with NEON, `std` and `simd` (only an aarch64 test run can tell them apart; by reading, not run by hand). |

## Test runs over 120 seconds

Neither loop has an iteration limit that stops the changed code (by reading; the changed code was not run). The real code is not affected.

| Location | Mutation | Iteration limit |
|---|---|---|
| `src/golub_welsch.rs` `gauss_in_place`, `j -= 1` | `-=` to `/=` | None: `j /= 1` leaves `j` unchanged, so the insertion loop `while j > 0 && ...` repeats for as long as the left neighbour is larger. |
| `src/golub_welsch.rs` `implicit_ql`, `m += 1` | `+=` to `*=` | None: `m *= 1` leaves `m` unchanged inside `while m + 1 < n`, and the `30 * n` sweep limit is checked only after that loop ends. |
