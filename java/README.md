# ricemath-orthopoly for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#vb)

This library evaluates orthogonal polynomials, their derivatives and series.
It also makes Gauss quadrature rules and monic recurrence coefficients.
The package is `com.ricemath.orthopoly`. It uses the C library through Java's Foreign Function and Memory API.
It needs Java 22 or later and no third-party Java package.

## Install

Get the [Java sources](https://github.com/ricemath/ricemath-orthopoly/tree/main/java)
and the C library for your operating system and processor.
Compile the sources and put the classes in a jar:

```sh
mkdir -p classes
javac --release 22 -d classes java/src/main/java/com/ricemath/orthopoly/*.java
jar --create --file orthopoly.jar -C classes .
```

Use `-Dricemath.orthopoly.lib=/absolute/path/libricemath_orthopoly_capi.so`
to select the C library. On macOS the file is `libricemath_orthopoly_capi.dylib`;
on Windows it is `ricemath_orthopoly_capi.dll`.
The loader first checks that property, then `RICEMATH_ORTHOPOLY_LIB`, then a jar resource
at `/native/<os>-<arch>/<library-file>`, then the system library path.
Here `os` is the lowercase `os.name` with spaces removed and `arch` is lowercase `os.arch`.
An explicit path must load successfully. A missing library error names the property and expected file.
Enable native access on every run with `--enable-native-access=ALL-UNNAMED`.
The current source jar does not include a native library.

## Example

Save this as `Example.java`:

```java
import com.ricemath.orthopoly.Orthopoly;

public class Example {
    public static void main(String[] args) {
        System.out.println(Orthopoly.legendreP(2, 0.5));
    }
}
```

Compile and run on Linux:

```sh
javac --release 22 -cp orthopoly.jar Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.orthopoly.lib=/absolute/path/libricemath_orthopoly_capi.so -cp orthopoly.jar:. Example
```

Output:

```text
-0.125
```

## Errors

A rejected call throws the unchecked `OrthopolyException`. No numeric status is returned.
`kind()` gives an `ErrorKind`. `field()` and `reason()` give the C detail text;
`value()` and `limit()` give the unsigned 64-bit counts of the C detail.
Use `Long.toUnsignedString` to display these counts.
For example:

```java
try {
    Orthopoly.legendreP(Orthopoly.maxOrder() + 1, 0.5);
} catch (com.ricemath.orthopoly.OrthopolyException error) {
    System.out.println(error.kind());
    System.out.println(error.field());
    System.out.println(Long.toUnsignedString(error.limit()));
}
```

Output:

```text
ORDER_TOO_LARGE
n
1048576
```

## Inputs and results

Numbers have no unit. Counts and orders are whole numbers with no unit.
Floating inputs must be finite. Family parameters are dimensionless.
For `Family.LAGUERRE`, `a` is alpha; for `GEGENBAUER`, `a` is lambda;
for `JACOBI`, `a` and `b` are alpha and beta. Other families ignore both parameters.
Alpha and beta of a Jacobi family must exceed -1; Laguerre alpha must exceed -1;
Gegenbauer lambda must exceed -0.5 and cannot be zero.

Each call uses a confined arena and copies its result into Java values before closing the arena.
Returned arrays belong to the caller. Separate calls can run on separate threads.
`Derivative` has `value()` and `derivative()`; `Rule` has `nodes()` and `weights()`;
`RecurrencePair` and `MonicPairs` have `alpha()` and `beta()`;
`Support` has `lo()` and `hi()`. Float records have the suffix `F32`.
Use float arguments or float arrays for float overloads.
Eight rules take only an integer node count, so Java cannot distinguish their return types:
use the method with the suffix `F32` for those float results.
The C header defines no callbacks, so this API needs no callback interface.

## Functions

### legendreP

**In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

`double legendreP(long n, double x)`

**Inputs:** `value`: the value; `derivative`: the first derivative; `alpha`: the coefficient alpha; `beta`: the coefficient beta; `lo`: the lower end point; `hi`: the upper end point; `nodes`: the nodes; `weights`: the weights; `alpha`: the coefficients alpha; `beta`: the coefficients beta; `value`: the value; `derivative`: the first derivative; `alpha`: the coefficient alpha; `beta`: the coefficient beta; `lo`: the lower end point; `hi`: the upper end point; `nodes`: the nodes; `weights`: the weights; `alpha`: the coefficients alpha; `beta`: the coefficients beta; `n`: the order, 0 or more; `x`: the point.

**Result:** the value.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### legendrePWithDerivative

**In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative legendrePWithDerivative(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value and the derivative.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### legendrePAll

**In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] legendrePAll(double x, int len)`

**Inputs:** `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### chebyshevT

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

`double chebyshevT(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### chebyshevTWithDerivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative chebyshevTWithDerivative(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value and the derivative.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### chebyshevTAll

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] chebyshevTAll(double x, int len)`

**Inputs:** `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### chebyshevU

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

`double chebyshevU(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### chebyshevUWithDerivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative chebyshevUWithDerivative(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value and the derivative.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### chebyshevUAll

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] chebyshevUAll(double x, int len)`

**Inputs:** `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### hermiteH

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

`double hermiteH(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### hermiteHWithDerivative

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative hermiteHWithDerivative(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value and the derivative.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### hermiteHAll

**In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] hermiteHAll(double x, int len)`

**Inputs:** `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### hermiteHe

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

`double hermiteHe(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### hermiteHeWithDerivative

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative hermiteHeWithDerivative(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value and the derivative.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### hermiteHeAll

**In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] hermiteHeAll(double x, int len)`

**Inputs:** `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### laguerreL

**In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

`double laguerreL(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### laguerreLWithDerivative

**In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative laguerreLWithDerivative(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value and the derivative.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### laguerreLAll

**In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] laguerreLAll(double x, int len)`

**Inputs:** `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### genLaguerreL

**In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

`double genLaguerreL(long n, double alpha, double x)`

**Inputs:** `n`: the order, 0 or more; `alpha`: the parameter alpha; `x`: the point.

**Result:** the value.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### genLaguerreLWithDerivative

**In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative genLaguerreLWithDerivative(long n, double alpha, double x)`

**Inputs:** `n`: the order, 0 or more; `alpha`: the parameter alpha; `x`: the point.

**Result:** the value and the derivative.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### genLaguerreLAll

**In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] genLaguerreLAll(double alpha, double x, int len)`

**Inputs:** `alpha`: the parameter alpha; `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### gegenbauerC

**In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

`double gegenbauerC(long n, double lambda, double x)`

**Inputs:** `n`: the order, 0 or more; `lambda`: the parameter lambda; `x`: the point.

**Result:** the value.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### gegenbauerCWithDerivative

**In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative gegenbauerCWithDerivative(long n, double lambda, double x)`

**Inputs:** `n`: the order, 0 or more; `lambda`: the parameter lambda; `x`: the point.

**Result:** the value and the derivative.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### gegenbauerCAll

**In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] gegenbauerCAll(double lambda, double x, int len)`

**Inputs:** `lambda`: the parameter lambda; `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### jacobiP

**In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

`double jacobiP(long n, double alpha, double beta, double x)`

**Inputs:** `n`: the order, 0 or more; `alpha`: the parameter alpha; `beta`: the parameter beta; `x`: the point.

**Result:** the value.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### jacobiPWithDerivative

**In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative jacobiPWithDerivative(long n, double alpha, double beta, double x)`

**Inputs:** `n`: the order, 0 or more; `alpha`: the parameter alpha; `beta`: the parameter beta; `x`: the point.

**Result:** the value and the derivative.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### jacobiPAll

**In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] jacobiPAll(double alpha, double beta, double x, int len)`

**Inputs:** `alpha`: the parameter alpha; `beta`: the parameter beta; `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### familyCheck

