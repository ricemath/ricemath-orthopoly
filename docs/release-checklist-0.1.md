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

## crates.io package

The `include` key of `Cargo.toml` now sets the package. The list above is from before it was added.

Output line of the gate step `crates.io package: file list and size`:

    crates.io package: 80 files, archive 742755 bytes

Extra paths in `include` (the tuple `EXTRA` of the gate step): none. No test of the crate's functions
reads a file outside `src/`, `tests/` and `examples/`.

Left out of the package (`"!/tests/<file>.rs"` entries at the end of `include`). Each is a test of the
repository, not of the crate's functions; each fails in the packed copy:

- `tests/benchmarks_doc.rs`: reads `docs/benchmarks.md` and `benches/batch.rs`.
- `tests/doc_examples.rs`: reads `docs/guide/`, `docs/metadata.toml`, and checks the links of `README.md`
  to `capi/`, `wasm/` and the other language folders.
- `tests/oracle_density.rs`: runs `tools/oracle/gen_fixtures.py`.
- `tests/sverif.rs`: reads `docs/sverif/`, `capi/`, `wasm/`, `go/`, `python/`, `perl/`, `matlab/`, and
  parses the `[dependencies]` table of `Cargo.toml`, which cargo rewrites in the package.
- `tests/validation_pages.rs`: reads `spec/`, `docs/validation/` and `docs/validation-report.json`.

The gate step `cargo test` still runs these tests in the repository.

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io, crate `ricemath-orthopoly`, Settings, Trusted Publishing: add GitHub repository
   `ricemath/ricemath-orthopoly-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository Settings, Environments: add the environment `crates-io` with required reviewers.
3. Later versions: set the version in `Cargo.toml`, merge, and push the tag `v<version>`.

Proof, run once (not a gate step):

- `cargo package --allow-dirty --offline`, last line:
  ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 3.59s``
- `cargo test --offline` in a copy of `target/package/ricemath-orthopoly-0.1.0/` in a temporary folder
  outside the repository: exit 0, 27 test targets with `test result: ok`, no failure. Last line:
  `all doctests ran in 1.04s; merged doctests compilation took 0.97s`
