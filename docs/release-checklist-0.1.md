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

    crates.io package: 165 files, archive 882794 bytes

Extra paths in `include` (also in the tuple `EXTRA` of the gate step), with the test that reads each:

- `benches/batch.rs`, `docs/benchmarks.md`: `tests/benchmarks_doc.rs`.
- `docs/metadata.toml`, `docs/guide/**`: `tests/doc_examples.rs` (`search_metadata_limits_and_terms`,
  `guide_pages_have_sections_and_executed_blocks`, `readme_and_guide_links_resolve`).
- `PLAN.md`, `docs/c-api.md`, `docs/excel.md`, `docs/excel-xll.md`, `docs/go.md`, `docs/matlab.md`,
  `docs/perl.md`, `docs/platforms.md`, `docs/python.md`, `docs/wasm.md`, `go/go.mod`,
  `excel/package.json`, `excel-xll/src/xll_abi.h`: link targets of `README.md` and `docs/guide/`,
  checked by `readme_and_guide_links_resolve` in `tests/doc_examples.rs` (one file for each linked folder).
- `docs/sverif/report.md`, `capi/include/ricemath_orthopoly.h`, `capi/tests/replay.rs`,
  `wasm/tests/replay.mjs`, `go/cgo/orthopolycgo_test.go`, `go/eval_test.go`, `go/recurrence_test.go`,
  `go/rules_test.go`, `go/gauss_classical_test.go`, `go/golub_welsch_test.go`, `go/discrete_test.go`,
  `python/tests/test_replay.py`, `python/pyo3/tests/test_replay.py`, `perl/t/02-part2.t`,
  `perl/t/03-part3.t`, `matlab/tests/test_replay.m`: `tests/sverif.rs`
  (`binding_replays_have_inventory_guards_and_named_gaps`, `public_item_docs_match_audit`).
- `spec/**`, `docs/validation/**`, `docs/validation-report.json`: `tests/validation_pages.rs`.
- `tools/oracle/gen_fixtures.py`: `tests/oracle_density.rs`.

Cargo leaves out each folder that has its own `Cargo.toml` (`capi/`, `wasm/`, `python/pyo3/`), so the
`capi/`, `wasm/` and `python/pyo3/` paths above are not in the package.

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io, crate `ricemath-orthopoly`, Settings, Trusted Publishing: add GitHub repository
   `ricemath/ricemath-orthopoly-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository Settings, Environments: add the environment `crates-io` with required reviewers.
3. Later versions: set the version in `Cargo.toml`, merge, and push the tag `v<version>`.

Proof, run once (not a gate step):

- `cargo package --allow-dirty --offline`, last line:
  ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.46s``
- `cargo test --offline` in a copy of `target/package/ricemath-orthopoly-0.1.0/` outside the
  repository, last lines: `error: 2 targets failed:` (`--test doc_examples`, `--test sverif`).
  Three tests fail and the `include` key cannot correct them:
  - `readme_and_guide_links_resolve`: `README.md` links to `capi/` and `wasm/`, which cargo leaves out.
  - `binding_replays_have_inventory_guards_and_named_gaps`: it reads `capi/include/ricemath_orthopoly.h`.
  - `core_sources_allocate_nothing_and_confine_unsafe`: it reads the `[dependencies]` table of
    `Cargo.toml`, and cargo writes a normalized `Cargo.toml` (`[dependencies.libm]`) in the package.
  These need an owner decision (see `NEEDS_OWNER.json`).
