# orthopoly

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/orthopoly.svg)](https://pkg.go.dev/ricemath.com/orthopoly)

This module calculates classical orthogonal polynomials and Gaussian quadrature rules.
It is a port of the Rust crate of this repository.
It uses the Go standard library only.

## Install

```text
go get ricemath.com/orthopoly@latest
```

Use the Go version in the `go` line of [go.mod](go.mod). The module uses no cgo and needs no other module.
See [INSTALL.md](INSTALL.md) for more.

## Example

```go
package main

import (
	"fmt"
	"math"

	orthopoly "ricemath.com/orthopoly"
)

func main() {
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
}
```

```text
-0.906179845939 0.236926885056
-0.538469310106 0.478628670499
0 0.568888888889
0.538469310106 0.478628670499
0.906179845939 0.236926885056
integral of x^8 on [-1, 1]: 0.222222222222
```

## Functions

Every routine is generic over `Float` (`float32` and `float64`).

| Name | Use |
| --- | --- |
| `LegendreP`, `LegendrePWithDerivative`, `LegendrePAll` | Legendre polynomial, with derivative, for all orders |
| `ChebyshevT`, `ChebyshevTWithDerivative`, `ChebyshevTAll` | Chebyshev polynomial of the first kind |
| `ChebyshevU`, `ChebyshevUWithDerivative`, `ChebyshevUAll` | Chebyshev polynomial of the second kind |
| `HermiteH`, `HermiteHWithDerivative`, `HermiteHAll` | Hermite polynomial (physicists) |
| `HermiteHe`, `HermiteHeWithDerivative`, `HermiteHeAll` | Hermite polynomial (probabilists) |
| `LaguerreL`, `LaguerreLWithDerivative`, `LaguerreLAll` | Laguerre polynomial |
| `GenLaguerreL`, `GenLaguerreLWithDerivative`, `GenLaguerreLAll` | Generalized Laguerre polynomial |
| `GegenbauerC`, `GegenbauerCWithDerivative`, `GegenbauerCAll` | Gegenbauer polynomial |
| `JacobiP`, `JacobiPWithDerivative`, `JacobiPAll` | Jacobi polynomial |
| `ChebyshevSeries`, `LegendreSeries` | Sum of a series |
| `RecurrenceCoefficients`, `RecurrenceTable` | Recurrence coefficients of a family |
| `GaussFromRecurrence` | Gauss rule from recurrence coefficients (Golub-Welsch) |
| `GaussLegendre`, `GaussLobattoLegendre`, `GaussRadauLegendre` | Legendre rules |
| `GaussChebyshevT`, `GaussChebyshevU` | Chebyshev rules |
| `GaussHermite`, `GaussHermiteE` | Hermite rules |
| `GaussLaguerre`, `GaussGenLaguerre` | Laguerre rules |
| `GaussGegenbauer`, `GaussJacobi` | Gegenbauer and Jacobi rules |
| `Stieltjes`, `Lanczos` | Recurrence coefficients of a discrete weight |
| `Family` | Type of a family: `Legendre`, `ChebyshevFirst`, `ChebyshevSecond`, `HermitePhysicists`, `HermiteProbabilists`, `Laguerre`, `Gegenbauer`, `Jacobi` |
| `MaxOrder` | Largest order |

## Errors

A negative order is an `InvalidInputError`. The error types are `InvalidInputError`, `OrderTooLargeError`,
`LengthMismatchError`, `EmptySliceError` and `NoConvergenceError`.
Each has a sentinel for `errors.Is`: `ErrInvalidInput`, `ErrOrderTooLarge`, `ErrLengthMismatch`,
`ErrEmptySlice` and `ErrNoConvergence`. Use `errors.As` to read the fields.

## Accuracy

The polynomial values, derivatives, series, `GaussFromRecurrence`, `Stieltjes` and `Lanczos` are
bit-identical to the Rust from the same inputs. The Gauss-Chebyshev, Gauss-Legendre, Lobatto and Radau
rules, the recurrence coefficients and the six classical rules are not guaranteed bit-identical.
They agree within the tolerances of the fixtures in `testdata/fixtures`.

## Versions

Each release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate.
Version v0 makes no stability promise.
See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/orthopoly
- https://github.com/ricemath/ricemath-orthopoly/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
