# ricemath-orthopoly for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-orthopoly/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orthopoly/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orthopoly/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orthopoly/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orthopoly/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orthopoly/blob/main/cobol/README.md)

This library evaluates orthogonal polynomials, their derivatives and series.
It also makes Gauss quadrature rules and monic recurrence coefficients.
Visual Basic (VB.NET) calls the C# assembly `RiceMath.Orthopoly`, which calls the C library.
The page is for VB.NET with .NET 10 or newer. VBA in Office is not covered: see the [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) page.
There is no second wrapper. The namespace is `RiceMath.Orthopoly` and the class is `Orthopoly`.

## Install

```text
dotnet add package RiceMath.Orthopoly --version 0.1.2
```

If the registry does not have this version, build it from the source. Use the .NET 10 SDK and a Rust toolchain.

1. Build the C library from the root of a copy of this repository:

```text
cargo build --release -p ricemath-orthopoly-capi
```

2. In your project file, add a project reference to the C# assembly:

```xml
<ItemGroup>
  <ProjectReference Include="csharp/src/RiceMath.Orthopoly.csproj" />
</ItemGroup>
```

Use the path from your project file to the copy of this repository.

3. Set the environment variable `RICEMATH_ORTHOPOLY_LIB` to the full path of the C library
(in `target/release/` of the copy). The file is `libricemath_orthopoly_capi.so` on Linux,
`libricemath_orthopoly_capi.dylib` on macOS and `ricemath_orthopoly_capi.dll` on Windows.

When the variable is not set, the loader looks next to the assembly, then in the system search path.
When it finds nothing, the error names the variable and the file name that it expected.

## Example

```vb
Imports RiceMath.Orthopoly

Module Example
    Sub Main()
        Console.WriteLine(Orthopoly.LegendreP(New UIntPtr(2UL), 0.5))
    End Sub
End Module
```

Output:

```text
-0.125
```

## Errors

A rejected call throws `OrthopolyException`. No numeric status code comes back to you.
`Kind` is an `ErrorKind`. `Name` and `Reason` are the text of the C detail.
`Value` and `Limit` are the counts of the C detail. For example:

```vb
Imports RiceMath.Orthopoly

Module ErrorExample
    Sub Main()
        Try
            Orthopoly.LegendreP(New UIntPtr(Orthopoly.MaxOrder().ToUInt64() + 1UL), 0.5)
        Catch ex As OrthopolyException
            Console.WriteLine(ex.Kind)
            Console.WriteLine(ex.Name)
            Console.WriteLine(ex.Limit)
        End Try
    End Sub
End Module
```

Output:

```text
OrderTooLarge
n
1048576
```

## Inputs and results

Numbers have no unit. Counts and orders are whole numbers with no unit (`nuint` in the signatures, `UIntPtr` in Visual Basic: write `New UIntPtr(2UL)`).
Floating inputs must be finite. Each method has a `Double` form and a `Single` form.
A slice is an array or a `ReadOnlySpan(Of Double)`.
`Derivative`, `Support`, `RecurrencePair`, `Rule` and `MonicPairs` are structures; the `Single` forms end in `F32`.
Separate calls can run on separate threads.

## Numbers with a standard deviation

Give `New Measured(value, stdDev)` for each real input, in the order of the plain method.
The order `n` stays a plain number. Use `Measured.Exact(x)` for an input with no uncertainty.
The call returns a `MeasuredResult` (or a pair of them). Read `Value`, `StdDev` and `Gradient` (the partial derivatives).
When `IsAvailable` is `False`, `Reason` tells why, and `Value` throws. `Warnings` holds a note for each input that is near a limit.

```vb
Dim r As MeasuredDerivative = Orthopoly.LegendrePWithDerivative(New UIntPtr(3UL), New Measured(0.5, 0.1))
Console.WriteLine(r.Value.StdDev)
```

## Functions

Each function is a `Shared` method of `Orthopoly`. The signatures in the table are written as in C#:
read `double` as `Double`, `float` as `Single`, `nuint` as `UIntPtr` and `ReadOnlySpan<double>` as `ReadOnlySpan(Of Double)`.
The page [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) has the inputs and the result of each one.

