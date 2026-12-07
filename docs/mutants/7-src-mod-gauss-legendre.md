Mutants not caught before this row: 18; killed by this row: 1; listed as equivalent: 17 (11 of them only because the `simd` module is not compiled by the default-feature command).

cargo-mutants was not run again for this row (the run needed an approval that this session did not have). Each entry comes from the list in the row and a check of the code; the killed mutant was checked by a hand mutation.

## Killed

| Location | Mutation | Test |
| --- | --- | --- |
| src/recur.rs fill, `infinity(p1, k, j + 1, x, &coef)` (line 100) | `+` to `-` | `recur::tests::overflow_tail_sign_counts_every_later_coefficient`: with A_k of alternating sign, the coefficients j - 1 and j flip the sign once, so the `j - 1` tail has the wrong sign (hand mutation: the test fails). |

## Equivalent

| Location | Mutation | Why no test can tell it apart |
| --- | --- | --- |
| src/batch.rs eval_batch, `done & (1_u64 << i) == 0` | `&` to `\|` | `done \| mask` is never 0, so each lane takes `recur::value`, which does the same finite-case arithmetic as the scalar kernel step, so the bits are equal. |
| src/discrete.rs lanczos, `if j + 1 < m` | `+` to `*` | `j * 1 < m` is true for each `j < m`, so it acts as the `<=` case below. |
| src/discrete.rs lanczos, `if j + 1 < m` | `<` to `<=` | At `j = m - 1` the entry `off[m]` is still zero after `copy_within`, so the bulge is zero and only the sign of `off[j]` can change, which `beta` squares away (the full-length witness test is `lanczos_full_length_matches_the_exact_three_point_recurrence`). |
| src/gauss_legendre.rs gauss_legendre, `n - 1 - i` | `-` to `+` (col 29) | The middle node is then found by Newton from a seed near zero, and for the odd polynomial the first step gives exactly +0, which `tests/mutants_5_src_mod_gauss_legendre.rs` checks bit for bit. |
| src/gauss_legendre.rs gauss_legendre, `n - 1 - i` | `-` to `/` (col 29) | `n / 1 - i == i` is false in the loop range, so it acts as the `+` case above. |
| src/gauss_legendre.rs gauss_legendre, `n - 1 - i` | `-` to `+` (col 33) | `n - 1 + i == i` is false in the loop range for n > 1, so it acts as the `+` case above. |
| src/golub_welsch.rs gauss_in_place, `entry(nodes, j - 1)? > x` (line 144) | `>` to `>=` | The change moves only nodes that are equal, and equal nodes do not get to the sort: the Newton step `p / dp` is not finite there and the function returns `NoConvergence` (witness `nodes_that_round_to_equal_values_are_rejected_before_the_sort`). |
| src/simd/mod.rs neon (line 8) | replace with `false` | The module is compiled only with the `simd` feature, which the default-feature command does not enable; on x86-64 `false` is also the real value. |
| src/simd/mod.rs neon (line 8) | replace with `true` | Not compiled without the `simd` feature; with it, `simd::tests::dispatch_flags_match_the_machine` checks the flag. |
| src/simd/mod.rs neon (line 12) | `!=` to `==` | The line is compiled only for aarch64 with NEON and the `simd` feature, so an x86-64 default build has no such code. |
| src/simd/mod.rs avx2 (line 21) | replace with `false` | Not compiled without the `simd` feature; with it, `dispatch_flags_match_the_machine` checks the flag. |
| src/simd/mod.rs avx2 (line 21) | replace with `true` | Not compiled without the `simd` feature; with it, `scalar_override_disables_both_flags` checks the flag. |
| src/simd/mod.rs avx2 (line 25) | `!=` to `==` | Not compiled without the `simd` feature; with it, `dispatch_flags_match_the_machine` checks the flag. |
| src/simd/mod.rs avx2 (line 26) | `&&` to `\|\|` | Not compiled without the `simd` feature; with it, the scalar-override child test checks the flag. |
| src/simd/mod.rs avx2 (line 27) | `&&` to `\|\|` | Not compiled without the `simd` feature; with it, the scalar-override child test checks the flag. |
| src/simd/mod.rs kernel_name (line 36) | replace with `""` | Not compiled without the `simd` feature (`batch_kernel` then returns `"scalar"` itself); with it, `tests/batch.rs` `kernel_name` checks the name. |
| src/simd/mod.rs kernel_name (line 36) | replace with `"xyzzy"` | Same as the `""` case. |

## Timeouts (over 120 s)

| Location | Mutation | Is there an iteration limit? |
| --- | --- | --- |
| src/golub_welsch.rs gauss_in_place, `j -= 1` (line 147) | `-=` to `/=` | No. `j /= 1` keeps `j`, and after the copy `nodes[j - 1] > x` is still true, so the `while` loop has no limit and runs forever. |
| src/golub_welsch.rs implicit_ql, `m += 1` (line 170) | `+=` to `*=` | No. The `30 * n` sweep limit is outside this inner `while m + 1 < n` loop; with `m *= 1` the index stays at `l` and the loop has no limit when `work[l]` is not negligible. |

The real code of these two loops terminates (`j` falls to 0, `m` rises to `n - 1`); no defect in the real code was found.
