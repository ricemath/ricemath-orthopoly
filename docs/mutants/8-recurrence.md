Mutants not caught before this row: 1. Killed by this row: 0. Listed as equivalent: 1.

| Location | Mutation | Why it is equal |
|---|---|---|
| src/recurrence.rs line 122 col 23, `coefficients`, `let four = T::TWO * T::TWO` | `*` to `+` | 2 + 2 and 2 * 2 are both exactly 4 in every binary float format (`f32` and `f64`), so `four` has the same bits and every later value is the same. |
