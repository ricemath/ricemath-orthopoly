# ricemath-orthopoly for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-orthopoly/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orthopoly/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orthopoly/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orthopoly/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orthopoly/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orthopoly/blob/main/cobol/README.md)

This library evaluates orthogonal polynomials, their derivatives and series.
It also makes Gauss quadrature rules and monic recurrence coefficients.
The assembly is `RiceMath.Orthopoly` for `net10.0`. It calls the C library with source-generated P/Invoke.
It needs no third-party package. The namespace is `RiceMath.Orthopoly` and the static class is `Orthopoly`.

## Install

```text
dotnet add package RiceMath.Orthopoly --version 0.1.2
```

If the registry does not have this version, build it from the source. Use the .NET 10 SDK and a Rust toolchain.

1. Build the C library from the root of a copy of this repository:

```text
cargo build --release -p ricemath-orthopoly-capi
```

2. Build the C# project:

```text
dotnet build csharp/src/RiceMath.Orthopoly.csproj
```

3. In your own project, add a reference to it:

```text
dotnet add reference csharp/src/RiceMath.Orthopoly.csproj
```

4. Set the environment variable `RICEMATH_ORTHOPOLY_LIB` to the full path of the C library file
(in `target/release/` of the copy). The C library is `libricemath_orthopoly_capi.so` on Linux,
`libricemath_orthopoly_capi.dylib` on macOS and `ricemath_orthopoly_capi.dll` on Windows.


The package holds the assembly and the C library for each platform
(`runtimes/<rid>/native/`): `linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64`, `win-x64` and `win-arm64`.
It has no package dependency, and you install no C library. The loader finds the library with no setting.
`bash csharp/pack.sh` builds the package and replays the stored tests.

## Example

```csharp
using RiceMath.Orthopoly;

Console.WriteLine(Orthopoly.LegendreP(2, 0.5));
```

Output:

```text
-0.125
```

### F#

```fsharp
open RiceMath.Orthopoly

printfn "%g" (Orthopoly.LegendreP(2un, 0.5))
```

### Visual Basic

```vb
Imports RiceMath.Orthopoly

Module Example
    Sub Main()
        Console.WriteLine(Orthopoly.LegendreP(2UL, 0.5))
    End Sub
End Module
```

Both print `-0.125`.

## Errors

A rejected call throws `OrthopolyException`. No numeric status code comes back to you.
`Kind` is an `ErrorKind`. `Name` and `Reason` are the text of the C detail.
`Value` and `Limit` are the counts of the C detail. For example:

```csharp
using RiceMath.Orthopoly;

try
{
    Orthopoly.LegendreP(Orthopoly.MaxOrder() + 1, 0.5);
}
catch (OrthopolyException error)
{
    Console.WriteLine(error.Kind);
    Console.WriteLine(error.Name);
    Console.WriteLine(error.Limit);
}
```

Output:

```text
OrderTooLarge
n
1048576
```

## Inputs and results

Numbers have no unit. Counts and orders are whole numbers with no unit.
Floating inputs must be finite. Family parameters are dimensionless.
For `Family.Laguerre`, `a` is alpha; for `Gegenbauer`, `a` is lambda;
for `Jacobi`, `a` and `b` are alpha and beta. Other families ignore both parameters.
Each method has a `double` form and a `float` form. A slice is a `ReadOnlySpan<double>` or `ReadOnlySpan<float>`.
`Derivative`, `Support`, `RecurrencePair`, `Rule` and `MonicPairs` are `readonly record struct` types;
the float forms end in `F32`. Eight rules take only an integer node count, so the float forms
have the suffix `F32` (for example `GaussLegendreF32`).
The C header defines no callbacks, so this API has no delegate parameter.
Separate calls can run on separate threads.

## Functions

### LegendreP

**In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

`double LegendreP(nuint n, double x)`

`float LegendreP(nuint n, float x)`

