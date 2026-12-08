Mutants not caught before this row: 18; killed by this row: 0; listed as equivalent: 18 (11 of them only because the `simd` module is not compiled by the default-feature command).

cargo-mutants 27.1.0 was started with the command of the row (547 mutants), but the full run needs more time than this session had, so it did not finish here. The run stopped at a 25-minute limit; in the part that ran (110 mutants: 90 caught, 11 missed, 9 unviable, 0 timeouts), the MISSED lines were exactly the eleven `src/simd/mod.rs` entries and `src/batch.rs:114:29` of the table below. Each entry below comes from the list in the row and a check of the code at the head of this row. The new tests in `tests/mutants_9_src_mod_gauss_legendre.rs` add bit-level checks for the middle Gauss-Legendre node of every odd order up to 151 and for Lanczos on a symmetric rule. They pin down the behavior that the equivalence claims below depend on.

## Equivalent

| Location | Mutation | Why no test can tell it apart |
| --- | --- | --- |
| src/batch.rs eval_batch, `done & (1_u64 << i) == 0` (line 114) | `&` to `\|` | `done \| mask` is never 0, so each lane takes `recur::value`, which does the same arithmetic `(a * x + b) * p1 - c * p0` as the scalar kernel step for finite values, so the bits are equal. |
| src/discrete.rs lanczos, `if j + 1 < m` (line 210) | `+` to `*` | `j * 1 < m` is true for each `j < m`, so it acts as the `<=` case below. |
| src/discrete.rs lanczos, `if j + 1 < m` (line 210) | `<` to `<=` | At `j = m - 1` the entry `off[m]` is still zero after `copy_within`, so the bulge is zero and only the sign of `off[j]` can change, which `beta` squares away (witness `lanczos_full_length_matches_the_exact_three_point_recurrence` in `tests/mutants_7_src_mod_gauss_legendre.rs`). |
| src/gauss_legendre.rs gauss_legendre, `i == n - 1 - i` (line 57) | `-` to `+` (col 29) | The middle node is then found by Newton from a seed near zero; for the odd polynomial `x - p / dp` reaches exactly +0 within the 100-step limit, and the weight formula then gets the same `x`, so every bit is equal (checked for each odd order up to 151 by `every_odd_order_middle_node_is_positive_zero_with_mirrored_weights`). |
| src/gauss_legendre.rs gauss_legendre, `i == n - 1 - i` (line 57) | `-` to `/` (col 29) | `n / 1 - i == i` is false in the loop range `i < n.div_ceil(2)`, so it acts as the `+` case above. |
| src/gauss_legendre.rs gauss_legendre, `i == n - 1 - i` (line 57) | `-` to `+` (col 33) | `n - 1 + i == i` is false in the loop range for n > 1 (and for n = 1 it is `i == i`, the real value), so it acts as the `+` case above. |
| src/golub_welsch.rs gauss_in_place, `entry(nodes, j - 1)? > x` (line 144) | `>` to `>=` | The change moves only nodes that are equal, and equal nodes do not get to the sort: the Newton step `p / dp` is not finite there and the function returns `NoConvergence` (witness `nodes_that_round_to_equal_values_are_rejected_before_the_sort` in `tests/mutants_7_src_mod_gauss_legendre.rs`). |
| src/recurrence.rs coefficients, `let four = T::TWO * T::TWO` (line 122) | `*` to `+` | `2 + 2` and `2 * 2` are both exactly 4 in every float type, so each coefficient has the same bits. |
| src/simd/mod.rs neon (line 8) | replace with `false` | The module is compiled only with the `simd` feature, which the default-feature command does not enable; on x86-64 `false` is also the real value. |
| src/simd/mod.rs neon (line 8) | replace with `true` | Not compiled without the `simd` feature; with it, `simd::tests::dispatch_flags_match_the_machine` checks the flag. |
| src/simd/mod.rs neon (line 12) | `!=` to `==` | The line is compiled only for aarch64 with NEON and the `simd` feature, so an x86-64 default build has no such code. |
| src/simd/mod.rs avx2 (line 21) | replace with `false` | Not compiled without the `simd` feature; with it, `dispatch_flags_match_the_machine` checks the flag. |
| src/simd/mod.rs avx2 (line 21) | replace with `true` | Not compiled without the `simd` feature; with it, `scalar_override_disables_both_flags` checks the flag. |
| src/simd/mod.rs avx2 (line 25) | `!=` to `==` | Not compiled without the `simd` feature; with it, `dispatch_flags_match_the_machine` checks the flag. |
| src/simd/mod.rs avx2 (line 26) | `&&` to `\|\|` | Not compiled without the `simd` feature; with it, the scalar-override child test checks the flag. |
| src/simd/mod.rs avx2 (line 27) | `&&` to `\|\|` | Not compiled without the `simd` feature; with it, the scalar-override child test checks the flag. |
| src/simd/mod.rs kernel_name (line 36) | replace with `""` | Not compiled without the `simd` feature (`batch_kernel` then returns `"scalar"` itself); with it, `tests/batch.rs` checks the name. |
| src/simd/mod.rs kernel_name (line 36) | replace with `"xyzzy"` | Same as the `""` case. |

## Timeouts (over 120 s)

| Location | Mutation | Is there an iteration limit? |
| --- | --- | --- |
| src/golub_welsch.rs gauss_in_place, `j -= 1` (line 147) | `-=` to `/=` | No. `j /= 1` keeps `j`, and after the copy `nodes[j - 1] > x` is still true, so the `while` loop has no limit and runs forever. |
| src/golub_welsch.rs implicit_ql, `m += 1` (line 170) | `+=` to `*=` | No. The `30 * n` sweep limit is outside this inner `while m + 1 < n` loop; with `m *= 1` the index stays at `l` and the loop has no limit when `work[l]` is not negligible. |

The real code of these two loops terminates (`j` falls to 0, `m` rises to `n - 1`); no defect in the real code was found.
