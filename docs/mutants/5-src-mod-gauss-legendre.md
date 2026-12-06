Mutants not caught before this row: 18; killed by this row: 9 (the Lobatto one by hand-mutation; the kernel and x86-64 simd ones by reasoning); listed as equivalent: 6, plus 3 NEON mutants that only an aarch64 run can test (cargo-mutants was not run on this machine).

| Location | Mutation | Why no test can tell it apart |
| --- | --- | --- |
| src/batch.rs eval_batch, `done & (1_u64 << i) == 0` | `&` to `\|` | `done \| mask` is never 0, so every lane takes `recur::value`, which runs the same finite-case arithmetic as the kernel step, so the bits are equal. |
| src/discrete.rs lanczos, `if j + 1 < m` | `<` to `<=` | At `j = m - 1` the entry `off[m]` is still zero after `copy_within`, so the bulge is zero and only the sign of `off[j]` can change, which `beta` squares away. |
| src/discrete.rs lanczos, `if j + 1 < m` | `+` to `*` | `j * 1 < m` is true for every `j < m`, so it acts as the `<=` case above. |
| src/gauss_legendre.rs gauss_legendre, `n - 1 - i` | `-` to `+` (col 29) | The middle node is then found by Newton from a seed near zero, and for the odd function the first step gives exactly +0 (tested for n = 1 to 21 in f32 and f64). |
| src/gauss_legendre.rs gauss_legendre, `n - 1 - i` | `-` to `/` (col 29) | `n / 1 - i == i` is false in the loop range, so it acts as the `+` case above. |
| src/gauss_legendre.rs gauss_legendre, `n - 1 - i` | `-` to `+` (col 33) | `n - 1 + i == i` is false in the loop range, so it acts as the `+` case above. |
| src/simd/mod.rs neon, `!=` to `==` (line 12) | `!=` to `==` | The line is compiled only for aarch64 with NEON; this x86-64 machine cannot run it, and the new test `dispatch_flags_match_the_machine` plus the child test check it on aarch64. |
| src/simd/mod.rs neon | replace with `true` / `false` | Same: tested on aarch64 only by `dispatch_flags_match_the_machine`; on x86-64 the `false` result is the real one, so the `false` mutant is equal there. |

Killed by new tests: `recurrence_step` `*` to `/` (kernel.rs test `recurrence_step_uses_the_product_c_times_previous`); `interior_newton` `||` to `&&` (gauss_lobatto.rs test `step_leaving_the_open_interval_is_rejected`); avx2 and kernel_name constants and `&&` to `||` (simd tests `dispatch_flags_match_the_machine` and `scalar_override_disables_both_flags`).

Review follow-up validation: cargo-mutants 27.1.0 with `--features simd -- --lib simd::tests` tested 10 mutations: 8 caught and 2 missed (`neon` replaced with `false`, and its `!=` replaced with `==`), both covered by the target-dependent entries above. The native test and the aarch64 QEMU test both pass; the scalar-override child now uses the same aarch64 runner as its parent. The broad default-feature sweep was stopped after its baseline and first missed SIMD mutation because that command does not compile the SIMD module.

The review follow-up gate, `RUSTUP_TOOLCHAIN=1.100.1 nice -n 10 tools/gate.sh`, exited 0 with final line `GATE GREEN`, including the aarch64 QEMU unit and batch tests.
