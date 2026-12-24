Plan: add src/zernike.rs (radial, full, derivatives, Noll/OSA index, wavefront, QR fit with caller work memory, rms), spec, oracle generator with exact rationals, tests, docs. Mirrors the ASSOCIATED-LEGENDRE row files.
Done: module, generator, fixture, tests (12 pass), spec, docs, clippy clean, cargo test all green, python checks green.
Gate run 1 stopped at the Ada fixture reader: it needs go/testdata/fixtures/zernike.tsv (a copy). Added the copy; gate run 2 started.
Last line: waiting for GATE GREEN of run 2.
- 2026-12-24T16:19:21Z launcher: no commit for 60 s; 1544 s elapsed. Files changed so far: CHANGELOG.md, docs/expansion/zernike-polynomials-rs.md, docs/pages/functions.md, docs/uncertainty-scope.md, docs/worker-notes/demand-1d6c4ca288af4dda8843c7a82b5aa8db.md, go/testdata/fixtures/zernike.tsv, spec/zernike_polynomials.yaml, src/lib.rs, src/zernike.rs, tests/fixtures/MANIFEST, tests/fixtures/zernike.tsv, tests/sverif.rs.
