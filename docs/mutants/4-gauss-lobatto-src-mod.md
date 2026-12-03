Previously uncaught: 23; killed: 14; equivalent: 7; target-inactive pending NEON execution: 2.

The seven tests in `tests/mutants_4_gauss_lobatto_src_mod.rs` check diagnostics,
fresh-process dispatch with and without a scalar override, exact small rules,
selected independently generated oracle bits, and nonfinite first Newton steps.
The endpoint guard check runs in a child with a three-second deadline so a
mutated guard cannot turn a prompt error into an unbounded test.
The fifteenth-degree Legendre check evaluates the exact integer polynomial at
rounding midpoints with two-component arithmetic; it does not repeat Newton's method.
No production source or fixture changes are required.

Locations below are the production locations supplied in the packet; they have not moved.

| Location | Mutation | Result and checkable reason |
|---|---|---|
| `src/batch.rs:29:9` | Display returns `Ok(Default::default())` | Killed: `batch_error_display_keeps_lengths_lane_and_cause` requires lengths, lane and cause in the rendered text. |
| `src/batch.rs:114:29` | `&` to `\|` | Equivalent: OR always selects scalar recomputation, which has the same arithmetic order and overflow sign handling as the bit-preserving batch kernel. |
| `src/discrete.rs:199:18` | `+` to `*` | Equivalent for specified outputs: `j * 1 < m` adds only the final rotation against the zero `off[m]`, changing at most a workspace sign that is squared into beta. |
| `src/discrete.rs:199:22` | `<` to `<=` | Equivalent for specified outputs: the extra final rotation sees zero `off[m]`, leaves diagonal entries unchanged and replaces the last off-diagonal entry by its absolute value before squaring. |
| `src/gauss_legendre.rs:57:29` | `-` to `+` | Equivalent: it disables the explicit central-node shortcut, but Newton reaches the same zero root and the final central write is positive zero. |
| `src/gauss_legendre.rs:57:29` | `-` to `/` | Equivalent: division by one disables the central shortcut, while Newton still reaches zero and the final central write overwrites its reflected negative zero. |
| `src/gauss_legendre.rs:57:33` | `-` to `+` | Equivalent: only central-root shortcut selection changes and the ordinary root iteration yields the same central zero and weight. |
| `src/gauss_legendre.rs:69:54` | `*` to `/` | Killed: `legendre_fifteen_node_brackets_exact_polynomial_root` requires a sign change across the rounding interval of an independently evaluated exact polynomial. |
| `src/gauss_lobatto.rs:78:31` | `*` to `+` | Killed: `lobatto_four_nodes_have_the_exact_quadratic_roots` requires the independently computed roots of `15*x*x - 3`. |
| `src/gauss_lobatto.rs:78:35` | `*` to `+` | Killed: the same exact four-point root check rejects the altered derivative arithmetic. |
| `src/gauss_lobatto.rs:81:34` | `\|\|` to `&&` | Killed: `rounded_endpoint_seeds_report_newton_failure` requires prompt `NoConvergence` for a first f32 seed rounded to an endpoint and terminates the child if an altered guard permits a long iteration. |
| `src/gauss_lobatto.rs:158:40` | `-` to `+` | Killed: `radau_selected_nodes_keep_correctly_rounded_oracle_bits` checks independent oracle nodes at orders 5, 8 and 20. |
| `src/gauss_lobatto.rs:158:46` | `/` to `*` | Killed: the same oracle-bit test rejects the altered deflation correction. |
| `src/gauss_lobatto.rs:158:56` | `+` to `*` | Killed: the same oracle-bit test rejects the altered deflation denominator. |
| `src/gauss_lobatto.rs:158:56` | `+` to `-` | Killed: the same oracle-bit test rejects the altered deflation denominator. |
| `src/gauss_lobatto.rs:160:34` | `\|\|` to `&&` | Killed: the f32 rounded-endpoint seed test requires the immediate Newton failure status. |
| `src/gauss_lobatto.rs:174:30` | `-` to `/` | Killed: the oracle-bit test checks the order-5, index-3 weight, distinguishing evaluation of degree `n / 1` from degree `n - 1`. |
| `src/recurrence.rs:122:23` | `*` to `+` | Equivalent: both operands are exactly two, so both operations produce the identical constant four for both float types. |
| `src/simd/mod.rs:8:5` | `neon` returns false | Target-inactive on x86_64, not globally equivalent: `dispatch_override_in_fresh_process` checks native NEON selection when run on an aarch64 NEON target. |
| `src/simd/mod.rs:12:73` | `!=` to `==` | Target-inactive on x86_64, not globally equivalent: that condition is compiled only for aarch64 NEON with std, where the fresh-process scalar and native checks exercise both outcomes. |
| `src/simd/mod.rs:21:5` | `avx2` returns true | Killed: `dispatch_override_in_fresh_process` requires a scalar kernel when the scalar override is set before cache initialization. |
| `src/simd/mod.rs:26:17` | `&&` to `\|\|` | Killed on the AVX2/FMA test CPU: the forced scalar check rejects bypassing the override through the AVX2 detection operand. |
| `src/simd/mod.rs:27:17` | `&&` to `\|\|` | Killed on the AVX2/FMA test CPU: the forced scalar check rejects bypassing the override through the FMA detection operand. |

The Lanczos equivalences refer to alpha, beta and status; workspace contents are
scratch storage with no documented output representation. In each outer iteration,
`off[m]` is zero because the previous iteration never populated that trailing entry.

Validation uses cargo-mutants 27.1.0 with two jobs to respect the repository CPU
limit. The requested broad scan found 495 mutants and was interrupted after its
first result because one mutant took 45 seconds to build and 160 seconds to test.
A bounded rerun selects exactly the 23 supplied survivors and runs the new test
file, retaining all assertions described above. The two NEON-only mutants require
an aarch64 NEON runner; they are explicitly excluded from the equivalence count.

Final survivor rerun: 23 tested in 36 seconds, 14 caught, 9 missed, no timeouts;
the nine misses are the seven specified-output equivalences and two target-inactive
NEON mutations in the table. The rerun passed
`--cargo-arg=--test=mutants_4_gauss_lobatto_src_mod` to restrict both compilation
and execution to this regression suite. Its exit status was 2 because documented
survivors remain. The unmutated suite passed all seven tests in 0.11 seconds.

The repository gate exited 0 with final line `GATE GREEN`. It passed workspace
Rust tests, no-default-features tests, lint checks and the available binding checks;
its cross-target skips include aarch64 NEON. Writable tool caches under `target/`
were supplied through process environment variables because the default staticcheck
cache is read-only. Production source and fixtures remain unchanged.
