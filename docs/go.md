# Go package orthopoly

The Go module in `go/` is a pure Go port of every public routine of the Rust crate.
It uses the Go standard library only. The module is not published.

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Module, errors, type set `Float`, evaluation core | done |
| 2 | Legendre and Chebyshev | done |
| 3 | Hermite, Laguerre, Gegenbauer, Jacobi, series | done |
| 4 | Recurrence coefficients and tables | done |
| 5 | Gauss rules and Golub-Welsch | done |
| 6 | Gauss-Legendre, Lobatto, Radau, Chebyshev and classical rules | done |
| 7 | Stieltjes and Lanczos | done |
| 8 | This document, the checked example and the README section | done |
| 9 | cgo package over `capi/` | done |

## Use

- Module path: `github.com/ricemath/ricemath-orthopoly-rust/go`. Package name: `orthopoly`.
- Go 1.24 or newer. Standard library only: no `require` line and no `go.sum`.
- The module is not published. Use it from a clone with a `replace` line in your `go.mod`:

```text
require github.com/ricemath/ricemath-orthopoly-rust/go v0.0.0
replace github.com/ricemath/ricemath-orthopoly-rust/go => ../ricemath-orthopoly-rust/go
```

## API

Every routine is generic over the type set `Float` (`float32` and `float64`).
Orders are `int`. A negative order is an `InvalidInputError`. Slices of the caller are filled as in
the Rust. Rust names in snake_case become Go names in CamelCase; the table lists each group.

| Rust | Go |
| --- | --- |
| `legendre_p`, `_with_derivative`, `_all` | `LegendreP`, `LegendrePWithDerivative`, `LegendrePAll` |
| `chebyshev_t`, `_with_derivative`, `_all` | `ChebyshevT`, `ChebyshevTWithDerivative`, `ChebyshevTAll` |
| `chebyshev_u`, `_with_derivative`, `_all` | `ChebyshevU`, `ChebyshevUWithDerivative`, `ChebyshevUAll` |
| `hermite_h`, `_with_derivative`, `_all` | `HermiteH`, `HermiteHWithDerivative`, `HermiteHAll` |
| `hermite_he`, `_with_derivative`, `_all` | `HermiteHe`, `HermiteHeWithDerivative`, `HermiteHeAll` |
| `laguerre_l`, `_with_derivative`, `_all` | `LaguerreL`, `LaguerreLWithDerivative`, `LaguerreLAll` |
| `gen_laguerre_l`, `_with_derivative`, `_all` | `GenLaguerreL`, `GenLaguerreLWithDerivative`, `GenLaguerreLAll` |
| `gegenbauer_c`, `_with_derivative`, `_all` | `GegenbauerC`, `GegenbauerCWithDerivative`, `GegenbauerCAll` |
| `jacobi_p`, `_with_derivative`, `_all` | `JacobiP`, `JacobiPWithDerivative`, `JacobiPAll` |
| `chebyshev_series`, `legendre_series` | `ChebyshevSeries`, `LegendreSeries` |
| `recurrence_coefficients`, `recurrence_table` | `RecurrenceCoefficients`, `RecurrenceTable` |
| `gauss_from_recurrence` | `GaussFromRecurrence` |
| `gauss_legendre`, `gauss_lobatto_legendre`, `gauss_radau_legendre` | `GaussLegendre`, `GaussLobattoLegendre`, `GaussRadauLegendre` |
| `gauss_chebyshev_t`, `gauss_chebyshev_u` | `GaussChebyshevT`, `GaussChebyshevU` |
| `gauss_hermite`, `gauss_hermite_e` | `GaussHermite`, `GaussHermiteE` |
| `gauss_laguerre`, `gauss_gen_laguerre` | `GaussLaguerre`, `GaussGenLaguerre` |
| `gauss_gegenbauer`, `gauss_jacobi` | `GaussGegenbauer`, `GaussJacobi` |
| `stieltjes`, `lanczos` | `Stieltjes`, `Lanczos` |
| `Family` variants | `Family[T]` with `Legendre`, `ChebyshevFirst`, `ChebyshevSecond`, `HermitePhysicists`, `HermiteProbabilists`, `Laguerre`, `Gegenbauer`, `Jacobi` |
| `Error` variants | `InvalidInputError`, `OrderTooLargeError`, `LengthMismatchError`, `EmptySliceError`, `NoConvergenceError` |
| `MAX_ORDER` | `MaxOrder` |

## Errors

Each error type has a sentinel for `errors.Is`: `ErrInvalidInput`, `ErrOrderTooLarge`,
`ErrLengthMismatch`, `ErrEmptySlice`, `ErrNoConvergence`. Use `errors.As` with a pointer to the
error type to read its fields. The texts are those of the Rust `Display`:

| Type | Text |
| --- | --- |
| `InvalidInputError` | `invalid input <name>: <reason>` |
| `OrderTooLargeError` | `<name> = <value> is above the limit <max>` |
| `LengthMismatchError` | `slice <name> has length <found>, it must have length <expected>` |
| `EmptySliceError` | `slice <name> is empty` |
| `NoConvergenceError` | `no convergence: <reason>` |

