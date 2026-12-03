Before: 29 uncaught; killed by this row: 28; equivalent: 1.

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

## Equivalent mutation

| Location | Mutation | Reason |
|---|---|---|
| `gauss_in_place`, line 194 | `nodes[j - 1] > x` → `nodes[j - 1] >= x` | Only ties move additionally, and tied nodes carry the same weight because each weight is recomputed from the same mass and the Christoffel sum at that node. |

## Tests for the original list

| Location | Mutation(s) | Test |
|---|---|---|
| 112:56 | `+` → `*` | `ql_deflates_at_epsilon_times_larger_neighbor` |
| 126:20 | `+=` → `*=` | `ql_subnormal_stagnation_stops_at_sweep_limit` |
| 128:34,39,51 | `+` → `*`; `-` → `+`; `*` → `+`, `/` | `rank_one_ql_preserves_exact_zero_eigenvalues` |
| 130:44; 131:47 | `/` → `*`; `+` → `-` | `rank_one_ql_preserves_exact_zero_eigenvalues` |
| 151:35 | `+` → `*` | `ql_eigenpairs_survive_coefficient_failure`, `ql_three_by_three_eigenvectors_before_refinement` |
| 152:27,36,49,53 | `+` → `*`; `*` → `+`, `/`; `+` → `*`, `-`; `*` → `+`, `/` | QL eigenpair tests before refinement |
| 153:32,45,49 | `*` → `+`, `/`; `-` → `+`, `/`; `*` → `+`, `/` | QL eigenpair tests before refinement |
| 158:38 | `||` → `&&` | `ql_rejects_infinite_node_with_finite_residual` |
| 166:19,24 | `*` → `+`, `/` at either multiplication | QL eigenpair tests before refinement |
| 185:27 | `||` → `&&` | `christoffel_rejects_nonfinite_weight_with_finite_node` |

Locations refer to the production implementation; all internal tests are in its
`#[cfg(test)]` module. The public exact-rule, maximum-finite singleton and weight
underflow tests are in `tests/mutants_3_golub_welsch.rs`.
The two direct internal guard cases bypass public validation deliberately:
the QL matrix has finite entries but its squared off-diagonal is unrepresentable,
and the weight guard receives infinite mass with a finite node. They test the
internal guards without claiming these inputs pass public input validation.

## Verification

Cargo-mutants 27.1.0 checked 57 mutations at the reported production lines with
all seven new internal tests and both focused integration test files: 55 caught,
one unviable, and only the documented line-194 tie comparison missed. All 28
nonequivalent mutations from the original 29 are caught. The original two timeout
sites are audited separately above. New internal tests also pass without default
features, finishing together in less than 0.01 seconds.

The initial unrestricted command was stopped because unrelated SIMD randomized
tests run for every mutation. Subsequent commands use two mutation workers and
two compiler tasks, as required by the repository, and skip SIMD tests during
mutation analysis; the project gate retains the full suite. A scratch copy avoids
a transient race while cargo-mutants copies the code index. The full 162-mutation
Golub–Welsch sweep includes the existing fixture replay tests.

The full 162-mutation sweep completed: **151 caught, 1 missed (line 194 above),
8 unviable, 2 timeouts (lines 116 and 197 above)**. No other MISSED mutation
remains. This run used the fixture replay plus the existing and new focused
integration tests and unit tests, with unrelated SIMD tests skipped.

The initial gate reached Go staticcheck after passing Rust (default and no_std),
ARM emulation, C and WebAssembly checks, then hit a read-only default lint cache.
The unchanged gate is retried with `XDG_CACHE_HOME` under `target/`.
The cache-adjusted continuation passed Go staticcheck and golangci-lint (zero
issues) and reached race tests. The full gate retry and remaining Go/Python
checks had not finished before the session limit; no `GATE GREEN` is claimed.
