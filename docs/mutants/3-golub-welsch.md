Before: 29 uncaught; killed by this row: verification pending; equivalent: verification pending.

The tests use exact two- and three-dimensional symmetric matrices, their spectral
masses, an exact epsilon deflation boundary, and a subnormal stagnation case.
A coefficient-source error exposes the QL eigensystem before Newton refinement
and Christoffel weights replace it; this also checks propagation and call count.

## Timeout audit

| Location | Mutation | Loop bound |
|---|---|---|
| `gauss_in_place`, line 116 | `m += 1` → `m *= 1` | No bound: at `m = 0` the scan does not advance, and it runs before the sweep counter is checked. |
| `gauss_in_place`, line 197 | `j -= 1` → `j /= 1` | No bound: insertion sorting no longer decreases `j`, and the QL sweep limit does not cover this loop. |

Both changes can make an unlimited loop; production code is unchanged.
The original scan advances to `n - 1`, and original sorting decreases `j` to zero.
The sweep-counter test uses a one-second watchdog to fail promptly if a mutation
removes the effective QL iteration budget.
