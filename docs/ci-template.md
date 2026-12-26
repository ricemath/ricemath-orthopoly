# CI template

This repository holds its own full workflow files. No workflow calls a workflow of another repository.
The workflow templates came from `ricemath/ricemath-roots` at commit
`15fc77b485c44db343662499f8178473234f911f`. The source copies are in
`docs/sources/ci-template/`. This repository now maintains its own workflows.

## Values to change

Each file has one `env` block at the top. Change only these values for another library.

| Name | Value | Files |
| --- | --- | --- |
| `LIB_CRATE` | `ricemath-orthopoly` | `release-ci.yml` |
| `LIB_CAPI_PACKAGE` | `ricemath-orthopoly-capi` | all three |
| `LIB_CAPI_FILE` | `ricemath_orthopoly_capi` | `release-ci.yml`, `c-release.yml` |
| `LIB_HEADER` | `ricemath_orthopoly.h` | `c-release.yml` |
| `LIB_WASM_PACKAGE` | `ricemath-orthopoly-wasm` | `release-ci.yml`, `wheels.yml` |
| `LIB_PYTHON_PACKAGE` | `pyrmathorthopoly` | `release-ci.yml`, `wheels.yml` |
| `LIB_REPLAY_EXAMPLE` | `fixture_results` | `release-ci.yml`, `wheels.yml` |

The `publish` job of `wheels.yml` has fixed text, because PyPI and `tools/gate.sh` check it.
Change its package name and URL by hand.

## Layers a library may lack

- No C library: delete `c-release.yml` and the C steps of `release-ci.yml`.
- No wasm crate: remove `LIB_WASM_PACKAGE` and the replay steps that use it in `wheels.yml`.
- No Python package: delete `wheels.yml`.

## Fixed rules

- Pin each action to a full commit id.
- Do not use `-march=native` or `target-cpu=native`.
- Do not use `macos-13` or `macos-14`.
- Each platform job of `release-ci.yml` tests the core crate from the unpacked `.crate` file (`cargo package`, `tar -xzf`, then `cargo test` in that folder); the emulated job sets `CROSS_CONFIG` to `.github/cross.toml`.
- Line ends stay LF: the `GIT_CONFIG_*` values in `env` set `core.autocrlf` and `core.eol` before the checkout.

## crates.io

`release.yml` publishes the crate by trusted publishing. It uses no stored token.
The job `check` runs the tests and a package check. The job `publish-crate` runs only for a pushed `v*` tag.

Values to change in the `env` block of `release.yml`:

- `LIB_CRATE_INDEX_PATH`: the crates.io index path of the crate, for example `ri/ce/ricemath-orthopoly`.
- `LIB_TOOLCHAIN`: the pinned Rust toolchain.

Steps the owner does by hand:

1. Create the GitHub environment `crates-io` in the repository settings.
2. On crates.io, open the crate settings, then Trusted Publishing. Add this repository, the workflow file `release.yml` and the environment `crates-io`.
3. Push one `v*` tag. The publish runs without the token.
4. After that run works, delete the repository secret `CARGO_REGISTRY_TOKEN`.

The wheel tests use `python/tests/test_replay.py` and `target/fixture_results.tsv`.
They check the installed pyo3 backend outside the source directory.
The PyPI publish job keeps its existing package checks and environment.
