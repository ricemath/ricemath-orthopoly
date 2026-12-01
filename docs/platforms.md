# Platforms

## Release CI: how to run

The `release-ci` workflow runs only on a pushed version tag matching `v*` or
when started by hand. To start it by hand, use
`gh workflow run release-ci.yml --ref <branch>` or select **Run workflow** on
the workflow's Actions page.

The jobs are:

- `gate`: `ubuntu-latest`, running `tools/gate.sh` with Rust clippy and rustfmt,
  the `thumbv7em-none-eabihf` and `wasm32-unknown-unknown` targets, and Node 22.
  Optional tools that are absent keep the gate's own `SKIPPED` path.
- `native`: `macos-latest` (Apple arm64), `windows-latest` (x86_64 MSVC), and
  `ubuntu-24.04-arm` (Linux aarch64). Each runs the workspace release tests and
  builds and runs the C smoke test when `capi/tests/smoke.c` exists.
- `emulated`: `ubuntu-latest`, using cross-rs with QEMU user emulation in its
  Docker images for `s390x-unknown-linux-gnu` (big-endian) and
  `riscv64gc-unknown-linux-gnu`. Each runs the root crate's release tests,
  including the fixture replay with the spec tolerances.

Runner minutes for macOS, Windows and arm runners count against the account
in a private repository. The local `tools/gate.sh` remains the check for every
change. No job publishes a package or creates a release.

The result table of each run is added to this page by hand after the run.
