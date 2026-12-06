#!/usr/bin/env bash
# Install prerequisites here; the gate itself stays offline.
set -euo pipefail
cd "$(dirname "$0")/../.."
sudo apt-get update
sudo apt-get install -y build-essential clang-tidy cppcheck gcc-aarch64-linux-gnu libc6-dev-arm64-cross python3-dev qemu-user perl cpanminus libperl-critic-perl perltidy libtest2-suite-perl
cpanm --notest --local-lib="$HOME/perl5" FFI::Platypus@2.08
rustup component add rustfmt clippy
rustup target add aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages ruff==0.17.6 maturin==1.16.0 pytest==9.2.0
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin"
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