**Inputs:** `value`: the value; `derivative`: the first derivative; `alpha`: the coefficient alpha; `beta`: the coefficient beta; `lo`: the lower end point; `hi`: the upper end point; `nodes`: the nodes; `weights`: the weights; `alpha`: the coefficients alpha; `beta`: the coefficients beta; `value`: the value; `derivative`: the first derivative; `alpha`: the coefficient alpha; `beta`: the coefficient beta; `lo`: the lower end point; `hi`: the upper end point; `nodes`: the nodes; `weights`: the weights; `alpha`: the coefficients alpha; `beta`: the coefficients beta; `n`: the order, 0 or more; `x`: the point.

**Result:** the value.

### LegendrePWithDerivative

**In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative LegendrePWithDerivative(nuint n, double x)`

`DerivativeF32 LegendrePWithDerivative(nuint n, float x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value and the derivative.

### LegendrePAll

**In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] LegendrePAll(double x, int len)`

`float[] LegendrePAll(float x, int len)`

**Inputs:** `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

### ChebyshevT

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

`double ChebyshevT(nuint n, double x)`

`float ChebyshevT(nuint n, float x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value.

### ChebyshevTWithDerivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative ChebyshevTWithDerivative(nuint n, double x)`

`DerivativeF32 ChebyshevTWithDerivative(nuint n, float x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value and the derivative.

### ChebyshevTAll

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] ChebyshevTAll(double x, int len)`

`float[] ChebyshevTAll(float x, int len)`

