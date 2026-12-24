Plan: add src/zernike.rs (radial, full, derivs, Noll/OSA index, wavefront, fit via normal eq + Cholesky w/ caller work memory, rms), spec, oracle generator w/ exact rationals, tests, docs. Mirror ASSOCIATED-LEGENDRE row files.
- 2026-12-24T15:55:07Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-1d6c4ca288af4dda8843c7a82b5aa8db.md.
- 2026-12-24T15:56:08Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-1d6c4ca288af4dda8843c7a82b5aa8db.md.
src/zernike.rs written, lib.rs mod added; next: cargo build, generator, tests, spec, docs
zernike tests pass (12), spec added; now running full cargo test to find registrations needed (sverif, validation_pages, uncertainty-scope, docs)
- 2026-12-24T16:00:11Z launcher: no commit for 60 s; 394 s elapsed. Files changed so far: docs/worker-notes/demand-1d6c4ca288af4dda8843c7a82b5aa8db.md, spec/zernike_polynomials.yaml, src/lib.rs, src/zernike.rs, tests/fixtures/MANIFEST, tests/fixtures/zernike.tsv, tests/zernike.rs, tools/check_specs.py, tools/oracle/gen_zernike.py.
lib clippy clean after rewrite; now test clippy, full cargo test, gate pieces
- 2026-12-24T16:08:15Z launcher: no commit for 60 s; 879 s elapsed. Files changed so far: CHANGELOG.md, docs/expansion/zernike-polynomials-rs.md, docs/pages/functions.md, docs/uncertainty-scope.md, docs/worker-notes/demand-1d6c4ca288af4dda8843c7a82b5aa8db.md, spec/zernike_polynomials.yaml, src/lib.rs, src/zernike.rs, tests/fixtures/MANIFEST, tests/fixtures/zernike.tsv, tests/sverif.rs, tests/validation_pages.rs.
