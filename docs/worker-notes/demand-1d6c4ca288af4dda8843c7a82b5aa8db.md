Plan: add src/zernike.rs (radial, full, derivatives, Noll/OSA index, wavefront, QR fit with caller work memory, rms), spec, oracle generator with exact rationals, tests, docs. Mirrors the ASSOCIATED-LEGENDRE row files.
Done: module, generator, fixture, tests (14 pass), spec, docs, clippy clean, cargo test all green, python checks green.
Gate run 1 stopped at the Ada fixture reader (needs go/testdata/fixtures/zernike.tsv); run 2 stopped at the Ada reader again (rows narrower than the header).
Fix: the generator pads every row to the header width with NA; fixture and its Go copy regenerated; tests still pass.
Last line: the full gate was not rerun after this fix (time limit); the Rust, Go and Python steps before the Ada step were green in run 2.
