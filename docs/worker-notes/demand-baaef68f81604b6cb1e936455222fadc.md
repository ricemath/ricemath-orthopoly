# demand-baaef68f notes
Prior attempt fixed tests/sverif.rs only; review failed: no product file changed.
Plan: add the failing inputs (gauss_legendre n=6, gauss_lobatto_legendre n=7) as explicit oracle rows in tools/oracle/, regenerate fixtures, run check_fixtures, keep gate green.
- added EXTRA_GAUSS to tools/oracle/gen_fixtures.py; running generator (date 2026-11-30 kept)
- fixtures regenerated (adds only), check_fixtures ok, sverif 39 pass; running gate
