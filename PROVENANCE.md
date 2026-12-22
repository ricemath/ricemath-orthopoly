# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| NIST DLMF, chapter 18 (18.3, 18.9) and section 3.5 | read 2026-11-29 | public web reference (not code) | text | the recurrences (18.9.1, 18.9.2, Table 18.9.1), the derivative formulas (18.9.15, 18.9.19, 18.9.21, 18.9.23, 18.9.25, 18.9.27), the weights and parameter rules (Table 18.3.1), the Gauss formulas (3.5.18, 3.5.20_1, 3.5.21 to 3.5.28, 3.5.30, 3.5.31) |
| mpmath | 1.3.0 | BSD-3-Clause | documentation | the oracle (route O), imported by `tools/oracle/gen_fixtures.py` |
| scipy (`scipy.special` eval_* and roots_*, `gammaln`) | 1.16.3 | BSD-3-Clause | documentation | route X values and the float32 log-gamma of the tolerance measure; source not read |
| numpy | 2.3.5 | BSD-3-Clause | documentation | the straight float64 and float32 implementations in the generator (tolerance factors) |
| Golub and Welsch 1969; Golub and Van Loan, Matrix Computations; Gautschi 2004; Gragg and Harrod 1984; Clenshaw 1955 | as published | not code | text | the methods of the rows (Golub-Welsch, implicit QL, Stieltjes, Lanczos, Clenshaw); none of them was read for the seed (`read: none`) |
| Rust crate `libm`, `src/math/hypot.rs` and `src/math/hypotf.rs` (musl origin) | 0.2.16 | MIT / Apache-2.0 (crate); MIT (musl) | source, read directly 2026-12-01 | Go port in `go/libm.go` |

The Rust code is written new from the mathematical definitions. No upstream code is ported.

Do not read (owner rule, see `AGENTS.md`): ORTHPOL (ACM TOMS algorithm 726) and any other ACM TOMS code,
Numerical Recipes (any edition, also its code), GSL and any other GPL or LGPL code, the source of Boost. Their
existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
ORTHPOL, of Numerical Recipes or of Boost while writing this repository.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