| Function | Signature |
| --- | --- |
| `LegendreP` | `double LegendreP(nuint n, double x)` |
| `LegendrePWithDerivative` | `Derivative LegendrePWithDerivative(nuint n, double x)` |
| `LegendrePAll` | `double[] LegendrePAll(double x, int len)` |
| `ChebyshevT` | `double ChebyshevT(nuint n, double x)` |
| `ChebyshevTWithDerivative` | `Derivative ChebyshevTWithDerivative(nuint n, double x)` |
| `ChebyshevTAll` | `double[] ChebyshevTAll(double x, int len)` |
| `ChebyshevU` | `double ChebyshevU(nuint n, double x)` |
| `ChebyshevUWithDerivative` | `Derivative ChebyshevUWithDerivative(nuint n, double x)` |
| `ChebyshevUAll` | `double[] ChebyshevUAll(double x, int len)` |
| `HermiteH` | `double HermiteH(nuint n, double x)` |
| `HermiteHWithDerivative` | `Derivative HermiteHWithDerivative(nuint n, double x)` |
| `HermiteHAll` | `double[] HermiteHAll(double x, int len)` |
| `HermiteHe` | `double HermiteHe(nuint n, double x)` |
| `HermiteHeWithDerivative` | `Derivative HermiteHeWithDerivative(nuint n, double x)` |
| `HermiteHeAll` | `double[] HermiteHeAll(double x, int len)` |
| `LaguerreL` | `double LaguerreL(nuint n, double x)` |
| `LaguerreLWithDerivative` | `Derivative LaguerreLWithDerivative(nuint n, double x)` |
| `LaguerreLAll` | `double[] LaguerreLAll(double x, int len)` |
| `GenLaguerreL` | `double GenLaguerreL(nuint n, double alpha, double x)` |
| `GenLaguerreLWithDerivative` | `Derivative GenLaguerreLWithDerivative(nuint n, double alpha, double x)` |
| `GenLaguerreLAll` | `double[] GenLaguerreLAll(double alpha, double x, int len)` |
| `GegenbauerC` | `double GegenbauerC(nuint n, double lambda, double x)` |
| `GegenbauerCWithDerivative` | `Derivative GegenbauerCWithDerivative(nuint n, double lambda, double x)` |
| `GegenbauerCAll` | `double[] GegenbauerCAll(double lambda, double x, int len)` |
| `JacobiP` | `double JacobiP(nuint n, double alpha, double beta, double x)` |
| `JacobiPWithDerivative` | `Derivative JacobiPWithDerivative(nuint n, double alpha, double beta, double x)` |
| `JacobiPAll` | `double[] JacobiPAll(double alpha, double beta, double x, int len)` |
| `FamilyCheck` | `void FamilyCheck(Family family, double a, double b)` |
| `FamilySupport` | `Support FamilySupport(Family family, double a, double b)` |
| `FamilyIsSymmetric` | `bool FamilyIsSymmetric(Family family, double a, double b)` |
| `RecurrenceCoefficients` | `RecurrencePair RecurrenceCoefficients(Family family, double a, double b, nuint k)` |
| `RecurrenceTable` | `MonicPairs RecurrenceTable(Family family, double a, double b, int len)` |
| `ChebyshevSeries` | `double ChebyshevSeries(ReadOnlySpan<double> coeffs, double x)` |
| `LegendreSeries` | `double LegendreSeries(ReadOnlySpan<double> coeffs, double x)` |
| `GaussLegendre` | `Rule GaussLegendre(int n)` |
| `GaussChebyshevT` | `Rule GaussChebyshevT(int n)` |
| `GaussChebyshevU` | `Rule GaussChebyshevU(int n)` |
| `GaussLobattoLegendre` | `Rule GaussLobattoLegendre(int n)` |
| `GaussRadauLegendre` | `Rule GaussRadauLegendre(int n)` |
| `GaussHermite` | `Rule GaussHermite(int n)` |
| `GaussHermiteE` | `Rule GaussHermiteE(int n)` |
| `GaussLaguerre` | `Rule GaussLaguerre(int n)` |
| `GaussGenLaguerre` | `Rule GaussGenLaguerre(double alpha, int n)` |
| `GaussGegenbauer` | `Rule GaussGegenbauer(double lambda, int n)` |
| `GaussJacobi` | `Rule GaussJacobi(double alpha, double beta, int n)` |
| `GaussFromRecurrence` | `Rule GaussFromRecurrence(ReadOnlySpan<double> alpha, ReadOnlySpan<double> beta)` |
| `Stieltjes` | `MonicPairs Stieltjes(ReadOnlySpan<double> nodes, ReadOnlySpan<double> weights, int m)` |
| `Lanczos` | `MonicPairs Lanczos(ReadOnlySpan<double> nodes, ReadOnlySpan<double> weights, int m)` |
| `Version` | `string Version()` |
| `MaxOrder` | `nuint MaxOrder()` |
| `RecurrenceCoefficientsU` | `MeasuredRecurrence RecurrenceCoefficients(Family family, Measured a, Measured b, nuint k)` |
| `RecurrenceCoefficientsPropagate` | `MeasuredRecurrence RecurrenceCoefficientsPropagate(Family family, nuint k, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)` |
| `AssocLegendreP` | `double AssocLegendreP(nuint l, nuint m, double x, Phase phase)` |
| `AssocLegendrePOrthonormal` | see the C# page |
| `AssocLegendrePSchmidt` | see the C# page |
| `ComplexSphericalHarmonic` | `SphericalValue ComplexSphericalHarmonic(nuint l, nint m, double theta, double phi, Phase phase)` |
| `RealSphericalHarmonic` | see the C# page |
| `ZernikeRadial` | `double Zernike(nuint n, nint m, double rho, double theta, ZernikeNorm norm)` |
| `ZernikeRadialWithDerivative` | see the C# page |
| `Zernike` | see the C# page |
| `ZernikeWithGradient` | see the C# page |
| `ZernikeWavefront` | `double ZernikeWavefront(ReadOnlySpan<double> coeffs, ZernikeOrder order, ZernikeNorm norm, double rho, double theta)` |
| `ZernikeWavefrontWithGradient` | see the C# page |
| `ZernikeFit` | see the C# page |
| `ZernikeRms` | see the C# page |
| `ZernikeRmsTotal` | see the C# page |
| `ZernikeOsaToNm` | `ZernikeIndex ZernikeOsaToNm(nuint j)` |
| `ZernikeNollToNm` | see the C# page |
| `ZernikeNmToOsa` | see the C# page |
| `ZernikeNmToNoll` | see the C# page |
| `ZernikeFitWorkLen` | see the C# page |

