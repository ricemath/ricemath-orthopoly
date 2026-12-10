# Contributing to orthopoly (Go)

## The Go code is a port

The behaviour comes from the Rust crate and from `spec/` in this repository.
A change starts there. Then the Go code follows.

## Test

- In `go/`, run `go test ./...`.
- For everything, run `tools/gate.sh` in the repository root. The last line must be `GATE GREEN`.

## Format and lint

`tools/gate.sh` runs `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`.
The file [.golangci.yml](.golangci.yml) holds the lint settings.

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures` in the repository root.
The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-orthopoly/issues.