**In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

`void familyCheck(Family family, double a, double b)`

**Inputs:** `family`: the family; `a`: the first parameter of the family, ignored by some families; `b`: the second parameter of the family, ignored by some families.

**Result:** returns normally when valid; otherwise throws `OrthopolyException`.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### familySupport

**In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

`Support familySupport(Family family, double a, double b)`

**Inputs:** `family`: the family; `a`: the first parameter of the family, ignored by some families; `b`: the second parameter of the family, ignored by some families.

**Result:** the end points.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### familyIsSymmetric

**In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

`boolean familyIsSymmetric(Family family, double a, double b)`

**Inputs:** `family`: the family; `a`: the first parameter of the family, ignored by some families; `b`: the second parameter of the family, ignored by some families.

**Result:** true when the weight is symmetric.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### recurrenceCoefficients

**In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

`RecurrencePair recurrenceCoefficients(Family family, double a, double b, long k)`

**Inputs:** `family`: the family; `a`: the first parameter of the family, ignored by some families; `b`: the second parameter of the family, ignored by some families; `k`: the index, 0 or more.

**Result:** the pair alpha and beta.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### recurrenceTable

**In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

`MonicPairs recurrenceTable(Family family, double a, double b, int len)`

**Inputs:** `family`: the family; `a`: the first parameter of the family, ignored by some families; `b`: the second parameter of the family, ignored by some families; `len`: the number of pairs, 1 or more.

