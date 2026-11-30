Not caught before this row: 36; killed by this row: 24 (by analysis, see note); listed as equivalent: 3; unconfirmed: 9.

Note: `cargo mutants` could not be run on the machine of this row, so no mutant was run. The 24 killed mutants are those whose changed value must change a result that a new test checks. The 9 unconfirmed mutants may or may not be equivalent and need a run of the command of the row.

## Equivalent

| Location | Mutation | Reason |
|---|---|---|
| src/recurrence.rs line 70 (coefficients) | `T::TWO * T::TWO` to `T::TWO + T::TWO` | Both give exactly 4 in binary floating point. |
| src/gauss_lobatto.rs line 64 (gauss_lobatto_legendre) | `\|\|` to `&&` | The start values are cosines inside (-1, 1) and Newton steps stay inside, so the `break` branch is not reached for any valid order. |
| src/gauss_lobatto.rs line 130 (gauss_radau_legendre) | `\|\|` to `&&` | Same reason: the start values are inside (-1, 1) and the Newton step does not leave the interval. |

## Unconfirmed (no test known to tell them apart)

| Location | Mutation | Reason |
|---|---|---|
| src/discrete.rs line 162 (lanczos) | `+` to `*`; `<` to `<=` | Both run the rotation step for `j = m - 1`, where `off[j + 1]` is 0; only the sign of the last off-diagonal can change. |
| src/gauss_legendre.rs line 50 (gauss_legendre) | `*` to `/` | The tolerance grows for small `abs(x)`, but Newton convergence is quadratic, so the bits are probably equal. |
| src/gauss_lobatto.rs line 61 (gauss_lobatto_legendre) | `*` to `+` (two places) | `dp` is 0 at the root, so the changed second derivative has no effect on the fixed point. |
| src/gauss_lobatto.rs line 128 (gauss_radau_legendre) | `-` to `+`; `/` to `*`; `+` to `*`; `+` to `-` | The step is 0 where `p + pn` is 0, so the derivative term changes only the speed of convergence. |