### LegendreP

**In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

### LegendrePWithDerivative

**In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

### LegendrePAll

**In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

### ChebyshevT

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

### ChebyshevTWithDerivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

### ChebyshevTAll

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

### ChebyshevU

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

### ChebyshevUWithDerivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

### ChebyshevUAll

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

### HermiteH

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

### HermiteHWithDerivative

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

### HermiteHAll

**In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

### HermiteHe

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

### HermiteHeWithDerivative

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

### HermiteHeAll

**In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

### LaguerreL

**In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

### LaguerreLWithDerivative

**In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

### LaguerreLAll

**In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

### GenLaguerreL

**In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

### GenLaguerreLWithDerivative

**In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

### GenLaguerreLAll

**In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

### GegenbauerC

**In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

### GegenbauerCWithDerivative

**In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

### GegenbauerCAll

**In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

### JacobiP

**In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

### JacobiPWithDerivative

**In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

### JacobiPAll

**In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

### FamilyCheck

**In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

### FamilySupport

**In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

### FamilyIsSymmetric

**In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

### RecurrenceCoefficients

**In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

### RecurrenceTable

**In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

### ChebyshevSeries

**In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

### LegendreSeries

**In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

### GaussLegendre

**In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

### GaussChebyshevT

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

### GaussChebyshevU

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

### GaussLobattoLegendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

### GaussRadauLegendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

### GaussHermite

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

### GaussHermiteE

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

### GaussLaguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

### GaussGenLaguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

### GaussGegenbauer

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

### GaussJacobi

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

### GaussFromRecurrence

**In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

### Stieltjes

**In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

### Lanczos

**In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

### RecurrenceCoefficientsU

**In plain words:** Tells you the two recurrence numbers `alpha_k` and `beta_k` of `recurrence_coefficients` for family parameters with an uncertainty, together with the uncertainty of each result. Use it when a parameter of the family is a measured number.

### RecurrenceCoefficientsPropagate

**In plain words:** Tells you `alpha_k` and `beta_k` with their uncertainty and the full gradient. Use it when the two family parameters are correlated or when you need the partial derivatives.

Not in this language: chebyshev_t_u, chebyshev_t_propagate, chebyshev_t_with_derivative_u, chebyshev_t_with_derivative_propagate, chebyshev_u_with_derivative_u, chebyshev_u_with_derivative_propagate, gegenbauer_c_u, gegenbauer_c_propagate, gegenbauer_c_with_derivative_u, gegenbauer_c_with_derivative_propagate, hermite_h_u, hermite_h_propagate, hermite_h_with_derivative_u, hermite_h_with_derivative_propagate, hermite_he_u, hermite_he_propagate, hermite_he_with_derivative_u, hermite_he_with_derivative_propagate, jacobi_p_u, jacobi_p_propagate, jacobi_p_with_derivative_u, jacobi_p_with_derivative_propagate, laguerre_l_u, laguerre_l_propagate, laguerre_l_with_derivative_u, laguerre_l_with_derivative_propagate, gen_laguerre_l_u, gen_laguerre_l_propagate, gen_laguerre_l_with_derivative_u, gen_laguerre_l_with_derivative_propagate, legendre_p_u, legendre_p_propagate, legendre_p_with_derivative_u, legendre_p_with_derivative_propagate

## Release notes

No VB-specific changes.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
