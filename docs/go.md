# Go package orthopoly

The Go module in `go/` is a pure Go port of every public routine of the Rust crate.
It uses the Go standard library only.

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

- Module path: `ricemath.com/orthopoly`. Package name: `orthopoly`.
- Go 1.24 or newer. Standard library only: no `require` line and no `go.sum`.
- Install from the module proxy: `go get ricemath.com/orthopoly@latest`.
  See [go/README.md](../go/README.md) and [go/INSTALL.md](../go/INSTALL.md).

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
| `assoc_legendre_p`, `_orthonormal`, `_schmidt` | `AssocLegendreP`, `AssocLegendrePOrthonormal`, `AssocLegendrePSchmidt` |
| `assoc_legendre_p_with_dtheta` (and `_orthonormal`, `_schmidt`) | `AssocLegendrePWithDtheta`, `AssocLegendrePOrthonormalWithDtheta`, `AssocLegendrePSchmidtWithDtheta` |
| `assoc_legendre_p_all` (and `_orthonormal`, `_schmidt`) | `AssocLegendrePAll`, `AssocLegendrePOrthonormalAll`, `AssocLegendrePSchmidtAll` |
| `complex_spherical_harmonic`, `real_spherical_harmonic` | `ComplexSphericalHarmonic`, `RealSphericalHarmonic` |
| `zernike_radial`, `zernike_radial_with_derivative` | `ZernikeRadial`, `ZernikeRadialWithDerivative` |
| `zernike`, `zernike_with_gradient` | `Zernike`, `ZernikeWithGradient` |
| `osa_to_nm`, `nm_to_osa`, `noll_to_nm`, `nm_to_noll` | `OsaToNM`, `NMToOsa`, `NollToNM`, `NMToNoll` |
| `zernike_wavefront`, `zernike_wavefront_with_gradient` | `ZernikeWavefront`, `ZernikeWavefrontWithGradient` |
| `zernike_fit_work_len`, `zernike_fit` | `ZernikeFitWorkLen`, `ZernikeFit` |
| `zernike_rms`, `zernike_rms_total` | `ZernikeRMS`, `ZernikeRMSTotal` |
| `Phase`, `Normalisation`, `IndexOrder` | `Phase` (`CondonShortley`, `Omitted`), `Normalisation` (`Unit`, `Orthonormal`), `IndexOrder` (`Osa`, `Noll`) |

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

## Associated Legendre functions and Zernike polynomials

These calls work at one point and return the same values as the Rust module. A call that gives several
values returns them in order, then the error: `val, deriv, err` for the `WithDtheta` calls, `re, im, err` for
`ComplexSphericalHarmonic` and `z, zx, zy, err` for the gradient calls. `l` and `m` are `int`; `x = cos(theta)`
is in [-1, 1]; angles are in radians. The Zernike `m >= 0` is the cosine term and `m < 0` the sine term. All
functions of the two Rust notes exist in Go.

The plain call comes first, the options after it (the example output is checked by `go/example_orthopoly_test.go`):

```go
v, err := orthopoly.AssocLegendreP(2, 0, 0.5, orthopoly.CondonShortley) // -0.125 <nil>
r, err := orthopoly.ZernikeRadial(2, 0, 0.5)                            // -0.5 <nil>
```

Errors are the usual ones: `OrderTooLargeError` for `l`, `n`, `lmax` and `j`; `InvalidInputError` for `m`, `x`,
`theta`, `phi`, `rho`, `y`, `coeffs`, `values` and `points`; `LengthMismatchError` and `EmptySliceError` for slices.

## Uncertainty

Each scoped function has a `U` form and a `Propagate` form. A plain call does not change: same
signature, same result bits. The `U` form takes `Measured` inputs and returns the value with its
`StdDev`. The replay test `go/uncertain_reference_test.go` checks the gradients against
`tests/data/uncertain_reference.tsv`; the module keeps an identical copy in `go/testdata/`.

Plain call:

```go
v, err := orthopoly.ChebyshevT(3, 0.8)
```

Uncertain call:

```go
r, err := orthopoly.ChebyshevTU(3, orthopoly.Measured{Value: 0.8, StdDev: 0.01})
```

The code of both calls is in `go/uncertain_example_test.go`. The plain call gives
`-0.35199999999999965`; the `U` call gives the same value and the standard deviation `0.0468`.

## cgo package

Import `ricemath.com/orthopoly/cgo` as `orthopolycgo`. First build `cargo build --release -p ricemath-orthopoly-capi` from the repository root. Requires cgo and a C compiler; linker flags use the Linux static library, `dl`, `pthread` and `m`. With `CGO_ENABLED=0`, only the package comment builds; pure Go supports the five cross targets. Wrappers: `GaussLegendre`, `GaussChebyshevT`, `GaussChebyshevU`, `GaussLobattoLegendre`, `GaussRadauLegendre`, `GaussHermite`, `GaussHermiteE`, `GaussLaguerre`, `GaussGenLaguerre`, `GaussGegenbauer`, `GaussJacobi`, `GaussFromRecurrence`, `RecurrenceTable`, `ChebyshevSeries`, `LegendreSeries`, `Stieltjes`, `Lanczos`. These use `float64`; suffix `F32` selects `float32`. Arguments, length rules and typed errors match pure Go. Writable slices must not overlap other arguments; C retains no Go pointers. Results have the Rust bits. Scalar functions are omitted because call overhead can exceed their work; slice routines amortize it. Choose pure Go by default for simple builds and cross compilation; choose cgo for exact Rust bits or a measured speed benefit. Run from `go/`: `go test -race ./cgo/`; benchmark with `go test -run '^$' -bench . -benchtime 1x ./cgo/`. One run on an Intel(R) Xeon(R) CPU @ 2.80GHz (single iterations include noise):

| Benchmark | Order | ns/op |
| --- | --- | ---: |
| `BenchmarkGaussJacobiGo` | 64 | 354994 |
| `BenchmarkGaussJacobiCgo` | 64 | 352492 |
| `BenchmarkGaussLegendreGo` | 128 | 759343 |
| `BenchmarkGaussLegendreCgo` | 128 | 199827 |
