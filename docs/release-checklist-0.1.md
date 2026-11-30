# Release 0.1.0 checklist

Release 0.1.0 is ready for the owner. Nothing has been published. These steps are for the owner;
the preparation task does not publish, push or create a tag.

1. Remove `publish = false` from `Cargo.toml` when ready for the first publication.
2. Run `tools/gate.sh` and require its final line to be `GATE GREEN`.
3. Run `cargo package --offline --locked --list` and review the files to be shipped.
4. Run `cargo publish --dry-run` and review the result.
5. Run `cargo publish`.
6. Tag the published release `v0.1.0`.

## Package file list

The following files are the output of `cargo package --offline --locked --list --allow-dirty`
for this prepared checkout. Both `tests/fixtures/` and `tools/` are included, as shown below.
Cargo adds `.cargo_vcs_info.json` and the normalized manifest; `Cargo.toml.orig` preserves the original.
The required worker notes are included too. Review this list again before publishing.

- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-1c7b7259d8264953b7535d22097e368a.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/chebyshev_series.yaml`
- `spec/chebyshev_t.yaml`
- `spec/chebyshev_u.yaml`
- `spec/gauss_chebyshev.yaml`
- `spec/gauss_from_recurrence.yaml`
- `spec/gauss_gegenbauer.yaml`
- `spec/gauss_hermite.yaml`
- `spec/gauss_jacobi.yaml`
- `spec/gauss_laguerre.yaml`
- `spec/gauss_legendre.yaml`
- `spec/gauss_lobatto.yaml`
- `spec/gegenbauer_c.yaml`
- `spec/gen_laguerre_l.yaml`
- `spec/hermite_h.yaml`
- `spec/hermite_he.yaml`
- `spec/jacobi_p.yaml`
- `spec/laguerre_l.yaml`
- `spec/lanczos.yaml`
- `spec/legendre_p.yaml`
- `spec/legendre_series.yaml`
- `spec/recurrence_coefficients.yaml`
- `spec/stieltjes.yaml`
- `src/chebyshev.rs`
- `src/discrete.rs`
- `src/error.rs`
- `src/family.rs`
- `src/float.rs`
- `src/gauss_chebyshev.rs`
- `src/gauss_classical.rs`
- `src/gauss_legendre.rs`
- `src/gauss_lobatto.rs`
- `src/gegenbauer.rs`
- `src/golub_welsch.rs`
- `src/hermite.rs`
- `src/jacobi.rs`
- `src/laguerre.rs`
- `src/legendre.rs`
- `src/lib.rs`
- `src/recur.rs`
- `src/recurrence.rs`
- `src/series.rs`
- `tests/chebyshev.rs`
- `tests/common/eval.rs`
- `tests/common/gauss.rs`
- `tests/common/mod.rs`
- `tests/common/tables.rs`
- `tests/discrete.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/discrete.tsv`
- `tests/fixtures/discrete_f32.tsv`
- `tests/fixtures/eval.tsv`
- `tests/fixtures/eval_f32.tsv`
- `tests/fixtures/gauss.tsv`
- `tests/fixtures/gauss_f32.tsv`
- `tests/fixtures/moments.tsv`
- `tests/fixtures/moments_f32.tsv`
- `tests/fixtures/recurrence.tsv`
- `tests/fixtures/recurrence_f32.tsv`
- `tests/fixtures/series.tsv`
- `tests/fixtures/series_f32.tsv`
- `tests/fixtures.rs`
- `tests/gauss_classical.rs`
- `tests/gauss_legendre_chebyshev.rs`
- `tests/gauss_lobatto.rs`
- `tests/gegenbauer_jacobi.rs`
- `tests/golub_welsch.rs`
- `tests/hermite.rs`
- `tests/laguerre.rs`
- `tests/legendre.rs`
- `tests/recurrence.rs`
- `tests/replay_guard.rs`
- `tests/series.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/oracle/README.md`
- `tools/oracle/families.py`
- `tools/oracle/gen_fixtures.py`