**Result:** the arrays alpha and beta.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### chebyshevSeries

**In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

`double chebyshevSeries(double[] coeffs, double x)`

**Inputs:** `coeffs`: the coefficients, lowest order first; `x`: the point.

**Result:** the sum.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### legendreSeries

**In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

`double legendreSeries(double[] coeffs, double x)`

**Inputs:** `coeffs`: the coefficients, lowest order first; `x`: the point.

**Result:** the sum.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### gaussLegendre

**In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

`Rule gaussLegendre(int n)`

**Inputs:** `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

Float form: `gaussLegendreF32(int n)` returns `RuleF32`.

### gaussChebyshevT

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

`Rule gaussChebyshevT(int n)`

**Inputs:** `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

Float form: `gaussChebyshevTF32(int n)` returns `RuleF32`.

### gaussChebyshevU

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

`Rule gaussChebyshevU(int n)`

**Inputs:** `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

Float form: `gaussChebyshevUF32(int n)` returns `RuleF32`.

### gaussLobattoLegendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

`Rule gaussLobattoLegendre(int n)`

**Inputs:** `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

Float form: `gaussLobattoLegendreF32(int n)` returns `RuleF32`.

### gaussRadauLegendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

`Rule gaussRadauLegendre(int n)`

**Inputs:** `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

Float form: `gaussRadauLegendreF32(int n)` returns `RuleF32`.

### gaussHermite

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

`Rule gaussHermite(int n)`

**Inputs:** `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

Float form: `gaussHermiteF32(int n)` returns `RuleF32`.

### gaussHermiteE

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

`Rule gaussHermiteE(int n)`

**Inputs:** `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

Float form: `gaussHermiteEF32(int n)` returns `RuleF32`.

### gaussLaguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

`Rule gaussLaguerre(int n)`

**Inputs:** `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

Float form: `gaussLaguerreF32(int n)` returns `RuleF32`.

### gaussGenLaguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

`Rule gaussGenLaguerre(double alpha, int n)`

**Inputs:** `alpha`: the parameter alpha; `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### gaussGegenbauer

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

`Rule gaussGegenbauer(double lambda, int n)`

**Inputs:** `lambda`: the parameter lambda; `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### gaussJacobi

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

`Rule gaussJacobi(double alpha, double beta, int n)`

**Inputs:** `alpha`: the parameter alpha; `beta`: the parameter beta; `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### gaussFromRecurrence

**In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

`Rule gaussFromRecurrence(double[] alpha, double[] beta)`

**Inputs:** `alpha`: the coefficients alpha; `beta`: the coefficients beta, as many as alpha.

**Result:** the nodes and the weights.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### stieltjes

**In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

`MonicPairs stieltjes(double[] nodes, double[] weights, int m)`

**Inputs:** `nodes`: the nodes of the measure; `weights`: the weights of the measure, as many as nodes; `m`: the number of pairs, from 1 to the number of nodes.

**Result:** the arrays alpha and beta.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### lanczos

**In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

`MonicPairs lanczos(double[] nodes, double[] weights, int m)`

**Inputs:** `nodes`: the nodes of the measure; `weights`: the weights of the measure, as many as nodes; `m`: the number of pairs, from 1 to the number of nodes.

**Result:** the arrays alpha and beta.

Float form: replace `double` inputs and arrays with `float`; the result uses `float` values.

### version

`String version()`

**Inputs:** none.

**Result:** the version text.

### maxOrder

`long maxOrder()`

**Inputs:** none.

**Result:** the largest order.

## C functions represented differently

`rm_orthopoly_status_name` has no Java method. `OrthopolyException.kind()` gives the error name as an enum.
All other C header functions have Java methods. Scratch arrays and scalar output pointers are managed internally.
Methods ending in `All` take a length and return an array of that length.
The eight integer-only quadrature float functions use the method suffix `F32` described above.

## Release notes

Version 0.1.2 adds the Java API over the C library, for double and float calculations.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