**Inputs:** `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

### ChebyshevU

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

`double ChebyshevU(nuint n, double x)`

`float ChebyshevU(nuint n, float x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value.

### ChebyshevUWithDerivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative ChebyshevUWithDerivative(nuint n, double x)`

`DerivativeF32 ChebyshevUWithDerivative(nuint n, float x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value and the derivative.

### ChebyshevUAll

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] ChebyshevUAll(double x, int len)`

`float[] ChebyshevUAll(float x, int len)`

**Inputs:** `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

### HermiteH

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

`double HermiteH(nuint n, double x)`

`float HermiteH(nuint n, float x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value.

### HermiteHWithDerivative

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative HermiteHWithDerivative(nuint n, double x)`

`DerivativeF32 HermiteHWithDerivative(nuint n, float x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value and the derivative.

### HermiteHAll

**In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] HermiteHAll(double x, int len)`

`float[] HermiteHAll(float x, int len)`

**Inputs:** `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

### HermiteHe

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

`double HermiteHe(nuint n, double x)`

`float HermiteHe(nuint n, float x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value.

### HermiteHeWithDerivative

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative HermiteHeWithDerivative(nuint n, double x)`

`DerivativeF32 HermiteHeWithDerivative(nuint n, float x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value and the derivative.

### HermiteHeAll

**In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] HermiteHeAll(double x, int len)`

`float[] HermiteHeAll(float x, int len)`

**Inputs:** `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

### LaguerreL

**In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

`double LaguerreL(nuint n, double x)`

`float LaguerreL(nuint n, float x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value.

### LaguerreLWithDerivative

**In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative LaguerreLWithDerivative(nuint n, double x)`

`DerivativeF32 LaguerreLWithDerivative(nuint n, float x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value and the derivative.

### LaguerreLAll

**In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] LaguerreLAll(double x, int len)`

`float[] LaguerreLAll(float x, int len)`

**Inputs:** `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

### GenLaguerreL

**In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

`double GenLaguerreL(nuint n, double alpha, double x)`

`float GenLaguerreL(nuint n, float alpha, float x)`

**Inputs:** `n`: the order, 0 or more; `alpha`: the parameter alpha; `x`: the point.

**Result:** the value.

### GenLaguerreLWithDerivative

**In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative GenLaguerreLWithDerivative(nuint n, double alpha, double x)`

`DerivativeF32 GenLaguerreLWithDerivative(nuint n, float alpha, float x)`

**Inputs:** `n`: the order, 0 or more; `alpha`: the parameter alpha; `x`: the point.

**Result:** the value and the derivative.

### GenLaguerreLAll

**In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] GenLaguerreLAll(double alpha, double x, int len)`

`float[] GenLaguerreLAll(float alpha, float x, int len)`

**Inputs:** `alpha`: the parameter alpha; `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

### GegenbauerC

**In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

`double GegenbauerC(nuint n, double lambda, double x)`

`float GegenbauerC(nuint n, float lambda, float x)`

**Inputs:** `n`: the order, 0 or more; `lambda`: the parameter lambda; `x`: the point.

**Result:** the value.

### GegenbauerCWithDerivative

**In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative GegenbauerCWithDerivative(nuint n, double lambda, double x)`

`DerivativeF32 GegenbauerCWithDerivative(nuint n, float lambda, float x)`

**Inputs:** `n`: the order, 0 or more; `lambda`: the parameter lambda; `x`: the point.

**Result:** the value and the derivative.

### GegenbauerCAll

**In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] GegenbauerCAll(double lambda, double x, int len)`

`float[] GegenbauerCAll(float lambda, float x, int len)`

**Inputs:** `lambda`: the parameter lambda; `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

### JacobiP

**In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

`double JacobiP(nuint n, double alpha, double beta, double x)`

`float JacobiP(nuint n, float alpha, float beta, float x)`

**Inputs:** `n`: the order, 0 or more; `alpha`: the parameter alpha; `beta`: the parameter beta; `x`: the point.

**Result:** the value.

### JacobiPWithDerivative

**In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative JacobiPWithDerivative(nuint n, double alpha, double beta, double x)`

`DerivativeF32 JacobiPWithDerivative(nuint n, float alpha, float beta, float x)`

**Inputs:** `n`: the order, 0 or more; `alpha`: the parameter alpha; `beta`: the parameter beta; `x`: the point.

**Result:** the value and the derivative.

### JacobiPAll

**In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] JacobiPAll(double alpha, double beta, double x, int len)`

`float[] JacobiPAll(float alpha, float beta, float x, int len)`

**Inputs:** `alpha`: the parameter alpha; `beta`: the parameter beta; `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

### FamilyCheck

**In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

`void FamilyCheck(Family family, double a, double b)`

`void FamilyCheck(Family family, float a, float b)`

**Inputs:** `family`: the family; `a`: the first parameter of the family, ignored by some families; `b`: the second parameter of the family, ignored by some families.

**Result:** returns normally when valid; otherwise throws `OrthopolyException`.

### FamilySupport

**In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

`Support FamilySupport(Family family, double a, double b)`

`SupportF32 FamilySupport(Family family, float a, float b)`

**Inputs:** `family`: the family; `a`: the first parameter of the family, ignored by some families; `b`: the second parameter of the family, ignored by some families.

**Result:** the end points.

### FamilyIsSymmetric

**In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

`bool FamilyIsSymmetric(Family family, double a, double b)`

`bool FamilyIsSymmetric(Family family, float a, float b)`

**Inputs:** `family`: the family; `a`: the first parameter of the family, ignored by some families; `b`: the second parameter of the family, ignored by some families.

**Result:** true when the weight is symmetric.

### RecurrenceCoefficients

**In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

`RecurrencePair RecurrenceCoefficients(Family family, double a, double b, nuint k)`

`RecurrencePairF32 RecurrenceCoefficients(Family family, float a, float b, nuint k)`

**Inputs:** `family`: the family; `a`: the first parameter of the family, ignored by some families; `b`: the second parameter of the family, ignored by some families; `k`: the index, 0 or more.

**Result:** the pair alpha and beta.

### RecurrenceTable

**In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

`MonicPairs RecurrenceTable(Family family, double a, double b, int len)`

`MonicPairsF32 RecurrenceTable(Family family, float a, float b, int len)`

**Inputs:** `family`: the family; `a`: the first parameter of the family, ignored by some families; `b`: the second parameter of the family, ignored by some families; `len`: the number of pairs, 1 or more.

**Result:** the arrays alpha and beta.

### ChebyshevSeries

**In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

`double ChebyshevSeries(ReadOnlySpan<double> coeffs, double x)`

`float ChebyshevSeries(ReadOnlySpan<float> coeffs, float x)`

**Inputs:** `coeffs`: the coefficients, lowest order first; `x`: the point.

**Result:** the sum.

### LegendreSeries

**In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

`double LegendreSeries(ReadOnlySpan<double> coeffs, double x)`

`float LegendreSeries(ReadOnlySpan<float> coeffs, float x)`

**Inputs:** `coeffs`: the coefficients, lowest order first; `x`: the point.

**Result:** the sum.

### GaussLegendre

**In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

`Rule GaussLegendre(int n)`

**Inputs:** `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

Float form: `gaussLegendreF32(int n)` returns `RuleF32`.

### GaussChebyshevT

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

`Rule GaussChebyshevT(int n)`

**Inputs:** `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

Float form: `gaussChebyshevTF32(int n)` returns `RuleF32`.

### GaussChebyshevU

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

`Rule GaussChebyshevU(int n)`

**Inputs:** `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

Float form: `gaussChebyshevUF32(int n)` returns `RuleF32`.

### GaussLobattoLegendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

`Rule GaussLobattoLegendre(int n)`

**Inputs:** `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

Float form: `gaussLobattoLegendreF32(int n)` returns `RuleF32`.

### GaussRadauLegendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

`Rule GaussRadauLegendre(int n)`

**Inputs:** `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

Float form: `gaussRadauLegendreF32(int n)` returns `RuleF32`.

### GaussHermite

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

`Rule GaussHermite(int n)`

**Inputs:** `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

Float form: `gaussHermiteF32(int n)` returns `RuleF32`.

### GaussHermiteE

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

`Rule GaussHermiteE(int n)`

**Inputs:** `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

Float form: `gaussHermiteEF32(int n)` returns `RuleF32`.

### GaussLaguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

`Rule GaussLaguerre(int n)`

**Inputs:** `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

Float form: `gaussLaguerreF32(int n)` returns `RuleF32`.

### GaussGenLaguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

`Rule GaussGenLaguerre(double alpha, int n)`

`RuleF32 GaussGenLaguerre(float alpha, int n)`

**Inputs:** `alpha`: the parameter alpha; `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

### GaussGegenbauer

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

`Rule GaussGegenbauer(double lambda, int n)`

`RuleF32 GaussGegenbauer(float lambda, int n)`

**Inputs:** `lambda`: the parameter lambda; `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

### GaussJacobi

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

`Rule GaussJacobi(double alpha, double beta, int n)`

`RuleF32 GaussJacobi(float alpha, float beta, int n)`

**Inputs:** `alpha`: the parameter alpha; `beta`: the parameter beta; `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

### GaussFromRecurrence

**In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

`Rule GaussFromRecurrence(ReadOnlySpan<double> alpha, ReadOnlySpan<double> beta)`

`RuleF32 GaussFromRecurrence(ReadOnlySpan<float> alpha, ReadOnlySpan<float> beta)`

**Inputs:** `alpha`: the coefficients alpha; `beta`: the coefficients beta, as many as alpha.

**Result:** the nodes and the weights.

### Stieltjes

**In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

`MonicPairs Stieltjes(ReadOnlySpan<double> nodes, ReadOnlySpan<double> weights, int m)`

`MonicPairsF32 Stieltjes(ReadOnlySpan<float> nodes, ReadOnlySpan<float> weights, int m)`

**Inputs:** `nodes`: the nodes of the measure; `weights`: the weights of the measure, as many as nodes; `m`: the number of pairs, from 1 to the number of nodes.

**Result:** the arrays alpha and beta.

### Lanczos

**In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

`MonicPairs Lanczos(ReadOnlySpan<double> nodes, ReadOnlySpan<double> weights, int m)`

`MonicPairsF32 Lanczos(ReadOnlySpan<float> nodes, ReadOnlySpan<float> weights, int m)`

**Inputs:** `nodes`: the nodes of the measure; `weights`: the weights of the measure, as many as nodes; `m`: the number of pairs, from 1 to the number of nodes.

**Result:** the arrays alpha and beta.

### Version

`string Version()`

**Inputs:** none.

**Result:** the version text.

### MaxOrder

`nuint MaxOrder()`

**Inputs:** none.

**Result:** the largest order.

## Associated Legendre functions, spherical harmonics and Zernike polynomials
Each method has a `double` and a `float` form. `Phase` is `CondonShortley` or `Omitted`. `ZernikeNorm` is `Unit` or `Orthonormal`. `ZernikeOrder` is `Osa` or `Noll`.
Angles are in radians. `rho` is in [0, 1]. A bad input throws `OrthopolyException` with the kind `InvalidInput` (for example m larger than l, or n - |m| odd).

### AssocLegendreP, AssocLegendrePOrthonormal, AssocLegendrePSchmidt
`double AssocLegendreP(nuint l, nuint m, double x, Phase phase)`
**Inputs:** degree l, order m <= l, x = cos(theta) in [-1, 1], the phase.
**Result:** the function value. `...WithDtheta(l, m, theta, phase)` takes theta and gives the value and the derivative in theta as `Derivative`. `...All(lmax, x, phase)` gives a table; the item (l, m) is at l*(l+1)/2+m.
```csharp
double v = Orthopoly.AssocLegendreP(2, 1, 0.5, Phase.CondonShortley); // -1.299038105676658
```

### ComplexSphericalHarmonic, RealSphericalHarmonic
`SphericalValue ComplexSphericalHarmonic(nuint l, nint m, double theta, double phi, Phase phase)`
**Inputs:** degree l, order -l <= m <= l, polar angle theta, azimuth phi.
**Result:** real and imaginary part (`SphericalValue`), or one number for `RealSphericalHarmonic`.

### ZernikeRadial, ZernikeRadialWithDerivative, Zernike, ZernikeWithGradient
`double Zernike(nuint n, nint m, double rho, double theta, ZernikeNorm norm)`
**Inputs:** radial degree n, order m with |m| <= n and n - |m| even, polar position.
**Result:** the value. `ZernikeWithGradient(n, m, x, y, norm)` gives the value and the Cartesian gradient as `Gradient`. `ZernikeRadial(n, m, rho)` gives the radial part.

### ZernikeWavefront, ZernikeWavefrontWithGradient, ZernikeFit, ZernikeRms, ZernikeRmsTotal
`double ZernikeWavefront(ReadOnlySpan<double> coeffs, ZernikeOrder order, ZernikeNorm norm, double rho, double theta)`
**Inputs:** coefficients in index order.
**Result:** the wavefront sum. `ZernikeFit(order, norm, xs, ys, values, ncoeffs)` gives the least-squares coefficients. `ZernikeRms` leaves out piston; `ZernikeRmsTotal` keeps it.

### ZernikeOsaToNm, ZernikeNollToNm, ZernikeNmToOsa, ZernikeNmToNoll, ZernikeFitWorkLen
`ZernikeIndex ZernikeOsaToNm(nuint j)`
**Result:** the pair (n, m) of an index, or the index of a pair (n, m). `ZernikeFitWorkLen(ncoeffs)` gives (ncoeffs + 1)^2; `ZernikeFit` allocates its own work buffer.

## Numbers with an uncertainty

The plain calls above do not change: same signature, same result type, same bits, no new argument.

If you have a measured number, give `Measured(value, stdDev)` for each real input, in the order of the plain method. The order `n` stays a plain number. Use `Measured.Exact(x)` for an input that has no uncertainty. The standard deviation has the unit of its input.

```csharp
double plain = Orthopoly.LegendreP(3, 0.5);
MeasuredResult measured = Orthopoly.LegendreP(3, new Measured(0.5, 0.01));
MeasuredResult near = Orthopoly.GenLaguerreL(3, new Measured(-0.95, 0.03), new Measured(0.5, 0.01));
```

Printed result of `plain`, `measured` and `near`:

```text
-0.4375
-0.4375 +/- 0.003750000000000001
-0.2847708333333332 +/- 0.008155232216191029 (warning: near_limit: input 1 is within 2 standard deviations of its limit or a corner (input alpha))
```

- `Value` has the same bits as the plain result. `StdDev` is the standard deviation of the value. `Gradient` holds the partial derivatives in the order of the inputs.
- A method with `WithDerivative` in its name returns a `MeasuredDerivative` with `Value` and `Slope`, each a `MeasuredResult`. `RecurrenceCoefficients` returns a `MeasuredRecurrence` with `Alpha` and `Beta`.
- A warning `near_limit` means that the value plus or minus 2 standard deviations of an input leaves its range. You get the full result. `Warnings` lists the text, which names the input, and `ToString` shows it. It is never a failure.
- An output can be unavailable (a jump). `IsAvailable` tests it and `Reason` tells why. To read `Value`, `StdDev` or `Gradient` of an unavailable output throws an `OrthopolyException` with kind `Unavailable`. When no output is left, the call throws it too.
- A standard deviation that is negative, infinite or NaN throws an `OrthopolyException` with kind `BadStdDev` and the name `std_dev`. Kinds `BadCorrelation` and `Unavailable` are new.
- Correlated inputs: the methods that end in `Propagate` (for example `LegendrePPropagate`) take spans of values and standard deviations and an optional row-major correlation matrix.
- The measured overloads are for `double`. The float forms have no measured overload.

## C functions represented differently

`rm_orthopoly_status_name` has no C# method. `OrthopolyException.Kind` gives the error name as an enum.
All other C header functions have C# methods. Scratch arrays and output pointers are managed inside the library.
Methods ending in `All` take a length and return an array of that length.

The C functions that end in `_u` and `_propagate` have no section of their own: their double forms are the overloads that take `Measured` and the `Propagate` methods, described in the section on numbers with an uncertainty. Their float forms are not available in C#.

### RecurrenceCoefficientsU

**In plain words:** Tells you the two recurrence numbers `alpha_k` and `beta_k` of `recurrence_coefficients` for family parameters with an uncertainty, together with the uncertainty of each result. Use it when a parameter of the family is a measured number.

`MeasuredRecurrence RecurrenceCoefficients(Family family, Measured a, Measured b, nuint k)`

**Result:** a `MeasuredRecurrence` with `Alpha` and `Beta`, each a `MeasuredResult`. An invalid parameter throws an `OrthopolyException`.

### RecurrenceCoefficientsPropagate

**In plain words:** Tells you `alpha_k` and `beta_k` with their uncertainty and the full gradient. Use it when the two family parameters are correlated or when you need the partial derivatives.

`MeasuredRecurrence RecurrenceCoefficientsPropagate(Family family, nuint k, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)`

**Result:** a `MeasuredRecurrence`. `value` and `stdDev` hold `a` and `b`; `corr` is an optional 2 by 2 row-major matrix.

Not in this language: chebyshev_t_u, chebyshev_t_propagate, chebyshev_t_with_derivative_u, chebyshev_t_with_derivative_propagate, chebyshev_u_with_derivative_u, chebyshev_u_with_derivative_propagate, gegenbauer_c_u, gegenbauer_c_propagate, gegenbauer_c_with_derivative_u, gegenbauer_c_with_derivative_propagate, hermite_h_u, hermite_h_propagate, hermite_h_with_derivative_u, hermite_h_with_derivative_propagate, hermite_he_u, hermite_he_propagate, hermite_he_with_derivative_u, hermite_he_with_derivative_propagate, jacobi_p_u, jacobi_p_propagate, jacobi_p_with_derivative_u, jacobi_p_with_derivative_propagate, laguerre_l_u, laguerre_l_propagate, laguerre_l_with_derivative_u, laguerre_l_with_derivative_propagate, gen_laguerre_l_u, gen_laguerre_l_propagate, gen_laguerre_l_with_derivative_u, gen_laguerre_l_with_derivative_propagate, legendre_p_u, legendre_p_propagate, legendre_p_with_derivative_u, legendre_p_with_derivative_propagate

## Release notes

Version 0.1.2 adds the C# API over the C library, for double and float calculations.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## C number form names

The forms of this language come with its own task. These C exports are not
part of this package yet:

- `rm_orthopoly_assoc_legendre_p_i64`: the forms of this language come with its own task.
- `rm_orthopoly_assoc_legendre_p_orthonormal_i64`: the forms of this language come with its own task.
- `rm_orthopoly_assoc_legendre_p_orthonormal_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta_i64`: the forms of this language come with its own task.
- `rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_assoc_legendre_p_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_assoc_legendre_p_schmidt_i64`: the forms of this language come with its own task.
- `rm_orthopoly_assoc_legendre_p_schmidt_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta_i64`: the forms of this language come with its own task.
- `rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_assoc_legendre_p_with_dtheta_i64`: the forms of this language come with its own task.
- `rm_orthopoly_assoc_legendre_p_with_dtheta_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_chebyshev_t_i64`: the forms of this language come with its own task.
- `rm_orthopoly_chebyshev_t_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_chebyshev_t_with_derivative_i64`: the forms of this language come with its own task.
- `rm_orthopoly_chebyshev_t_with_derivative_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_chebyshev_u_i64`: the forms of this language come with its own task.
- `rm_orthopoly_chebyshev_u_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_chebyshev_u_with_derivative_i64`: the forms of this language come with its own task.
- `rm_orthopoly_chebyshev_u_with_derivative_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_complex_spherical_harmonic_i64`: the forms of this language come with its own task.
- `rm_orthopoly_complex_spherical_harmonic_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_gegenbauer_c_i64`: the forms of this language come with its own task.
- `rm_orthopoly_gegenbauer_c_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_gegenbauer_c_with_derivative_i64`: the forms of this language come with its own task.
- `rm_orthopoly_gegenbauer_c_with_derivative_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_gen_laguerre_l_i64`: the forms of this language come with its own task.
- `rm_orthopoly_gen_laguerre_l_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_gen_laguerre_l_with_derivative_i64`: the forms of this language come with its own task.
- `rm_orthopoly_gen_laguerre_l_with_derivative_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_hermite_h_i64`: the forms of this language come with its own task.
- `rm_orthopoly_hermite_h_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_hermite_h_with_derivative_i64`: the forms of this language come with its own task.
- `rm_orthopoly_hermite_h_with_derivative_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_hermite_he_i64`: the forms of this language come with its own task.
- `rm_orthopoly_hermite_he_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_hermite_he_with_derivative_i64`: the forms of this language come with its own task.
- `rm_orthopoly_hermite_he_with_derivative_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_jacobi_p_i64`: the forms of this language come with its own task.
- `rm_orthopoly_jacobi_p_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_jacobi_p_with_derivative_i64`: the forms of this language come with its own task.
- `rm_orthopoly_jacobi_p_with_derivative_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_laguerre_l_i64`: the forms of this language come with its own task.
- `rm_orthopoly_laguerre_l_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_laguerre_l_with_derivative_i64`: the forms of this language come with its own task.
- `rm_orthopoly_laguerre_l_with_derivative_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_legendre_p_i64`: the forms of this language come with its own task.
- `rm_orthopoly_legendre_p_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_legendre_p_with_derivative_i64`: the forms of this language come with its own task.
- `rm_orthopoly_legendre_p_with_derivative_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_real_spherical_harmonic_i64`: the forms of this language come with its own task.
- `rm_orthopoly_real_spherical_harmonic_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_zernike_i64`: the forms of this language come with its own task.
- `rm_orthopoly_zernike_radial_i64`: the forms of this language come with its own task.
- `rm_orthopoly_zernike_radial_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_zernike_radial_with_derivative_i64`: the forms of this language come with its own task.
- `rm_orthopoly_zernike_radial_with_derivative_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_zernike_ratio`: the forms of this language come with its own task.
- `rm_orthopoly_zernike_with_gradient_i64`: the forms of this language come with its own task.
- `rm_orthopoly_zernike_with_gradient_ratio`: the forms of this language come with its own task.
