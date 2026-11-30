Not caught before this row: 30. Killed by this row: not measured. Listed as equivalent or unbounded: 30 (unverified).

`cargo mutants` and `cargo test` could not be started in the session that wrote this file (only `tools/gate.sh` ran). The new tests in `tests/mutants_golub_welsch.rs` pass with the real code (`GATE GREEN`). No mutant was run against them. Run the command of the row to count kills; the entries below are reasoning from the code and need that run to confirm.

| Location | Mutation | Reason |
|---|---|---|
| line 79 col 56 | `+` to `*` | Only changes the deflation scale; a late or missed deflation changes the QL path, and Newton refinement (lines 139-149) then converges to the same root. Candidate, not proven. |
| line 93 col 20 | `+=` to `*=` | `sweeps` stays 0, so the limit at line 88 never fires. Only visible when QL does not converge. |
| line 95 cols 34, 39, 51; line 97 col 44; line 98 col 47 | shift formula | The Wilkinson shift only steers the QL iteration. Nodes are refined by 2 Newton steps (line 140), so a different shift gives the same refined nodes. |
| line 118 col 35; lines 119 and 120 (all cols); line 133 cols 19 and 24 | weight recurrence and `mass * z * z` | QL weights are overwritten at line 151 (`*w = mass / sum`) for every index. They have no effect on the result. |
| line 125 col 38 | `\|\|` to `&&` | Needs `nodes[l]` finite and `g` not finite (or the reverse) after one sweep. The overflow test covers only the case where both are non-finite. |
| line 152 cols 27 and 45 | `\|\|` to `&&` | `unrepresentable_weight_is_reported` covers `w <= 0`. Col 27 needs `x` or `w` non-finite with `w > 0`; the `step` check (line 143) and `sum >= 1` exclude it. |
| line 161 col 37 | `>` to `>=` | Equal nodes swap with themselves; the bits are unchanged unless the two weights differ. Not checked. |

## TIMEOUT mutants

| Location | Mutation | Iteration limit? |
|---|---|---|
| line 83 col 19 | `m += 1` to `m *= 1` | No. The `while m + 1 < n` loop (line 78) has no counter. With `m = 0` it exits only on the deflation `break` at line 81, so it can run with no limit. |
| line 164 col 15 | `j -= 1` to `j /= 1` | No. The insertion loop (line 161) ends only when `j` reaches 0 or `nodes[j-1] <= x`. With `j` fixed and `nodes[j-1] > x` it runs with no limit. |
