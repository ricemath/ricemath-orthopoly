Plan: add src/zernike.rs (radial, full, derivatives, Noll/OSA index, wavefront, QR fit with caller work memory, rms), spec, oracle generator with exact rationals, tests, docs. Mirrors the ASSOCIATED-LEGENDRE row files.
Done: module, generator, fixture, tests (12 pass), spec, docs, clippy clean, cargo test all green, python checks green.
Gate run 1 stopped at the Ada fixture reader: it needs go/testdata/fixtures/zernike.tsv (a copy). Added the copy; gate run 2 started.
Last line: waiting for GATE GREEN of run 2.
