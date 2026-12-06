Mutants not caught before this row: 2. Killed by this row: 0. Listed as equivalent: 2 (cargo-mutants was not run on this machine; found by reading the code).

| Location | Mutation | Why it is equal |
|---|---|---|
| src/recurrence.rs `coefficients`, `let four = T::TWO * T::TWO` | `*` to `+` | 2 + 2 and 2 * 2 are both exactly 4 in every binary float format, so `four` has the same bits. |
| src/golub_welsch.rs `gauss_in_place`, insertion sort `entry(nodes, j - 1)? > x` | `>` to `>=` | The two differ only for equal nodes, and a Jacobi matrix with positive off-diagonals has simple eigenvalues, so the refined nodes are distinct. |

## Timeouts

Line numbers in the task list were from an older commit; places found by function and operator.

- `sweeps += 1` to `*= 1` style change in `implicit_ql` (called by `gauss_in_place`): `sweeps` stays 0, so the check `sweeps == 30 * n` never fires. The outer `loop` then has no iteration limit that stops it; it ends only when the off-diagonals converge. Input is checked finite and positive, so real input converges, but the limit is lost. Code not changed in this row.
- `j -= 1` to `/= 1` in the insertion sort of `gauss_in_place`: `j` never falls, the `while` has no limit and the body writes the same cells for ever whenever `nodes[j - 1] > x`. This is a loop with no iteration limit under the mutation. Location: src/golub_welsch.rs, the `while j > 0 && ...` loop. Code not changed in this row.

The new tests (`tests/mutants_6_golub_welsch_recurrence.rs`) pin sorted output and exact table values; they do not kill the two equivalent mutants.
