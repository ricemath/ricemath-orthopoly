# orthopoly, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-orthopoly/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orthopoly/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orthopoly/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orthopoly/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orthopoly/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orthopoly/blob/main/cobol/README.md)

This library does two jobs with special families of curves called orthogonal polynomials. First, it gives you the values of those curves at any point. Second, it gives you short lists of points and factors, called Gauss rules, to find the area under a curve. Engineers, scientists and data analysts use it when they must integrate or fit a smooth curve and do not want to compute it at thousands of points. For example, suppose each computation of your curve takes a long time. A Gauss rule with 5 points lets you compute the curve only 5 times, multiply each result by its factor and add them. For a smooth curve, the sum is very close to the true area. The library works on small devices, makes no memory requests and gives the same result on every platform.

This Go module is a port of the Rust crate `ricemath-orthopoly`. It uses the Go standard library only.

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/orthopoly.svg)](https://pkg.go.dev/ricemath.com/orthopoly)

## Install

- **Versions:** Go 1.24 or newer. The module has no other module to fetch and needs no C compiler.
- **Platforms:** each platform that Go supports. The module is pure Go. The tests build it for Linux (arm64 and s390x), macOS (arm64), Windows (amd64) and WebAssembly (js/wasm).
- **Release:** install with `go get ricemath.com/orthopoly@v0.1.2`. To build from a checkout instead, see below.

Get the code and run its tests:

```text
git clone https://github.com/ricemath/ricemath-orthopoly
cd ricemath-orthopoly/go
go test ./...
```

To use the module in your own program, put your program and the `go` folder of the checkout in one Go workspace. Replace the two paths with your own:

```text
go work init ./myprogram /path/to/ricemath-orthopoly/go
```

Import the package with this line. The package name is `orthopoly`:

```go
import orthopoly "ricemath.com/orthopoly"
```

## Quick start

This program makes a Gauss-Legendre rule with 5 points. Then it integrates x to the power 8 over the range -1 to 1. The true answer is 2/9, which is 0.2222...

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

This program asks for an order that is too large. It shows how to test the error:

```go
package main

import (
	"errors"
	"fmt"

	orthopoly "ricemath.com/orthopoly"
)

func main() {
	_, err := orthopoly.HermiteH(orthopoly.MaxOrder+1, 0.5)
	var big *orthopoly.OrderTooLargeError
	fmt.Println(errors.Is(err, orthopoly.ErrOrderTooLarge), errors.As(err, &big))
	fmt.Println(big.Name, big.Value, big.Max)
}
```

```text
true true
n 1048577 1048576
```

## Associated Legendre functions, spherical harmonics and Zernike terms

These functions follow the C library. `Phase` is `CondonShortley` or `Omitted`. `Normalisation` is `NormUnit` or `NormOrthonormal`. `IndexOrder` is `OrderOsa` or `OrderNoll`. Each one returns an error for an input out of its range, and the replay tests read `testdata/fixtures/assoc_legendre.tsv` and `testdata/fixtures/zernike.tsv`.

| Function | In short |
| --- | --- |
| `AssocLegendreP`, `AssocLegendrePOrthonormal`, `AssocLegendrePSchmidt` | Tell you the associated Legendre function of degree `l` and order `m` at `x` in [-1, 1], in the plain, orthonormal or Schmidt form. |
| `AssocLegendrePWithDtheta`, `AssocLegendrePOrthonormalWithDtheta`, `AssocLegendrePSchmidtWithDtheta` | Tell you the value and the slope in the angle `theta` in [0, pi]. |
| `AssocLegendrePAll`, `AssocLegendrePOrthonormalAll`, `AssocLegendrePSchmidtAll` | Fill a list with every degree up to `lmax` and every order; the place of `l`, `m` is `l*(l+1)/2+m`. |
| `ComplexSphericalHarmonic`, `RealSphericalHarmonic` | Tell you the spherical harmonic of degree `l` and order `m` (`m` can be negative) at `theta`, `phi`. |
| `Zernike`, `ZernikeWithGradient` | Tell you the Zernike term of degree `n` and order `m` at `rho`, `theta`, or at `x`, `y` with its slope. |
| `ZernikeRadial`, `ZernikeRadialWithDerivative` | Tell you the radial part at `rho`, and its slope. |
| `ZernikeOsaToNm`, `ZernikeNmToOsa`, `ZernikeNollToNm`, `ZernikeNmToNoll` | Change between the OSA or Noll index and the degree and order. |
| `ZernikeWavefront`, `ZernikeWavefrontWithGradient` | Add the terms of a coefficient list at a point, and give the slope. |
| `ZernikeFit`, `ZernikeFitWorkLen` | Find the coefficients from points by least squares, and tell the length of the work list. |
| `ZernikeRms`, `ZernikeRmsTotal` | Tell you the root mean square of the wavefront without or with the piston term. |

`Family.Check`, `Family.Support` and `Family.IsSymmetric` are the methods of a `Family`; they are `family_check`, `family_support` and `family_is_symmetric` of the C library.

## Functions

Every function is generic over the type `T`, which is `float32` or `float64`. Each family has three forms: one value (`LegendreP`), the value and the slope (`LegendrePWithDerivative`), and a whole slice of orders (`LegendrePAll`). Click a name to go to its section.

| Function | In short |
| --- | --- |
| [`LegendreP`](#legendrep) | Tells you the value of the Legendre polynomial of order `n` at the point `x`. |
| [`LegendrePWithDerivative`](#legendrepwithderivative) | Tells you the value of the Legendre polynomial and its slope at the point `x`. |
| [`LegendrePAll`](#legendrepall) | Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. |
| [`ChebyshevT`](#chebyshevt) | Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. |
| [`ChebyshevTWithDerivative`](#chebyshevtwithderivative) | Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. |
| [`ChebyshevTAll`](#chebyshevtall) | Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. |
| [`ChebyshevU`](#chebyshevu) | Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. |
| [`ChebyshevUWithDerivative`](#chebyshevuwithderivative) | Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. |
| [`ChebyshevUAll`](#chebyshevuall) | Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. |
| [`HermiteH`](#hermiteh) | Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. |
| [`HermiteHWithDerivative`](#hermitehwithderivative) | Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. |
| [`HermiteHAll`](#hermitehall) | Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. |
| [`HermiteHe`](#hermitehe) | Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. |
| [`HermiteHeWithDerivative`](#hermitehewithderivative) | Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. |
| [`HermiteHeAll`](#hermiteheall) | Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. |
| [`LaguerreL`](#laguerrel) | Tells you the value of the Laguerre polynomial of order `n` at the point `x`. |
| [`LaguerreLWithDerivative`](#laguerrelwithderivative) | Tells you the value of the Laguerre polynomial and its slope at the point `x`. |
| [`LaguerreLAll`](#laguerrelall) | Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. |
| [`GenLaguerreL`](#genlaguerrel) | Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. |
| [`GenLaguerreLWithDerivative`](#genlaguerrelwithderivative) | Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. |
| [`GenLaguerreLAll`](#genlaguerrelall) | Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. |
| [`GegenbauerC`](#gegenbauerc) | Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. |
| [`GegenbauerCWithDerivative`](#gegenbauercwithderivative) | Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. |
| [`GegenbauerCAll`](#gegenbauercall) | Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. |
| [`JacobiP`](#jacobip) | Tells you the value of the Jacobi polynomial of order `n` at the point `x`. |
| [`JacobiPWithDerivative`](#jacobipwithderivative) | Tells you the value of the Jacobi polynomial and its slope at the point `x`. |
| [`JacobiPAll`](#jacobipall) | Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. |
| [`RecurrenceCoefficients`](#recurrencecoefficients) | Tells you the two numbers that link order `k` of a family to the next order, in the monic form. |
| [`RecurrenceTable`](#recurrencetable) | Fills two lists with the recurrence coefficients of a family for many steps at once. |
| [`GaussLegendre`](#gausslegendre) | Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. |
| [`GaussLobattoLegendre`](#gausslobattolegendre) | Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. |
| [`GaussRadauLegendre`](#gaussradaulegendre) | Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. |
| [`GaussChebyshevT`](#gausschebyshevt) | Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. |
| [`GaussChebyshevU`](#gausschebyshevu) | Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. |
| [`GaussHermite`](#gausshermite) | Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). |
| [`GaussHermiteE`](#gausshermitee) | Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). |
| [`GaussLaguerre`](#gausslaguerre) | Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. |
| [`GaussGenLaguerre`](#gaussgenlaguerre) | Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. |
| [`GaussGegenbauer`](#gaussgegenbauer) | Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. |
| [`GaussJacobi`](#gaussjacobi) | Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. |
| [`GaussFromRecurrence`](#gaussfromrecurrence) | Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. |
| [`ChebyshevSeries`](#chebyshevseries) | Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. |
| [`LegendreSeries`](#legendreseries) | Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. |
| [`Stieltjes`](#stieltjes) | Finds the recurrence coefficients of a list of weighted points. |
| [`Lanczos`](#lanczos) | Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. |
| [`Family.Check`](#familycheck) | Tells you if the shape parameters of a family are allowed. |
| [`Family.Support`](#familysupport) | Tells you the range where the weight of the family lives. |
| [`Family.IsSymmetric`](#familyissymmetric) | Tells you if the polynomials of the family are mirror images about zero. |

### `LegendreP`

- **In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

- **Call:** `func LegendreP[T Float](n int, x T) (T, error)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | It is a whole number with no unit. | the order of the polynomial. | It must be 0 or more and at most `MaxOrder` (1,048,576). |
| `x` | `T` | It is a number with no unit. | the point where you want the value. Most uses take `x` from -1 to 1 for this family. | It must be finite (not NaN and not infinite). |

- **Result:** A value of type `T` and an `error`. The value, as a number of the same type as `x` (`float32` or `float64`).

- **Errors:**

- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `n` is above `MaxOrder` (1,048,576). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
v, err := orthopoly.LegendreP(3, 0.3)
fmt.Printf("%.12g %v\n", v, err)
```

```text
-0.3825 <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `LegendrePWithDerivative`

- **In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `func LegendrePWithDerivative[T Float](n int, x T) (val, deriv T, err error)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | It is a whole number with no unit. | the order of the polynomial. | It must be 0 or more and at most `MaxOrder` (1,048,576). |
| `x` | `T` | It is a number with no unit. | the point where you want the value. Most uses take `x` from -1 to 1 for this family. | It must be finite (not NaN and not infinite). |

- **Result:** `val` and `deriv` of type `T` (the slope), and `err`. A pair: the value and the slope, both of the same type as `x`.

- **Errors:**

- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `n` is above `MaxOrder` (1,048,576). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
v, d, err := orthopoly.LegendrePWithDerivative(3, 0.3)
fmt.Printf("%.12g %.12g %v\n", v, d, err)
```

```text
-0.3825 -0.825 <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `LegendrePAll`

- **In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `func LegendrePAll[T Float](x T, out []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `T` | It is a number with no unit. | the point where you want the values. | It must be finite (not NaN and not infinite). |
| `out` | `[]T` | none | the list (slice) that receives the values. The caller makes it. Its length is the number of orders. | It must have 1 or more entries, and at most 1,048,577. |

- **Result:** An `error` (nil on success). On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `out` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `out` has more than 1,048,577 entries (the order is above `MaxOrder`). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
out := make([]float64, 4)
err := orthopoly.LegendrePAll(0.3, out)
fmt.Printf("%.12g %v\n", out, err)
```

```text
[1 0.3 -0.365 -0.3825] <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `ChebyshevT`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

- **Call:** `func ChebyshevT[T Float](n int, x T) (T, error)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | It is a whole number with no unit. | the order of the polynomial. | It must be 0 or more and at most `MaxOrder` (1,048,576). |
| `x` | `T` | It is a number with no unit. | the point where you want the value. Most uses take `x` from -1 to 1 for this family. | It must be finite (not NaN and not infinite). |

- **Result:** A value of type `T` and an `error`. The value, as a number of the same type as `x` (`float32` or `float64`).

- **Errors:**

- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `n` is above `MaxOrder` (1,048,576). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
v, err := orthopoly.ChebyshevT(3, 0.3)
fmt.Printf("%.12g %v\n", v, err)
```

```text
-0.792 <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `ChebyshevTWithDerivative`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `func ChebyshevTWithDerivative[T Float](n int, x T) (val, deriv T, err error)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | It is a whole number with no unit. | the order of the polynomial. | It must be 0 or more and at most `MaxOrder` (1,048,576). |
| `x` | `T` | It is a number with no unit. | the point where you want the value. Most uses take `x` from -1 to 1 for this family. | It must be finite (not NaN and not infinite). |

- **Result:** `val` and `deriv` of type `T` (the slope), and `err`. A pair: the value and the slope, both of the same type as `x`.

- **Errors:**

- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `n` is above `MaxOrder` (1,048,576). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
v, d, err := orthopoly.ChebyshevTWithDerivative(3, 0.3)
fmt.Printf("%.12g %.12g %v\n", v, d, err)
```

```text
-0.792 -1.92 <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `ChebyshevTAll`

- **In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `func ChebyshevTAll[T Float](x T, out []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `T` | It is a number with no unit. | the point where you want the values. | It must be finite (not NaN and not infinite). |
| `out` | `[]T` | none | the list (slice) that receives the values. The caller makes it. Its length is the number of orders. | It must have 1 or more entries, and at most 1,048,577. |

- **Result:** An `error` (nil on success). On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `out` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `out` has more than 1,048,577 entries (the order is above `MaxOrder`). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
out := make([]float64, 4)
err := orthopoly.ChebyshevTAll(0.3, out)
fmt.Printf("%.12g %v\n", out, err)
```

```text
[1 0.3 -0.82 -0.792] <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `ChebyshevU`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

- **Call:** `func ChebyshevU[T Float](n int, x T) (T, error)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | It is a whole number with no unit. | the order of the polynomial. | It must be 0 or more and at most `MaxOrder` (1,048,576). |
| `x` | `T` | It is a number with no unit. | the point where you want the value. Most uses take `x` from -1 to 1 for this family. | It must be finite (not NaN and not infinite). |

- **Result:** A value of type `T` and an `error`. The value, as a number of the same type as `x` (`float32` or `float64`).

- **Errors:**

- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `n` is above `MaxOrder` (1,048,576). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
v, err := orthopoly.ChebyshevU(3, 0.3)
fmt.Printf("%.12g %v\n", v, err)
```

```text
-0.984 <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `ChebyshevUWithDerivative`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `func ChebyshevUWithDerivative[T Float](n int, x T) (val, deriv T, err error)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | It is a whole number with no unit. | the order of the polynomial. | It must be 0 or more and at most `MaxOrder` (1,048,576). |
| `x` | `T` | It is a number with no unit. | the point where you want the value. Most uses take `x` from -1 to 1 for this family. | It must be finite (not NaN and not infinite). |

- **Result:** `val` and `deriv` of type `T` (the slope), and `err`. A pair: the value and the slope, both of the same type as `x`.

- **Errors:**

- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `n` is above `MaxOrder` (1,048,576). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
v, d, err := orthopoly.ChebyshevUWithDerivative(3, 0.3)
fmt.Printf("%.12g %.12g %v\n", v, d, err)
```

```text
-0.984 -1.84 <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `ChebyshevUAll`

- **In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `func ChebyshevUAll[T Float](x T, out []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `T` | It is a number with no unit. | the point where you want the values. | It must be finite (not NaN and not infinite). |
| `out` | `[]T` | none | the list (slice) that receives the values. The caller makes it. Its length is the number of orders. | It must have 1 or more entries, and at most 1,048,577. |

- **Result:** An `error` (nil on success). On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `out` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `out` has more than 1,048,577 entries (the order is above `MaxOrder`). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
out := make([]float64, 4)
err := orthopoly.ChebyshevUAll(0.3, out)
fmt.Printf("%.12g %v\n", out, err)
```

```text
[1 0.6 -0.64 -0.984] <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `HermiteH`

- **In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

- **Call:** `func HermiteH[T Float](n int, x T) (T, error)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | It is a whole number with no unit. | the order of the polynomial. | It must be 0 or more and at most `MaxOrder` (1,048,576). |
| `x` | `T` | It is a number with no unit. | the point where you want the value. Any finite number is allowed. | It must be finite (not NaN and not infinite). |

- **Result:** A value of type `T` and an `error`. The value, as a number of the same type as `x` (`float32` or `float64`).

- **Errors:**

- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `n` is above `MaxOrder` (1,048,576). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
v, err := orthopoly.HermiteH(3, 0.5)
fmt.Printf("%.12g %v\n", v, err)
```

```text
-5 <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `HermiteHWithDerivative`

- **In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `func HermiteHWithDerivative[T Float](n int, x T) (val, deriv T, err error)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | It is a whole number with no unit. | the order of the polynomial. | It must be 0 or more and at most `MaxOrder` (1,048,576). |
| `x` | `T` | It is a number with no unit. | the point where you want the value. Any finite number is allowed. | It must be finite (not NaN and not infinite). |

- **Result:** `val` and `deriv` of type `T` (the slope), and `err`. A pair: the value and the slope, both of the same type as `x`.

- **Errors:**

- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `n` is above `MaxOrder` (1,048,576). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
v, d, err := orthopoly.HermiteHWithDerivative(3, 0.5)
fmt.Printf("%.12g %.12g %v\n", v, d, err)
```

```text
-5 -6 <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `HermiteHAll`

- **In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `func HermiteHAll[T Float](x T, out []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `T` | It is a number with no unit. | the point where you want the values. | It must be finite (not NaN and not infinite). |
| `out` | `[]T` | none | the list (slice) that receives the values. The caller makes it. Its length is the number of orders. | It must have 1 or more entries, and at most 1,048,577. |

- **Result:** An `error` (nil on success). On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `out` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `out` has more than 1,048,577 entries (the order is above `MaxOrder`). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
out := make([]float64, 4)
err := orthopoly.HermiteHAll(0.5, out)
fmt.Printf("%.12g %v\n", out, err)
```

```text
[1 1 -1 -5] <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `HermiteHe`

- **In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

- **Call:** `func HermiteHe[T Float](n int, x T) (T, error)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | It is a whole number with no unit. | the order of the polynomial. | It must be 0 or more and at most `MaxOrder` (1,048,576). |
| `x` | `T` | It is a number with no unit. | the point where you want the value. Any finite number is allowed. | It must be finite (not NaN and not infinite). |

- **Result:** A value of type `T` and an `error`. The value, as a number of the same type as `x` (`float32` or `float64`).

- **Errors:**

- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `n` is above `MaxOrder` (1,048,576). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
v, err := orthopoly.HermiteHe(3, 0.5)
fmt.Printf("%.12g %v\n", v, err)
```

```text
-1.375 <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `HermiteHeWithDerivative`

- **In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `func HermiteHeWithDerivative[T Float](n int, x T) (val, deriv T, err error)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | It is a whole number with no unit. | the order of the polynomial. | It must be 0 or more and at most `MaxOrder` (1,048,576). |
| `x` | `T` | It is a number with no unit. | the point where you want the value. Any finite number is allowed. | It must be finite (not NaN and not infinite). |

- **Result:** `val` and `deriv` of type `T` (the slope), and `err`. A pair: the value and the slope, both of the same type as `x`.

- **Errors:**

- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `n` is above `MaxOrder` (1,048,576). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
v, d, err := orthopoly.HermiteHeWithDerivative(3, 0.5)
fmt.Printf("%.12g %.12g %v\n", v, d, err)
```

```text
-1.375 -2.25 <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `HermiteHeAll`

- **In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `func HermiteHeAll[T Float](x T, out []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `T` | It is a number with no unit. | the point where you want the values. | It must be finite (not NaN and not infinite). |
| `out` | `[]T` | none | the list (slice) that receives the values. The caller makes it. Its length is the number of orders. | It must have 1 or more entries, and at most 1,048,577. |

- **Result:** An `error` (nil on success). On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `out` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `out` has more than 1,048,577 entries (the order is above `MaxOrder`). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
out := make([]float64, 4)
err := orthopoly.HermiteHeAll(0.5, out)
fmt.Printf("%.12g %v\n", out, err)
```

```text
[1 0.5 -0.75 -1.375] <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `LaguerreL`

- **In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

- **Call:** `func LaguerreL[T Float](n int, x T) (T, error)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | It is a whole number with no unit. | the order of the polynomial. | It must be 0 or more and at most `MaxOrder` (1,048,576). |
| `x` | `T` | It is a number with no unit. | the point where you want the value. Most uses take `x` of 0 or more for this family. | It must be finite (not NaN and not infinite). |

- **Result:** A value of type `T` and an `error`. The value, as a number of the same type as `x` (`float32` or `float64`).

- **Errors:**

- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `n` is above `MaxOrder` (1,048,576). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
v, err := orthopoly.LaguerreL(3, 2.5)
fmt.Printf("%.12g %v\n", v, err)
```

```text
0.270833333333 <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `LaguerreLWithDerivative`

- **In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `func LaguerreLWithDerivative[T Float](n int, x T) (val, deriv T, err error)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | It is a whole number with no unit. | the order of the polynomial. | It must be 0 or more and at most `MaxOrder` (1,048,576). |
| `x` | `T` | It is a number with no unit. | the point where you want the value. Most uses take `x` of 0 or more for this family. | It must be finite (not NaN and not infinite). |

- **Result:** `val` and `deriv` of type `T` (the slope), and `err`. A pair: the value and the slope, both of the same type as `x`.

- **Errors:**

- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `n` is above `MaxOrder` (1,048,576). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
v, d, err := orthopoly.LaguerreLWithDerivative(3, 2.5)
fmt.Printf("%.12g %.12g %v\n", v, d, err)
```

```text
0.270833333333 1.375 <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `LaguerreLAll`

- **In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `func LaguerreLAll[T Float](x T, out []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `T` | It is a number with no unit. | the point where you want the values. | It must be finite (not NaN and not infinite). |
| `out` | `[]T` | none | the list (slice) that receives the values. The caller makes it. Its length is the number of orders. | It must have 1 or more entries, and at most 1,048,577. |

- **Result:** An `error` (nil on success). On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `out` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `out` has more than 1,048,577 entries (the order is above `MaxOrder`). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
out := make([]float64, 4)
err := orthopoly.LaguerreLAll(2.5, out)
fmt.Printf("%.12g %v\n", out, err)
```

```text
[1 -1.5 -0.875 0.270833333333] <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `GenLaguerreL`

- **In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

- **Call:** `func GenLaguerreL[T Float](n int, alpha T, x T) (T, error)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | It is a whole number with no unit. | the order of the polynomial. | It must be 0 or more and at most `MaxOrder` (1,048,576). |
| `alpha` | `T` | It is a number with no unit. | the shape parameter. The value 0 gives the plain Laguerre polynomial. | It must be finite and greater than -1. |
| `x` | `T` | It is a number with no unit. | the point where you want the value. Most uses take `x` of 0 or more for this family. | It must be finite (not NaN and not infinite). |

- **Result:** A value of type `T` and an `error`. The value, as a number of the same type as `x` (`float32` or `float64`).

- **Errors:**

- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `n` is above `MaxOrder` (1,048,576). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `alpha` is NaN, infinite or outside its allowed range. Correct: Give a finite value that is inside its limits.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
v, err := orthopoly.GenLaguerreL(3, 0.5, 2.5)
fmt.Printf("%.12g %v\n", v, err)
```

```text
-0.416666666667 <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `GenLaguerreLWithDerivative`

- **In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `func GenLaguerreLWithDerivative[T Float](n int, alpha T, x T) (val, deriv T, err error)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | It is a whole number with no unit. | the order of the polynomial. | It must be 0 or more and at most `MaxOrder` (1,048,576). |
| `alpha` | `T` | It is a number with no unit. | the shape parameter. The value 0 gives the plain Laguerre polynomial. | It must be finite and greater than -1. |
| `x` | `T` | It is a number with no unit. | the point where you want the value. Most uses take `x` of 0 or more for this family. | It must be finite (not NaN and not infinite). |

- **Result:** `val` and `deriv` of type `T` (the slope), and `err`. A pair: the value and the slope, both of the same type as `x`.

- **Errors:**

- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `n` is above `MaxOrder` (1,048,576). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `alpha` is NaN, infinite or outside its allowed range. Correct: Give a finite value that is inside its limits.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
v, d, err := orthopoly.GenLaguerreLWithDerivative(3, 0.5, 2.5)
fmt.Printf("%.12g %.12g %v\n", v, d, err)
```

```text
-0.416666666667 1.25 <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `GenLaguerreLAll`

- **In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `func GenLaguerreLAll[T Float](alpha T, x T, out []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `T` | It is a number with no unit. | the point where you want the values. | It must be finite (not NaN and not infinite). |
| `alpha` | `T` | It is a number with no unit. | the shape parameter. The value 0 gives the plain Laguerre polynomial. | It must be finite and greater than -1. |
| `out` | `[]T` | none | the list (slice) that receives the values. The caller makes it. Its length is the number of orders. | It must have 1 or more entries, and at most 1,048,577. |

- **Result:** An `error` (nil on success). On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `out` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `out` has more than 1,048,577 entries (the order is above `MaxOrder`). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `alpha` is NaN, infinite or outside its allowed range. Correct: Give a finite value that is inside its limits.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
out := make([]float64, 4)
err := orthopoly.GenLaguerreLAll(0.5, 2.5, out)
fmt.Printf("%.12g %v\n", out, err)
```

```text
[1 -1 -1.25 -0.416666666667] <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `GegenbauerC`

- **In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

- **Call:** `func GegenbauerC[T Float](n int, lambda T, x T) (T, error)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | It is a whole number with no unit. | the order of the polynomial. | It must be 0 or more and at most `MaxOrder` (1,048,576). |
| `lambda` | `T` | It is a number with no unit. | the shape parameter. | It must be finite, greater than -1/2 and not 0. |
| `x` | `T` | It is a number with no unit. | the point where you want the value. Most uses take `x` from -1 to 1 for this family. | It must be finite (not NaN and not infinite). |

- **Result:** A value of type `T` and an `error`. The value, as a number of the same type as `x` (`float32` or `float64`).

- **Errors:**

- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `n` is above `MaxOrder` (1,048,576). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `lambda` is NaN, infinite or outside its allowed range. Correct: Give a finite value that is inside its limits.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
v, err := orthopoly.GegenbauerC(3, 1.5, 0.3)
fmt.Printf("%.12g %v\n", v, err)
```

```text
-1.7775 <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `GegenbauerCWithDerivative`

- **In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `func GegenbauerCWithDerivative[T Float](n int, lambda T, x T) (val, deriv T, err error)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | It is a whole number with no unit. | the order of the polynomial. | It must be 0 or more and at most `MaxOrder` (1,048,576). |
| `lambda` | `T` | It is a number with no unit. | the shape parameter. | It must be finite, greater than -1/2 and not 0. |
| `x` | `T` | It is a number with no unit. | the point where you want the value. Most uses take `x` from -1 to 1 for this family. | It must be finite (not NaN and not infinite). |

- **Result:** `val` and `deriv` of type `T` (the slope), and `err`. A pair: the value and the slope, both of the same type as `x`.

- **Errors:**

- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `n` is above `MaxOrder` (1,048,576). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `lambda` is NaN, infinite or outside its allowed range. Correct: Give a finite value that is inside its limits.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
v, d, err := orthopoly.GegenbauerCWithDerivative(3, 1.5, 0.3)
fmt.Printf("%.12g %.12g %v\n", v, d, err)
```

```text
-1.7775 -2.775 <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `GegenbauerCAll`

- **In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `func GegenbauerCAll[T Float](lambda T, x T, out []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `T` | It is a number with no unit. | the point where you want the values. | It must be finite (not NaN and not infinite). |
| `lambda` | `T` | It is a number with no unit. | the shape parameter. | It must be finite, greater than -1/2 and not 0. |
| `out` | `[]T` | none | the list (slice) that receives the values. The caller makes it. Its length is the number of orders. | It must have 1 or more entries, and at most 1,048,577. |

- **Result:** An `error` (nil on success). On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `out` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `out` has more than 1,048,577 entries (the order is above `MaxOrder`). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `lambda` is NaN, infinite or outside its allowed range. Correct: Give a finite value that is inside its limits.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
out := make([]float64, 4)
err := orthopoly.GegenbauerCAll(1.5, 0.3, out)
fmt.Printf("%.12g %v\n", out, err)
```

```text
[1 0.9 -0.825 -1.7775] <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `JacobiP`

- **In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

- **Call:** `func JacobiP[T Float](n int, alpha, beta T, x T) (T, error)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | It is a whole number with no unit. | the order of the polynomial. | It must be 0 or more and at most `MaxOrder` (1,048,576). |
| `alpha` | `T` | It is a number with no unit. | the first shape parameter. | It must be finite and greater than -1. |
| `beta` | `T` | It is a number with no unit. | the second shape parameter. | It must be finite and greater than -1. |
| `x` | `T` | It is a number with no unit. | the point where you want the value. Most uses take `x` from -1 to 1 for this family. | It must be finite (not NaN and not infinite). |

- **Result:** A value of type `T` and an `error`. The value, as a number of the same type as `x` (`float32` or `float64`).

- **Errors:**

- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `n` is above `MaxOrder` (1,048,576). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `alpha` is NaN, infinite or outside its allowed range. Correct: Give a finite value that is inside its limits.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `beta` is NaN, infinite or outside its allowed range. Correct: Give a finite value that is inside its limits.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
v, err := orthopoly.JacobiP(3, 0.5, 1.5, 0.3)
fmt.Printf("%.12g %v\n", v, err)
```

```text
-0.39725 <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `JacobiPWithDerivative`

- **In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `func JacobiPWithDerivative[T Float](n int, alpha, beta T, x T) (val, deriv T, err error)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | It is a whole number with no unit. | the order of the polynomial. | It must be 0 or more and at most `MaxOrder` (1,048,576). |
| `alpha` | `T` | It is a number with no unit. | the first shape parameter. | It must be finite and greater than -1. |
| `beta` | `T` | It is a number with no unit. | the second shape parameter. | It must be finite and greater than -1. |
| `x` | `T` | It is a number with no unit. | the point where you want the value. Most uses take `x` from -1 to 1 for this family. | It must be finite (not NaN and not infinite). |

- **Result:** `val` and `deriv` of type `T` (the slope), and `err`. A pair: the value and the slope, both of the same type as `x`.

- **Errors:**

- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `n` is above `MaxOrder` (1,048,576). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `alpha` is NaN, infinite or outside its allowed range. Correct: Give a finite value that is inside its limits.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `beta` is NaN, infinite or outside its allowed range. Correct: Give a finite value that is inside its limits.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
v, d, err := orthopoly.JacobiPWithDerivative(3, 0.5, 1.5, 0.3)
fmt.Printf("%.12g %.12g %v\n", v, d, err)
```

```text
-0.39725 -2.31 <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `JacobiPAll`

- **In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `func JacobiPAll[T Float](alpha, beta T, x T, out []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `T` | It is a number with no unit. | the point where you want the values. | It must be finite (not NaN and not infinite). |
| `alpha` | `T` | It is a number with no unit. | the first shape parameter. | It must be finite and greater than -1. |
| `beta` | `T` | It is a number with no unit. | the second shape parameter. | It must be finite and greater than -1. |
| `out` | `[]T` | none | the list (slice) that receives the values. The caller makes it. Its length is the number of orders. | It must have 1 or more entries, and at most 1,048,577. |

- **Result:** An `error` (nil on success). On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `out` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `out` has more than 1,048,577 entries (the order is above `MaxOrder`). Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `alpha` is NaN, infinite or outside its allowed range. Correct: Give a finite value that is inside its limits.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `beta` is NaN, infinite or outside its allowed range. Correct: Give a finite value that is inside its limits.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
out := make([]float64, 4)
err := orthopoly.JacobiPAll(0.5, 1.5, 0.3, out)
fmt.Printf("%.12g %v\n", out, err)
```

```text
[1 0.1 -0.6625 -0.39725] <nil>
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `RecurrenceCoefficients`

- **In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

- **Call:** `func RecurrenceCoefficients[T Float](family Family[T], k int) (alpha, beta T, err error)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | `Family[T]` | Its shape parameters have no unit. | the family, as a `Family` value (for example `Legendre[float64]()` or `Jacobi(alpha, beta)`). Laguerre and Jacobi need `alpha` and Jacobi needs `beta`, each finite and greater than -1. Gegenbauer needs `lambda`, finite, greater than -1/2 and not 0. | none |
| `k` | `int` | It is a whole number with no unit. | the step. | It must be 0 or more and at most `MaxOrder` (1,048,576). |

- **Result:** `alpha` and `beta` of type `T`, and `err`. A pair `(alpha, beta)` of numbers of the same type as the shape parameters of `family`.

- **Errors:**

- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `k` is above `MaxOrder`. Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: A shape parameter of `family` is NaN, infinite or outside its allowed range. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
a, b, err := orthopoly.RecurrenceCoefficients(orthopoly.Legendre[float64](), 3)
fmt.Printf("%.12g %.12g %v\n", a, b, err)
```

```text
0 0.257142857143 <nil>
```

- **Method:** It uses closed formulas for each family.

### `RecurrenceCoefficientsU`

- **In plain words:** Tells you the two recurrence numbers `alpha_k` and `beta_k` of `recurrence_coefficients` for family parameters with an uncertainty, together with the uncertainty of each result. Use it when a parameter of the family is a measured number.

- **Call:** `func RecurrenceCoefficientsU(kind FamilyKind, k int, a, b Measured) (CoefficientsU, error)`.

- **Inputs:** `kind` and `k` as in `RecurrenceCoefficients`; `a` and `b` are the measured family parameters (a parameter that the family does not use is ignored).

- **Result:** `CoefficientsU` with `Alpha` and `Beta`, each an `Uncertain` with the bits of the plain value and the standard deviation from the exact gradient.

- **Errors:** a parameter outside its range raises the same error as the plain call (for example `lambda` equal to 0); a negative, infinite or NaN standard deviation raises the bad standard deviation error.

### `RecurrenceCoefficientsPropagate`

- **In plain words:** Tells you `alpha_k` and `beta_k` with their uncertainty and the full gradient. Use it when the two family parameters are correlated or when you need the partial derivatives.

- **Call:** `func RecurrenceCoefficientsPropagate(kind FamilyKind, k int, values, stdDevs []float64, corr [][]float64) (PropagatedCoefficients, error)`.

- **Inputs:** `values` and `stdDevs` hold `a` and `b`; `corr` is a correlation matrix or `nil` for independent inputs.

- **Result:** `PropagatedCoefficients` with `Alpha` and `Beta`, each a `Propagated` with the full gradient over `a` and `b`.

- **Errors:** a parameter outside its range raises the same error as the plain call (for example `lambda` equal to 0); a negative, infinite or NaN standard deviation raises the bad standard deviation error.

### `RecurrenceTable`

- **In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

- **Call:** `func RecurrenceTable[T Float](family Family[T], alpha, beta []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | `Family[T]` | Its shape parameters have no unit. | the family, as a `Family` value (for example `Legendre[float64]()` or `Jacobi(alpha, beta)`). Laguerre and Jacobi need `alpha` and Jacobi needs `beta`, each finite and greater than -1. Gegenbauer needs `lambda`, finite, greater than -1/2 and not 0. | none |
| `alpha` | `[]T` | none | the list that receives the first number of each pair. | It must have 1 or more entries, and at most 1,048,577. |
| `beta` | `[]T` | none | the list that receives the second number of each pair. | It must have the same length as `alpha`. |

- **Result:** An `error` (nil on success). On success, `alpha[k]` and `beta[k]` hold the pair for step `k`.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `alpha` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `alpha` has more than 1,048,577 entries. Correct: Use a smaller order or a shorter slice.
- `*LengthMismatchError`, for `errors.Is` use `ErrLengthMismatch`. Cause: `beta` and `alpha` have different lengths. Correct: Make the slices the length that the call needs.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: A shape parameter of `family` is NaN, infinite or outside its allowed range. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
alpha := make([]float64, 3)
beta := make([]float64, 3)
err := orthopoly.RecurrenceTable(orthopoly.Legendre[float64](), alpha, beta)
fmt.Printf("%.12g %.12g %v\n", alpha, beta, err)
```

```text
[0 0 0] [2 0.333333333333 0.266666666667] <nil>
```

- **Method:** It uses closed formulas for each family.

### `GaussLegendre`

- **In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

- **Call:** `func GaussLegendre[T Float](nodes, weights []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nodes` | `[]T` | none | the list that receives the nodes. The caller makes it. Its length is the number of nodes. | It must have 1 or more entries, and at most 1,048,576. |
| `weights` | `[]T` | none | the list that receives the weights. | It must have the same length as `nodes`. |

- **Result:** An `error` (nil on success). On success, `nodes` and `weights` hold the rule.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `nodes` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `nodes` has more than 1,048,576 entries. Correct: Use a smaller order or a shorter slice.
- `*LengthMismatchError`, for `errors.Is` use `ErrLengthMismatch`. Cause: `weights` has a different length than `nodes`. Correct: Make the slices the length that the call needs.
- `*NoConvergenceError`, for `errors.Is` use `ErrNoConvergence`. Cause: The method does not converge. Correct: Check the nodes and weights; the method found no result for this input.

- **Example:**

```go
nodes := make([]float64, 3)
weights := make([]float64, 3)
err := orthopoly.GaussLegendre(nodes, weights)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
```

```text
[-0.774596669241 0 0.774596669241] [0.555555555556 0.888888888889 0.555555555556] <nil>
```

- **Method:** It refines each node with Newton steps on the Legendre polynomial.

### `GaussLobattoLegendre`

- **In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

- **Call:** `func GaussLobattoLegendre[T Float](nodes, weights []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nodes` | `[]T` | none | the list that receives the nodes. The caller makes it. Its length is the number of nodes. It needs at least 2 nodes. | It must have 1 or more entries, and at most 1,048,576. |
| `weights` | `[]T` | none | the list that receives the weights. | It must have the same length as `nodes`. |

- **Result:** An `error` (nil on success). On success, `nodes` and `weights` hold the rule.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `nodes` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `nodes` has more than 1,048,576 entries. Correct: Use a smaller order or a shorter slice.
- `*LengthMismatchError`, for `errors.Is` use `ErrLengthMismatch`. Cause: `weights` has a different length than `nodes`. Correct: Make the slices the length that the call needs.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `nodes` has exactly 1 entry. Correct: Give a finite value that is inside its limits.
- `*NoConvergenceError`, for `errors.Is` use `ErrNoConvergence`. Cause: The Newton steps do not converge in 64 steps. Then the outputs may be partly written. Correct: Check the nodes and weights; the method found no result for this input.

- **Example:**

```go
nodes := make([]float64, 3)
weights := make([]float64, 3)
err := orthopoly.GaussLobattoLegendre(nodes, weights)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
```

```text
[-1 -0 1] [0.333333333333 1.33333333333 0.333333333333] <nil>
```

- **Method:** It finds the inner nodes with Newton steps on the slope of a Legendre polynomial.

### `GaussRadauLegendre`

- **In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

- **Call:** `func GaussRadauLegendre[T Float](nodes, weights []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nodes` | `[]T` | none | the list that receives the nodes. The caller makes it. Its length is the number of nodes. One node is allowed. | It must have 1 or more entries, and at most 1,048,576. |
| `weights` | `[]T` | none | the list that receives the weights. | It must have the same length as `nodes`. |

- **Result:** An `error` (nil on success). On success, `nodes` and `weights` hold the rule.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `nodes` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `nodes` has more than 1,048,576 entries. Correct: Use a smaller order or a shorter slice.
- `*LengthMismatchError`, for `errors.Is` use `ErrLengthMismatch`. Cause: `weights` has a different length than `nodes`. Correct: Make the slices the length that the call needs.
- `*NoConvergenceError`, for `errors.Is` use `ErrNoConvergence`. Cause: The Newton steps do not converge in 64 steps. Then the outputs may be partly written. Correct: Check the nodes and weights; the method found no result for this input.

- **Example:**

```go
nodes := make([]float64, 3)
weights := make([]float64, 3)
err := orthopoly.GaussRadauLegendre(nodes, weights)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
```

```text
[-1 -0.289897948557 0.689897948557] [0.222222222222 1.02497165238 0.752806125401] <nil>
```

- **Method:** It finds the other nodes with Newton steps on a mix of two Legendre polynomials.

### `GaussChebyshevT`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

- **Call:** `func GaussChebyshevT[T Float](nodes, weights []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nodes` | `[]T` | none | the list that receives the nodes. The caller makes it. Its length is the number of nodes. | It must have 1 or more entries, and at most 1,048,576. |
| `weights` | `[]T` | none | the list that receives the weights. | It must have the same length as `nodes`. |

- **Result:** An `error` (nil on success). On success, `nodes` and `weights` hold the rule.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `nodes` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `nodes` has more than 1,048,576 entries. Correct: Use a smaller order or a shorter slice.
- `*LengthMismatchError`, for `errors.Is` use `ErrLengthMismatch`. Cause: `weights` has a different length than `nodes`. Correct: Make the slices the length that the call needs.

- **Example:**

```go
nodes := make([]float64, 3)
weights := make([]float64, 3)
err := orthopoly.GaussChebyshevT(nodes, weights)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
```

```text
[-0.866025403784 0 0.866025403784] [1.0471975512 1.0471975512 1.0471975512] <nil>
```

- **Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### `GaussChebyshevU`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

- **Call:** `func GaussChebyshevU[T Float](nodes, weights []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nodes` | `[]T` | none | the list that receives the nodes. The caller makes it. Its length is the number of nodes. | It must have 1 or more entries, and at most 1,048,576. |
| `weights` | `[]T` | none | the list that receives the weights. | It must have the same length as `nodes`. |

- **Result:** An `error` (nil on success). On success, `nodes` and `weights` hold the rule.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `nodes` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `nodes` has more than 1,048,576 entries. Correct: Use a smaller order or a shorter slice.
- `*LengthMismatchError`, for `errors.Is` use `ErrLengthMismatch`. Cause: `weights` has a different length than `nodes`. Correct: Make the slices the length that the call needs.

- **Example:**

```go
nodes := make([]float64, 3)
weights := make([]float64, 3)
err := orthopoly.GaussChebyshevU(nodes, weights)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
```

```text
[-0.707106781187 0 0.707106781187] [0.392699081699 0.785398163397 0.392699081699] <nil>
```

- **Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### `GaussHermite`

- **In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

- **Call:** `func GaussHermite[T Float](nodes, weights, work []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nodes` | `[]T` | none | the list that receives the nodes. The caller makes it. Its length is the number of nodes. | It must have 1 or more entries, and at most 1,048,576. |
| `weights` | `[]T` | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `work` | `[]T` | none | scratch space that the function overwrites. | It must have the same length as `nodes`. |

- **Result:** An `error` (nil on success). On success, `nodes` and `weights` hold the rule.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `nodes` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `nodes` has more than 1,048,576 entries. Correct: Use a smaller order or a shorter slice.
- `*LengthMismatchError`, for `errors.Is` use `ErrLengthMismatch`. Cause: `weights` or `work` has a different length than `nodes`. Correct: Make the slices the length that the call needs.
- `*NoConvergenceError`, for `errors.Is` use `ErrNoConvergence`. Cause: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Correct: Check the nodes and weights; the method found no result for this input.

- **Example:**

```go
nodes := make([]float64, 3)
weights := make([]float64, 3)
work := make([]float64, 3)
err := orthopoly.GaussHermite(nodes, weights, work)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
```

```text
[-1.22474487139 0 1.22474487139] [0.295408975151 1.1816359006 0.295408975151] <nil>
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `GaussHermiteE`

- **In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

- **Call:** `func GaussHermiteE[T Float](nodes, weights, work []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nodes` | `[]T` | none | the list that receives the nodes. The caller makes it. Its length is the number of nodes. | It must have 1 or more entries, and at most 1,048,576. |
| `weights` | `[]T` | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `work` | `[]T` | none | scratch space that the function overwrites. | It must have the same length as `nodes`. |

- **Result:** An `error` (nil on success). On success, `nodes` and `weights` hold the rule.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `nodes` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `nodes` has more than 1,048,576 entries. Correct: Use a smaller order or a shorter slice.
- `*LengthMismatchError`, for `errors.Is` use `ErrLengthMismatch`. Cause: `weights` or `work` has a different length than `nodes`. Correct: Make the slices the length that the call needs.
- `*NoConvergenceError`, for `errors.Is` use `ErrNoConvergence`. Cause: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Correct: Check the nodes and weights; the method found no result for this input.

- **Example:**

```go
nodes := make([]float64, 3)
weights := make([]float64, 3)
work := make([]float64, 3)
err := orthopoly.GaussHermiteE(nodes, weights, work)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
```

```text
[-1.73205080757 0 1.73205080757] [0.417771379105 1.67108551642 0.417771379105] <nil>
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `GaussLaguerre`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

- **Call:** `func GaussLaguerre[T Float](nodes, weights, work []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nodes` | `[]T` | none | the list that receives the nodes. The caller makes it. Its length is the number of nodes. | It must have 1 or more entries, and at most 1,048,576. |
| `weights` | `[]T` | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `work` | `[]T` | none | scratch space that the function overwrites. | It must have the same length as `nodes`. |

- **Result:** An `error` (nil on success). On success, `nodes` and `weights` hold the rule.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `nodes` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `nodes` has more than 1,048,576 entries. Correct: Use a smaller order or a shorter slice.
- `*LengthMismatchError`, for `errors.Is` use `ErrLengthMismatch`. Cause: `weights` or `work` has a different length than `nodes`. Correct: Make the slices the length that the call needs.
- `*NoConvergenceError`, for `errors.Is` use `ErrNoConvergence`. Cause: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Correct: Check the nodes and weights; the method found no result for this input.

- **Example:**

```go
nodes := make([]float64, 3)
weights := make([]float64, 3)
work := make([]float64, 3)
err := orthopoly.GaussLaguerre(nodes, weights, work)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
```

```text
[0.415774556783 2.29428036028 6.28994508294] [0.711093009929 0.278517733569 0.0103892565016] <nil>
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `GaussGenLaguerre`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

- **Call:** `func GaussGenLaguerre[T Float](alpha T, nodes, weights, work []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | `T` | It is a number with no unit. | the shape parameter. | It must be finite and greater than -1. |
| `nodes` | `[]T` | none | the list that receives the nodes. The caller makes it. Its length is the number of nodes. | It must have 1 or more entries, and at most 1,048,576. |
| `weights` | `[]T` | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `work` | `[]T` | none | scratch space that the function overwrites. | It must have the same length as `nodes`. |

- **Result:** An `error` (nil on success). On success, `nodes` and `weights` hold the rule.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `nodes` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `nodes` has more than 1,048,576 entries. Correct: Use a smaller order or a shorter slice.
- `*LengthMismatchError`, for `errors.Is` use `ErrLengthMismatch`. Cause: `weights` or `work` has a different length than `nodes`. Correct: Make the slices the length that the call needs.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `alpha` is NaN, infinite or outside its allowed range. Correct: Give a finite value that is inside its limits.
- `*NoConvergenceError`, for `errors.Is` use `ErrNoConvergence`. Cause: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Correct: Check the nodes and weights; the method found no result for this input.

- **Example:**

```go
nodes := make([]float64, 3)
weights := make([]float64, 3)
work := make([]float64, 3)
err := orthopoly.GaussGenLaguerre(0.5, nodes, weights, work)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
```

```text
[0.666325907702 2.80077505415 7.03289903815] [0.56718627784 0.305371768845 0.0136688787679] <nil>
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `GaussGegenbauer`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

- **Call:** `func GaussGegenbauer[T Float](lambda T, nodes, weights, work []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | `T` | It is a number with no unit. | the shape parameter. | It must be finite, greater than -1/2 and not 0. |
| `nodes` | `[]T` | none | the list that receives the nodes. The caller makes it. Its length is the number of nodes. | It must have 1 or more entries, and at most 1,048,576. |
| `weights` | `[]T` | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `work` | `[]T` | none | scratch space that the function overwrites. | It must have the same length as `nodes`. |

- **Result:** An `error` (nil on success). On success, `nodes` and `weights` hold the rule.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `nodes` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `nodes` has more than 1,048,576 entries. Correct: Use a smaller order or a shorter slice.
- `*LengthMismatchError`, for `errors.Is` use `ErrLengthMismatch`. Cause: `weights` or `work` has a different length than `nodes`. Correct: Make the slices the length that the call needs.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `lambda` is NaN, infinite or outside its allowed range. Correct: Give a finite value that is inside its limits.
- `*NoConvergenceError`, for `errors.Is` use `ErrNoConvergence`. Cause: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Correct: Check the nodes and weights; the method found no result for this input.

- **Example:**

```go
nodes := make([]float64, 3)
weights := make([]float64, 3)
work := make([]float64, 3)
err := orthopoly.GaussGegenbauer(1.5, nodes, weights, work)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
```

```text
[-0.654653670708 0 0.654653670708] [0.311111111111 0.711111111111 0.311111111111] <nil>
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `GaussJacobi`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

- **Call:** `func GaussJacobi[T Float](alpha, beta T, nodes, weights, work []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | `T` | It is a number with no unit. | the first shape parameter. | It must be finite and greater than -1. |
| `beta` | `T` | It is a number with no unit. | the second shape parameter. | It must be finite and greater than -1. |
| `nodes` | `[]T` | none | the list that receives the nodes. The caller makes it. Its length is the number of nodes. | It must have 1 or more entries, and at most 1,048,576. |
| `weights` | `[]T` | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `work` | `[]T` | none | scratch space that the function overwrites. | It must have the same length as `nodes`. |

- **Result:** An `error` (nil on success). On success, `nodes` and `weights` hold the rule.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `nodes` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `nodes` has more than 1,048,576 entries. Correct: Use a smaller order or a shorter slice.
- `*LengthMismatchError`, for `errors.Is` use `ErrLengthMismatch`. Cause: `weights` or `work` has a different length than `nodes`. Correct: Make the slices the length that the call needs.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `alpha` or `beta` is NaN, infinite or outside its allowed range. Correct: Give a finite value that is inside its limits.
- `*NoConvergenceError`, for `errors.Is` use `ErrNoConvergence`. Cause: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Correct: Check the nodes and weights; the method found no result for this input.

- **Example:**

```go
nodes := make([]float64, 3)
weights := make([]float64, 3)
work := make([]float64, 3)
err := orthopoly.GaussJacobi(0.5, 1.5, nodes, weights, work)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
```

```text
[-0.537986204352 0.152828863865 0.760157340487] [0.241593923126 0.803073960008 0.526128443661] <nil>
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `GaussFromRecurrence`

- **In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

- **Call:** `func GaussFromRecurrence[T Float](alpha, beta, nodes, weights, work []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | `[]T` | It has the unit of your variable. | the first number of each recurrence pair. | Each entry must be finite. |
| `beta` | `[]T` | Entry 0 is the total mass; it sets the unit of the weights. | the second number of each recurrence pair. Give the monic form, not the orthonormal form. | Each entry must be finite and greater than 0. |
| `nodes` | `[]T` | none | lists that the caller makes. The nodes come out sorted. | All five lists must have the same length, from 1 to 1,048,576. |
| `weights` | `[]T` | none | lists that the caller makes. The nodes come out sorted. | All five lists must have the same length, from 1 to 1,048,576. |
| `work` | `[]T` | none | lists that the caller makes. The nodes come out sorted. | All five lists must have the same length, from 1 to 1,048,576. |

- **Result:** An `error` (nil on success). On success, `nodes` and `weights` hold the rule.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `alpha` (the first list) is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: The length is above 1,048,576. Correct: Use a smaller order or a shorter slice.
- `*LengthMismatchError`, for `errors.Is` use `ErrLengthMismatch`. Cause: The five lists have different lengths. Correct: Make the slices the length that the call needs.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: An entry of `alpha` is NaN or infinite, or an entry of `beta` is NaN, infinite or not above 0. Correct: Give a finite value that is inside its limits.
- `*NoConvergenceError`, for `errors.Is` use `ErrNoConvergence`. Cause: The method uses more than 30 times the length of QL sweeps, a value overflows, or a node or weight cannot be stored. Correct: Check the nodes and weights; the method found no result for this input.

- **Example:**

```go
alpha := make([]float64, 3)
beta := make([]float64, 3)
_ = orthopoly.RecurrenceTable(orthopoly.Legendre[float64](), alpha, beta)
nodes := make([]float64, 3)
weights := make([]float64, 3)
work := make([]float64, 3)
err := orthopoly.GaussFromRecurrence(alpha, beta, nodes, weights, work)
fmt.Printf("%.12g %.12g %v\n", nodes, weights, err)
```

```text
[-0.774596669241 0 0.774596669241] [0.555555555556 0.888888888889 0.555555555556] <nil>
```

- **Method:** It finds the nodes as the eigenvalues of a small matrix that the coefficients make (Golub–Welsch method).

### `ChebyshevSeries`

- **In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

- **Call:** `func ChebyshevSeries[T Float](coeffs []T, x T) (T, error)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coeffs` | `[]T` | They have the unit of the curve. | the factor of each polynomial; entry `k` goes with order `k`. | It must have 1 or more entries. Each entry must be finite. |
| `x` | `T` | It has no unit. | the point. The accuracy limits hold for `x` from -1 to 1. | It must be finite. |

- **Result:** A value of type `T` and an `error`. The value of the sum, as a number of the same type as `x`.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `coeffs` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `coeffs` has more than 1,048,577 entries. Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: An entry of `coeffs` is NaN or infinite. Correct: Give a finite value that is inside its limits.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
v, err := orthopoly.ChebyshevSeries([]float64{1, 2, 3}, 0.5)
fmt.Printf("%.12g %v\n", v, err)
```

```text
0.5 <nil>
```

- **Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### `LegendreSeries`

- **In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

- **Call:** `func LegendreSeries[T Float](coeffs []T, x T) (T, error)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coeffs` | `[]T` | They have the unit of the curve. | the factor of each polynomial; entry `k` goes with order `k`. | It must have 1 or more entries. Each entry must be finite. |
| `x` | `T` | It has no unit. | the point. The accuracy limits hold for `x` from -1 to 1. | It must be finite. |

- **Result:** A value of type `T` and an `error`. The value of the sum, as a number of the same type as `x`.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `coeffs` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `coeffs` has more than 1,048,577 entries. Correct: Use a smaller order or a shorter slice.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: An entry of `coeffs` is NaN or infinite. Correct: Give a finite value that is inside its limits.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: `x` is NaN or infinite. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
v, err := orthopoly.LegendreSeries([]float64{1, 2, 3}, 0.5)
fmt.Printf("%.12g %v\n", v, err)
```

```text
1.625 <nil>
```

- **Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### `Stieltjes`

- **In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

- **Call:** `func Stieltjes[T Float](nodes, weights, alpha, beta, work []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nodes` | `[]T` | none | the points, `N` of them, in the unit of your variable. | Each must be finite. `N` is from 1 to 1,048,576. |
| `weights` | `[]T` | none | the mass of each point, `N` of them. | Each must be finite and greater than 0. |
| `alpha` | `[]T` | none | lists that receive the coefficients. | They must have the same length, from 1 up to `N`. |
| `beta` | `[]T` | none | lists that receive the coefficients. | They must have the same length, from 1 up to `N`. |
| `work` | `[]T` | none | scratch space of exactly 2 times `N` entries. | none |

- **Result:** An `error` (nil on success). On success, `alpha` and `beta` hold the coefficients. `beta[0]` is the total mass.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `nodes` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `nodes` has more than 1,048,576 entries. Correct: Use a smaller order or a shorter slice.
- `*LengthMismatchError`, for `errors.Is` use `ErrLengthMismatch`. Cause: `weights`, `alpha`, `beta` or `work` has a wrong length. Correct: Make the slices the length that the call needs.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: A node is NaN or infinite, or a weight is NaN, infinite or not above 0. Correct: Give a finite value that is inside its limits.
- `*NoConvergenceError`, for `errors.Is` use `ErrNoConvergence`. Cause: A residual norm is not above 0 or is not finite. This happens when there are too few different points. Correct: Check the nodes and weights; the method found no result for this input.

- **Example:**

```go
nodes := []float64{-1, 0, 1, 2}
weights := []float64{1, 1, 1, 1}
alpha := make([]float64, 3)
beta := make([]float64, 3)
work := make([]float64, 8)
err := orthopoly.Stieltjes(nodes, weights, alpha, beta, work)
fmt.Printf("%.12g %.12g %v\n", alpha, beta, err)
```

```text
[0.5 0.5 0.5] [4 1.25 0.8] <nil>
```

- **Method:** It builds each polynomial from the two before it and measures its size with the weights (the discrete Stieltjes procedure).

### `Lanczos`

- **In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

- **Call:** `func Lanczos[T Float](nodes, weights, alpha, beta, work []T) error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nodes` | `[]T` | none | the points, `N` of them, in the unit of your variable. | Each must be finite. `N` is from 1 to 1,048,576. |
| `weights` | `[]T` | none | the mass of each point, `N` of them. | Each must be finite and greater than 0. |
| `alpha` | `[]T` | none | lists that receive the coefficients. | They must have the same length, from 1 up to `N`. |
| `beta` | `[]T` | none | lists that receive the coefficients. | They must have the same length, from 1 up to `N`. |
| `work` | `[]T` | none | scratch space of exactly 2 times `N` entries. | none |

- **Result:** An `error` (nil on success). On success, `alpha` and `beta` hold the coefficients. `beta[0]` is the total mass.

- **Errors:**

- `*EmptySliceError`, for `errors.Is` use `ErrEmptySlice`. Cause: `nodes` is empty. Correct: Give a slice with at least one entry.
- `*OrderTooLargeError`, for `errors.Is` use `ErrOrderTooLarge`. Cause: `nodes` has more than 1,048,576 entries. Correct: Use a smaller order or a shorter slice.
- `*LengthMismatchError`, for `errors.Is` use `ErrLengthMismatch`. Cause: `weights`, `alpha`, `beta` or `work` has a wrong length. Correct: Make the slices the length that the call needs.
- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: A node is NaN or infinite, or a weight is NaN, infinite or not above 0. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
nodes := []float64{-1, 0, 1, 2}
weights := []float64{1, 1, 1, 1}
alpha := make([]float64, 3)
beta := make([]float64, 3)
work := make([]float64, 8)
err := orthopoly.Lanczos(nodes, weights, alpha, beta, work)
fmt.Printf("%.12g %.12g %v\n", alpha, beta, err)
```

```text
[0.5 0.5 0.5] [4 1.25 0.8] <nil>
```

- **Method:** It turns the problem into a matrix and reduces it with plane rotations (the Lanczos method).

### `Family.Check`

- **In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

- **Call:** `func (f Family[T]) Check() error`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f (receiver)` | `Family[T]` | Shape parameters have no unit. | the family. Laguerre and Jacobi need `alpha` greater than -1, and Jacobi needs `beta` greater than -1. Gegenbauer needs `lambda` greater than -1/2 and not 0. | All must be finite. |

- **Result:** An `error` (nil on success). Nothing on success.

- **Errors:**

- `*InvalidInputError`, for `errors.Is` use `ErrInvalidInput`. Cause: A shape parameter is NaN, infinite or outside its allowed range. Correct: Give a finite value that is inside its limits.

- **Example:**

```go
fmt.Println(orthopoly.Jacobi(0.5, 1.5).Check())
fmt.Println(orthopoly.Laguerre(-2.0).Check())
```

```text
<nil>
invalid input alpha: must be finite and greater than -1
```

- **Method:** It compares each parameter with its bound.

### `Family.Support`

- **In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

- **Call:** `func (f Family[T]) Support() (lo, hi T)`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f (receiver)` | `Family[T]` | none | the family. | none |

- **Result:** Go type `Support() (lo, hi T)`. A pair with the low end and the high end of the range. An end can be infinite.

- **Errors:**

- None. This function gives no error.

- **Example:**

```go
lo, hi := orthopoly.Laguerre(0.5).Support()
fmt.Println(lo, hi)
```

```text
0 +Inf
```

- **Method:** It reads the range from a table of families.

### `Family.IsSymmetric`

- **In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

- **Call:** `func (f Family[T]) IsSymmetric() bool`. For single precision, give `float32` values: the type `T` is then `float32` and so is the result.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f (receiver)` | `Family[T]` | none | the family. | none |

- **Result:** Go type `IsSymmetric() bool`. `true` or `false`.

- **Errors:**

- None. This function gives no error.

- **Example:**

```go
fmt.Println(orthopoly.Legendre[float64]().IsSymmetric(), orthopoly.Laguerre(0.5).IsSymmetric())
```

```text
true false
```

- **Method:** It reads the answer from a table of families.

## Errors

Each function returns an `error`. It is `nil` when the call works. When the call fails, the function does not change the slices that you gave it, unless its section says so. Each error is a pointer to one of five types. Each type has a sentinel value for `errors.Is`. Use `errors.As` with a pointer to the type to read its fields.

| Type | Sentinel for `errors.Is` | Fields | Text |
| --- | --- | --- | --- |
| `*InvalidInputError` | `ErrInvalidInput` | `Name`, `Reason` | `invalid input <name>: <reason>` |
| `*OrderTooLargeError` | `ErrOrderTooLarge` | `Name`, `Value`, `Max` | `<name> = <value> is above the limit <max>` |
| `*LengthMismatchError` | `ErrLengthMismatch` | `Name`, `Expected`, `Found` | `slice <name> has length <found>, it must have length <expected>` |
| `*EmptySliceError` | `ErrEmptySlice` | `Name` | `slice <name> is empty` |
| `*NoConvergenceError` | `ErrNoConvergence` | `Reason` | `no convergence: <reason>` |

A negative order is an `InvalidInputError`. An order above `MaxOrder` is an `OrderTooLargeError`.

## Number types

- Every function takes `float32` or `float64`. Go infers the type from your arguments. `float32` has about 7 digits. `float64` has about 16 digits.
- All values of one call have the same type `T`. Do not mix `float32` and `float64` in one call.
- An order is an `int`. The largest order is the constant `MaxOrder`, which is 1,048,576. A slice of orders can have 1,048,577 entries at most.
- Slices belong to the caller. You make them. The function fills them. The length of a slice sets how many orders or nodes you get.
- NaN means "not a number". The functions give an `InvalidInputError` for NaN and for infinite inputs. A result can be infinite when a value is too large for the type.

## Accuracy

The Rust core was compared with reference values. These were calculated with mpmath at 60 digits, and with scipy or a second formula. The [validation report](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/validation-report.json) lists each routine that has reference rows, for `float64` and `float32`.

Each error in the report is a scaled error: the difference from the reference, divided by a size that the report defines. The largest scaled error is 9831.0 for `float64` (routine `gauss_radau_legendre`) and 883.0 for `float32` (routine `gauss_radau_legendre`). Do not read these as absolute errors. Measured coverage is not a promise of accuracy for each accepted input.

The Go module is a port of the Rust core. The Go tests compare it with the results of the core:

- The polynomial values, the slopes, the `All` forms, the series, `GaussFromRecurrence`, `Stieltjes` and `Lanczos` give the same bits as the Rust core for the same inputs.
- The Gauss-Chebyshev, Gauss-Legendre, Gauss-Lobatto and Gauss-Radau rules, the recurrence coefficients and the six classical rules can differ in the last digits. They agree within the tolerances of the reference tables of the tests.

Not in this language: chebyshev_t_u, chebyshev_t_propagate, chebyshev_t_with_derivative_u, chebyshev_t_with_derivative_propagate, chebyshev_u_with_derivative_u, chebyshev_u_with_derivative_propagate, gegenbauer_c_u, gegenbauer_c_propagate, gegenbauer_c_with_derivative_u, gegenbauer_c_with_derivative_propagate, hermite_h_u, hermite_h_propagate, hermite_h_with_derivative_u, hermite_h_with_derivative_propagate, hermite_he_u, hermite_he_propagate, hermite_he_with_derivative_u, hermite_he_with_derivative_propagate, jacobi_p_u, jacobi_p_propagate, jacobi_p_with_derivative_u, jacobi_p_with_derivative_propagate, laguerre_l_u, laguerre_l_propagate, laguerre_l_with_derivative_u, laguerre_l_with_derivative_propagate, gen_laguerre_l_u, gen_laguerre_l_propagate, gen_laguerre_l_with_derivative_u, gen_laguerre_l_with_derivative_propagate, legendre_p_u, legendre_p_propagate, legendre_p_with_derivative_u, legendre_p_with_derivative_propagate

## Release notes

### Go 0.1.2 (no release date yet)

- First Go release. Install it with `go get ricemath.com/orthopoly@v0.1.2`.
- Legendre, Chebyshev, Hermite, Laguerre, Gegenbauer and Jacobi polynomials, with slopes and fill forms.
- Chebyshev and Legendre series.
- Recurrence coefficients and recurrence tables.
- Gauss rules: `GaussFromRecurrence`, Legendre, Lobatto, Radau, Chebyshev, Hermite, Laguerre, Gegenbauer and Jacobi.
- `Stieltjes` and `Lanczos`.

The full list of changes of the whole library is in [CHANGELOG.md](https://github.com/ricemath/ricemath-orthopoly/blob/main/CHANGELOG.md). The changes of the Go module are in [go/CHANGELOG.md](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-orthopoly/issues).

## Technical notes

These notes are for people who work on the module.

- Each release will be the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise.
- The values, slopes, fill forms, series, `GaussFromRecurrence`, `Stieltjes` and `Lanczos` use only IEEE operations, `sqrt` and `hypot`. `math.Hypot` differs from libm, so `go/libm.go` ports `hypot` and `hypotf` from libm 0.2.16.
- The Gauss-Chebyshev nodes and the Gauss-Legendre, Lobatto and Radau rules use `cos` and `sin` of Go `math`, which can differ from libm. The recurrence coefficients, the recurrence table and the six classical rules use `exp`, `ln` or `lgamma` of Go `math` where `beta_0` or a normalization needs them.
- A product that feeds a sum is written `T(x*y) + z`, so no processor fuses it into an FMA.
- The package `ricemath.com/orthopoly/cgo` calls the C library of the repository. It builds only with the build tag `ricemath_capi`.
- The Go examples of this page are run by `go/docs_test.go`. The test compares the output of each example with the text block after it.
- More documents: [docs/go.md](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/go.md), [go/INSTALL.md](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/INSTALL.md) and the [package reference](https://pkg.go.dev/ricemath.com/orthopoly).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

