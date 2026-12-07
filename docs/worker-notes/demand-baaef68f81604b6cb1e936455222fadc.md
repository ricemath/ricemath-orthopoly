# demand-baaef68f notes
Prior attempt fixed tests/sverif.rs only; review failed: no product file changed.
Plan: add the failing inputs (gauss_legendre n=6, gauss_lobatto_legendre n=7) as explicit oracle rows in tools/oracle/, regenerate fixtures, run check_fixtures, keep gate green.
- added EXTRA_GAUSS to tools/oracle/gen_fixtures.py; running generator (date 2026-11-30 kept)
- fixtures regenerated (adds only), check_fixtures ok, sverif 39 pass; running gate
- 2026-12-07T17:01:02Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-baaef68f81604b6cb1e936455222fadc.md, tests/fixtures/MANIFEST, tests/fixtures/gauss.tsv, tests/fixtures/gauss_f32.tsv, tests/fixtures/moments.tsv, tests/fixtures/moments_f32.tsv, tools/oracle/gen_fixtures.py.
- updated replay rule counts in tests/gauss_legendre_chebyshev.rs and tests/gauss_lobatto.rs; rerunning gate
- regenerated docs/validation-report.json via example, updated page tables; rerunning gate