## Results and bits

Bit-identical to the Rust: the polynomial values, derivatives and fill forms, the series,
`GaussFromRecurrence`, and `Stieltjes` and `Lanczos` from the same inputs. They use only IEEE
operations, `sqrt` and `hypot`. `math.Hypot` differs from libm, so `go/libm.go` ports `hypot` (and `hypotf`)
from libm 0.2.16.

Not guaranteed bit-identical:

- The Gauss-Chebyshev nodes and the Gauss-Legendre, Lobatto and Radau rules (libm `cos` and `sin`
  against Go `math`).
- `RecurrenceCoefficients`, `RecurrenceTable` and the six classical rules, where `beta_0` or a
  normalization uses `exp`, `ln` or `lgamma` (Go `math`).

These agree within the fixture tolerances. Products that feed a sum are written `T(x*y) + z`, so
no architecture fuses them into an FMA.

## Tests

The Go tests replay `eval`, `gauss`, `moments`, `recurrence`, `series` and `discrete` of
`tests/fixtures/` for both types, with the checks of their headers. The Go steps of `tools/gate.sh`:

```text
gofumpt -l and goimports -l (print nothing)
go vet ./...
staticcheck ./...
golangci-lint run ./...   (with go/.golangci.yml)
go test -race ./...
go build for linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x (big-endian)
```

## Example

The code of `go/example_test.go` (functions `ExampleGaussLegendre` and `Example_errors`).
A Go test keeps this text equal to the file.

```go
nodes := make([]float64, 5)
weights := make([]float64, 5)
if err := orthopoly.GaussLegendre(nodes, weights); err != nil {
panic(err)
}
integral := 0.0
for i, x := range nodes {
fmt.Printf("%.12g %.12g\n", x, weights[i])
integral += weights[i] * math.Pow(x, 8)
}
fmt.Printf("integral of x^8 on [-1, 1]: %.12g\n", integral)
```

```go
_, err := orthopoly.HermiteH(orthopoly.MaxOrder+1, 0.5)
var big *orthopoly.OrderTooLargeError
fmt.Println(errors.Is(err, orthopoly.ErrOrderTooLarge), errors.As(err, &big))
fmt.Println(big.Name, big.Value, big.Max)
fmt.Println(err)
```

<!-- expected output of go/example_test.go -->
```text
-0.906179845939 0.236926885056
-0.538469310106 0.478628670499
0 0.568888888889
0.538469310106 0.478628670499
0.906179845939 0.236926885056
integral of x^8 on [-1, 1]: 0.222222222222
true true
n 1048577 1048576
n = 1048577 is above the limit 1048576
```

## cgo package

The optional package `orthopolycgo` has import path
`github.com/ricemath/ricemath-orthopoly-rust/go/cgo`. Build the static library from the
repository root before building or testing the package:

```sh
cargo build --release -p ricemath-orthopoly-capi
cd go
go test -race ./cgo/
go test -run '^$' -bench . -benchtime 1x ./cgo/
```

It requires cgo and a C compiler. With `CGO_ENABLED=0`, only the package comment is
built; the pure Go API remains available, including the five cross targets in the gate.
The cgo linker flags target the Linux static library and its `dl`, `pthread` and `m` libraries.

The wrappers are `GaussLegendre`, `GaussChebyshevT`, `GaussChebyshevU`,
`GaussLobattoLegendre`, `GaussRadauLegendre`, `GaussHermite`, `GaussHermiteE`,
`GaussLaguerre`, `GaussGenLaguerre`, `GaussGegenbauer`, `GaussJacobi`,
`GaussFromRecurrence`, `RecurrenceTable`, `ChebyshevSeries`, `LegendreSeries`,
`Stieltjes` and `Lanczos`. These names use `float64`; their `F32` forms use `float32`.
They accept the same arguments as the corresponding pure Go functions, including
`orthopoly.Family[float64]` or `orthopoly.Family[float32]` for a recurrence table.
Slice lengths, scratch requirements and parameter rules are the same. Writable slices
must not overlap any other argument, as required by the C API. No Go pointer is retained.
Errors support the same `errors.Is` sentinels and `errors.As` types and fields.

A call returns the bits of the Rust code, including rules whose transcendental functions
can differ in pure Go. Scalar polynomial functions are not wrapped because a cgo call
can cost more than one value; routines processing slices amortize that cost.

One `-benchtime 1x` run on an Intel(R) Xeon(R) CPU @ 2.80GHz gave:

| Benchmark | Order | ns/op |
| --- | --- | ---: |
| `BenchmarkGaussJacobiGo` | 64 | 352502 |
| `BenchmarkGaussJacobiCgo` | 64 | 533131 |
| `BenchmarkGaussLegendreGo` | 128 | 924527 |
| `BenchmarkGaussLegendreCgo` | 128 | 368814 |

These single-iteration timings include noise and are not a general performance guarantee.
Choose pure Go by default for simple builds and cross compilation. Choose cgo when exact
Rust bits are required or repeated measurements show a benefit for the application's rule sizes.
