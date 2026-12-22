#!/usr/bin/env bash
# Install prerequisites here; the gate itself stays offline.
# Ubuntu supplies bash, awk, basename, cmp, cp, diff, dirname, env, find, git,
# grep, mkdir, mktemp, nice, rm, sed, sort, tail and tar.
# The workflows select Rust 1.100.1, Node 22.22.1 and Go 1.26.11.
# Rust supplies cargo, rustfmt and clippy. No cargo plugin is needed.
# Python supplies its standard library. pip and venv are also needed.
set -euo pipefail
cd "$(dirname "$0")/../.."
sudo apt-get update
sudo apt-get install -y gnat gprbuild libaunit-dev alire build-essential clang-tidy cppcheck gcc-aarch64-linux-gnu libc6-dev-arm64-cross python3-dev python3-pip python3-venv qemu-user perl cpanminus octave octave-dev gcc-mingw-w64-x86-64 wine openjdk-25-jdk
export PATH="$HOME/perl5/bin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cpanm --notest --local-lib="$HOME/perl5" Perl::Tidy@20260826 Perl::Critic@1.156 FFI::Platypus@2.12 Test2::Suite@0.000162
alr -n install --prefix="$HOME/.local" gnatformat gnatcheck gnatprove
rustup component add rustfmt clippy
rustup target add aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-audit --no-fund --save-exact typescript@5.9.3 eslint@9.39.5 prettier@3.10.1 typescript-eslint@8.74.0 @types/node@22.20.7
# The early JavaScript steps also need tsc on PATH.
echo "$JS_TOOLS/node_modules/.bin" >> "$GITHUB_PATH"
python3 -m pip install --user --break-system-packages ruff==0.17.6 maturin==1.16.0 pytest==9.2.0 setuptools==78.1.1 wheel==0.46.3 miss-hit==0.9.44
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
# The root lockfile covers capi/ and wasm/. The pyo3 crate has its own lockfile.
cargo fetch --locked --manifest-path Cargo.toml
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
