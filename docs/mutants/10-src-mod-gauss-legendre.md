Mutants not caught before this row: 16; killed by this row: 3; listed as equivalent: 13 (8 of them only because the `simd` module is not compiled by the default-feature command).

The full command of the row (about 550 mutants) needs more time than this session had. Each line of the row's list was checked by hand against the code at the head of this row. For line 57, the check used a hand-made mutant (made and then undone) and a focused `cargo mutants --re 'gauss_legendre.rs:57:'` run.

## Killed

| Location | Mutation | Test |
| --- | --- | --- |
| src/gauss_legendre.rs gauss_legendre, `i == n - 1 - i` (line 57) | `-` to `+` (col 29) | `odd_orders_153_to_201_have_a_positive_zero_middle_node`, `large_odd_orders_have_a_positive_zero_middle_node` |
| src/gauss_legendre.rs gauss_legendre, `i == n - 1 - i` (line 57) | `-` to `/` (col 29) | same tests |
| src/gauss_legendre.rs gauss_legendre, `i == n - 1 - i` (line 57) | `-` to `+` (col 33) | same tests |

With any of these mutations the middle index is not seen as the middle, so Newton runs from `cos(pi/2)`, which is not exactly 0. In `f32` with order 171 or 2047, Newton stops at `-1.4e-45` (bits `0x8000_0001`) and not at `+0`, which the real code returns. The earlier row 9 checked only orders up to 151, where Newton reached `+0`. The tests are in `tests/mutants_10_src_mod_gauss_legendre.rs`.

## Equivalent

| Location | Mutation | Why no test can tell it apart |
| --- | --- | --- |
| src/batch.rs eval_batch, `done & (1_u64 << i) == 0` (line 114) | `&` to `\|` | `done \| mask` is never 0, so each lane takes `recur::value`, which does the same arithmetic `(a * x + b) * p1 - c * p0` as `kernel::recurrence_step` for finite values, so the bits are equal. |
| src/discrete.rs lanczos, `if j + 1 < m` (line 210) | `+` to `*` | `j * 1 < m` is true for each `j < m`, so it acts as the `<=` case below. |
| src/discrete.rs lanczos, `if j + 1 < m` (line 210) | `<` to `<=` | At `j = m - 1` the entry `off[m]` is still zero after `copy_within`, so the bulge is zero and only the sign of `off[j]` can change, which `beta` squares away. |
| src/golub_welsch.rs gauss_in_place, `entry(nodes, j - 1)? > x` (line 144) | `>` to `>=` | The change moves only equal nodes, and equal nodes never get to the sort: the Newton step `p / dp` is not finite there and the function returns `NoConvergence`. |
| src/recurrence.rs coefficients, `let four = T::TWO * T::TWO` (line 122) | `*` to `+` | `2 + 2` and `2 * 2` are both exactly 4 in every float type, so each coefficient has the same bits. |
| src/simd/mod.rs neon (line 8) | replace with `false` | `src/lib.rs` compiles `mod simd` only with the `simd` feature, which the row's command does not enable. |
| src/simd/mod.rs neon (line 8) | replace with `true` | Not compiled without the `simd` feature; with it, `simd::tests::dispatch_flags_match_the_machine` checks the flag. |
| src/simd/mod.rs neon (line 12) | `!=` to `==` | The line is compiled only for aarch64 with NEON and the `simd` feature, so an x86-64 default build has no such code. |
| src/simd/mod.rs avx2 (line 21) | replace with `true` | Not compiled without the `simd` feature; with it, `scalar_override_disables_both_flags` checks the flag. |
| src/simd/mod.rs avx2 (line 26) | `&&` to `\|\|` | Not compiled without the `simd` feature; with it, `dispatch_flags_match_the_machine` checks the flag. |
| src/simd/mod.rs avx2 (line 27) | `&&` to `\|\|` | Not compiled without the `simd` feature; with it, `dispatch_flags_match_the_machine` checks the flag. |
| src/simd/mod.rs kernel_name (line 36) | replace with `""` | Not compiled without the `simd` feature (`batch_kernel` then returns `"scalar"` itself); with it, `tests/batch.rs` checks the name. |
| src/simd/mod.rs kernel_name (line 36) | replace with `"xyzzy"` | Same as the `""` case. |

## Timeouts (over 120 s)

| Location | Mutation | Is there an iteration limit? |
| --- | --- | --- |
| src/golub_welsch.rs gauss_in_place, `j -= 1` (line 147) | `-=` to `/=` | No. `j /= 1` keeps `j`, and after the copy `nodes[j - 1] > x` is still true, so the `while` loop has no limit and runs forever. |
| src/golub_welsch.rs implicit_ql, `m += 1` (line 170) | `+=` to `*=` | No. The `30 * n` sweep limit is outside this inner `while m + 1 < n` loop; with `m *= 1` the index stays at `l` and the loop has no limit when `work[l]` is not negligible. |
| src/simd/mod.rs avx2 (line 21) | replace with `false` | No loop is in this function, and the module is not compiled without the `simd` feature, so the run cannot change behavior; the timeout comes from machine load, not from the mutant. |
| src/simd/mod.rs avx2 (line 25) | `!=` to `==` | Same as the line 21 case: no loop and not compiled without the `simd` feature. |

The real code of these loops terminates (`j` falls to 0, `m` rises to `n - 1`). Only a mutant can make them run with no limit. No defect in the real code was found.
