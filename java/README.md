# ricemath-orthopoly for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-orthopoly/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orthopoly/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orthopoly/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orthopoly/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orthopoly/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orthopoly/blob/main/cobol/README.md)

This library evaluates orthogonal polynomials, their derivatives and series.
It also makes Gauss quadrature rules and monic recurrence coefficients.
The package is `com.ricemath.orthopoly`. It uses the C library through Java's Foreign Function and Memory API.
It needs Java 22 or later and no third-party Java package.

## Install

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-orthopoly</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-orthopoly:0.1.2'
```

If the registry does not have this version, build it from the source.

You need Java 22 or later and a Rust toolchain. Run these steps in a copy of this repository.

1. Build the C library:

```sh
cargo build --release -p ricemath-orthopoly-capi
```

2. Compile the sources and put the classes in a jar:

```sh
mkdir -p classes
javac --release 22 -d classes java/src/main/java/com/ricemath/orthopoly/*.java
jar --create --file orthopoly.jar -C classes .
```

3. Run your program with the system property `ricemath.orthopoly.lib` set to the full path of the C library
(in `target/release/` of the copy).

The jar holds the C library for each platform, so there is no C library to install.

Platforms in the jar (`native/<os>-<arch>/`): `linux-x86_64`, `linux-aarch64`,
`macos-x86_64`, `macos-aarch64`, `windows-x86_64`.
The loader writes the file of your platform to a private temporary folder of the process,
loads it and removes it when the process ends.
A platform that the jar does not hold gives an error that names the platform and the
property `ricemath.orthopoly.lib`.

Use `-Dricemath.orthopoly.lib=/absolute/path/libricemath_orthopoly_capi.so`
to select the C library. On macOS the file is `libricemath_orthopoly_capi.dylib`;
on Windows it is `ricemath_orthopoly_capi.dll`.
The loader first checks that property, then `RICEMATH_ORTHOPOLY_LIB`, then a jar resource
at `/native/<os>-<arch>/<library-file>`, then the system library path.
Here `os` is `linux`, `macos` or `windows` and `arch` is `x86_64` or `aarch64`.
An explicit path must load successfully. A missing library error names the platform and the property.
Enable native access on every run with `--enable-native-access=ALL-UNNAMED`.
A jar that you compile yourself does not include a native library.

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

### legendrePWithDerivative

**In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative legendrePWithDerivative(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value and the derivative.

### legendrePAll

**In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] legendrePAll(double x, int len)`

**Inputs:** `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

### chebyshevT

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

`double chebyshevT(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value.

### chebyshevTWithDerivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative chebyshevTWithDerivative(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value and the derivative.

### chebyshevTAll

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] chebyshevTAll(double x, int len)`

**Inputs:** `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

### chebyshevU

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

`double chebyshevU(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value.

### chebyshevUWithDerivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative chebyshevUWithDerivative(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value and the derivative.

### chebyshevUAll

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] chebyshevUAll(double x, int len)`

**Inputs:** `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

### hermiteH

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

`double hermiteH(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value.

### hermiteHWithDerivative

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative hermiteHWithDerivative(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value and the derivative.

### hermiteHAll

**In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] hermiteHAll(double x, int len)`

**Inputs:** `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

### hermiteHe

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

`double hermiteHe(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value.

### hermiteHeWithDerivative

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative hermiteHeWithDerivative(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value and the derivative.

### hermiteHeAll

**In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] hermiteHeAll(double x, int len)`

**Inputs:** `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

### laguerreL

**In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

`double laguerreL(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value.

### laguerreLWithDerivative

**In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative laguerreLWithDerivative(long n, double x)`

**Inputs:** `n`: the order, 0 or more; `x`: the point.

**Result:** the value and the derivative.

### laguerreLAll

**In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] laguerreLAll(double x, int len)`

**Inputs:** `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

### genLaguerreL

**In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

`double genLaguerreL(long n, double alpha, double x)`

**Inputs:** `n`: the order, 0 or more; `alpha`: the parameter alpha; `x`: the point.

**Result:** the value.

### genLaguerreLWithDerivative

**In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative genLaguerreLWithDerivative(long n, double alpha, double x)`

**Inputs:** `n`: the order, 0 or more; `alpha`: the parameter alpha; `x`: the point.

**Result:** the value and the derivative.

### genLaguerreLAll

**In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] genLaguerreLAll(double alpha, double x, int len)`

**Inputs:** `alpha`: the parameter alpha; `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

### gegenbauerC

**In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

`double gegenbauerC(long n, double lambda, double x)`

**Inputs:** `n`: the order, 0 or more; `lambda`: the parameter lambda; `x`: the point.

**Result:** the value.

### gegenbauerCWithDerivative

**In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative gegenbauerCWithDerivative(long n, double lambda, double x)`

**Inputs:** `n`: the order, 0 or more; `lambda`: the parameter lambda; `x`: the point.

**Result:** the value and the derivative.

### gegenbauerCAll

**In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] gegenbauerCAll(double lambda, double x, int len)`

**Inputs:** `lambda`: the parameter lambda; `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

### jacobiP

**In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

`double jacobiP(long n, double alpha, double beta, double x)`

**Inputs:** `n`: the order, 0 or more; `alpha`: the parameter alpha; `beta`: the parameter beta; `x`: the point.

**Result:** the value.

### jacobiPWithDerivative

**In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`Derivative jacobiPWithDerivative(long n, double alpha, double beta, double x)`

**Inputs:** `n`: the order, 0 or more; `alpha`: the parameter alpha; `beta`: the parameter beta; `x`: the point.

**Result:** the value and the derivative.

### jacobiPAll

**In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`double[] jacobiPAll(double alpha, double beta, double x, int len)`

**Inputs:** `alpha`: the parameter alpha; `beta`: the parameter beta; `x`: the point; `len`: the number of orders, 1 or more.

**Result:** an array of `len` values.

### familyCheck

**In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

`void familyCheck(Family family, double a, double b)`

**Inputs:** `family`: the family; `a`: the first parameter of the family, ignored by some families; `b`: the second parameter of the family, ignored by some families.

**Result:** returns normally when valid; otherwise throws `OrthopolyException`.

### familySupport

**In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

`Support familySupport(Family family, double a, double b)`

**Inputs:** `family`: the family; `a`: the first parameter of the family, ignored by some families; `b`: the second parameter of the family, ignored by some families.

**Result:** the end points.

### familyIsSymmetric

**In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

`boolean familyIsSymmetric(Family family, double a, double b)`

**Inputs:** `family`: the family; `a`: the first parameter of the family, ignored by some families; `b`: the second parameter of the family, ignored by some families.

**Result:** true when the weight is symmetric.

### recurrenceCoefficients

**In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

`RecurrencePair recurrenceCoefficients(Family family, double a, double b, long k)`

**Inputs:** `family`: the family; `a`: the first parameter of the family, ignored by some families; `b`: the second parameter of the family, ignored by some families; `k`: the index, 0 or more.

**Result:** the pair alpha and beta.

### recurrenceTable

**In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

`MonicPairs recurrenceTable(Family family, double a, double b, int len)`

**Inputs:** `family`: the family; `a`: the first parameter of the family, ignored by some families; `b`: the second parameter of the family, ignored by some families; `len`: the number of pairs, 1 or more.

**Result:** the arrays alpha and beta.

### chebyshevSeries

**In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

`double chebyshevSeries(double[] coeffs, double x)`

**Inputs:** `coeffs`: the coefficients, lowest order first; `x`: the point.

**Result:** the sum.

### legendreSeries

**In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

`double legendreSeries(double[] coeffs, double x)`

**Inputs:** `coeffs`: the coefficients, lowest order first; `x`: the point.

**Result:** the sum.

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

### gaussGegenbauer

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

`Rule gaussGegenbauer(double lambda, int n)`

**Inputs:** `lambda`: the parameter lambda; `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

### gaussJacobi

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

`Rule gaussJacobi(double alpha, double beta, int n)`

**Inputs:** `alpha`: the parameter alpha; `beta`: the parameter beta; `n`: the number of nodes, 1 or more.

**Result:** the nodes and the weights.

### gaussFromRecurrence

**In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

`Rule gaussFromRecurrence(double[] alpha, double[] beta)`

**Inputs:** `alpha`: the coefficients alpha; `beta`: the coefficients beta, as many as alpha.

**Result:** the nodes and the weights.

### stieltjes

**In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

`MonicPairs stieltjes(double[] nodes, double[] weights, int m)`

**Inputs:** `nodes`: the nodes of the measure; `weights`: the weights of the measure, as many as nodes; `m`: the number of pairs, from 1 to the number of nodes.

**Result:** the arrays alpha and beta.

### lanczos

**In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

`MonicPairs lanczos(double[] nodes, double[] weights, int m)`

**Inputs:** `nodes`: the nodes of the measure; `weights`: the weights of the measure, as many as nodes; `m`: the number of pairs, from 1 to the number of nodes.

**Result:** the arrays alpha and beta.

### version

`String version()`

**Inputs:** none.

**Result:** the version text.

### maxOrder

`long maxOrder()`

**Inputs:** none.

**Result:** the largest order.

### assocLegendreP
**In plain words:** Value of the associated Legendre function of degree l and order m. Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`double assocLegendreP(long l, long m, double x, Phase phase)`
**Inputs:** `l`: the degree, 0 or more; `m`: the order, 0 to l; `x`: the point x = cos(theta), -1 to 1; `phase`: the sign convention.
**Result:** the value.

### assocLegendrePWithDtheta
**In plain words:** Value of the associated Legendre function and its derivative in theta. Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`Derivative assocLegendrePWithDtheta(long l, long m, double theta, Phase phase)`
**Inputs:** `l`: the degree, 0 or more; `m`: the order, 0 to l; `theta`: the polar angle in radians; `phase`: the sign convention.
**Result:** the value and the derivative.

### assocLegendrePAll
**In plain words:** Table of the associated Legendre function for degrees 0 to lmax. The item (l, m) is at index l*(l+1)/2+m. Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`double[] assocLegendrePAll(int lmax, double x, Phase phase)`
**Inputs:** `lmax`: the largest degree, 0 or more; `x`: the point x = cos(theta), -1 to 1; `phase`: the sign convention.
**Result:** an array of (lmax+1)(lmax+2)/2 values.

### assocLegendrePOrthonormal
**In plain words:** Value of the orthonormal associated Legendre function of degree l and order m. Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`double assocLegendrePOrthonormal(long l, long m, double x, Phase phase)`
**Inputs:** `l`: the degree, 0 or more; `m`: the order, 0 to l; `x`: the point x = cos(theta), -1 to 1; `phase`: the sign convention.
**Result:** the value.

### assocLegendrePOrthonormalWithDtheta
**In plain words:** Value of the orthonormal associated Legendre function and its derivative in theta. Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`Derivative assocLegendrePOrthonormalWithDtheta(long l, long m, double theta, Phase phase)`
**Inputs:** `l`: the degree, 0 or more; `m`: the order, 0 to l; `theta`: the polar angle in radians; `phase`: the sign convention.
**Result:** the value and the derivative.

### assocLegendrePOrthonormalAll
**In plain words:** Table of the orthonormal associated Legendre function for degrees 0 to lmax. The item (l, m) is at index l*(l+1)/2+m. Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`double[] assocLegendrePOrthonormalAll(int lmax, double x, Phase phase)`
**Inputs:** `lmax`: the largest degree, 0 or more; `x`: the point x = cos(theta), -1 to 1; `phase`: the sign convention.
**Result:** an array of (lmax+1)(lmax+2)/2 values.

### assocLegendrePSchmidt
**In plain words:** Value of the Schmidt semi-normalised associated Legendre function of degree l and order m. Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`double assocLegendrePSchmidt(long l, long m, double x, Phase phase)`
**Inputs:** `l`: the degree, 0 or more; `m`: the order, 0 to l; `x`: the point x = cos(theta), -1 to 1; `phase`: the sign convention.
**Result:** the value.

### assocLegendrePSchmidtWithDtheta
**In plain words:** Value of the Schmidt semi-normalised associated Legendre function and its derivative in theta. Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`Derivative assocLegendrePSchmidtWithDtheta(long l, long m, double theta, Phase phase)`
**Inputs:** `l`: the degree, 0 or more; `m`: the order, 0 to l; `theta`: the polar angle in radians; `phase`: the sign convention.
**Result:** the value and the derivative.

### assocLegendrePSchmidtAll
**In plain words:** Table of the Schmidt semi-normalised associated Legendre function for degrees 0 to lmax. The item (l, m) is at index l*(l+1)/2+m. Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`double[] assocLegendrePSchmidtAll(int lmax, double x, Phase phase)`
**Inputs:** `lmax`: the largest degree, 0 or more; `x`: the point x = cos(theta), -1 to 1; `phase`: the sign convention.
**Result:** an array of (lmax+1)(lmax+2)/2 values.

### complexSphericalHarmonic
**In plain words:** Complex spherical harmonic of degree l and order m. Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`Spherical complexSphericalHarmonic(long l, long m, double theta, double phi, Phase phase)`
**Inputs:** `l`: the degree, 0 or more; `m`: the order, -l to l; `theta`: the polar angle in radians; `phi`: the azimuth in radians; `phase`: the sign convention.
**Result:** the real and imaginary parts.

### realSphericalHarmonic
**In plain words:** Real spherical harmonic of degree l and order m. Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`double realSphericalHarmonic(long l, long m, double theta, double phi, Phase phase)`
**Inputs:** `l`: the degree, 0 or more; `m`: the order, -l to l; `theta`: the polar angle in radians; `phi`: the azimuth in radians; `phase`: the sign convention.
**Result:** the value.

### zernikeRadial
**In plain words:** Radial Zernike polynomial R(n, m) at rho. Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`double zernikeRadial(long n, long m, double rho)`
**Inputs:** `n`: the radial degree, 0 or more; `m`: the azimuthal order, |m| at most n with n - |m| even; `rho`: the radius, 0 to 1.
**Result:** the value.

### zernikeRadialWithDerivative
**In plain words:** Radial Zernike polynomial and its derivative in rho. Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`Derivative zernikeRadialWithDerivative(long n, long m, double rho)`
**Inputs:** `n`: the radial degree, 0 or more; `m`: the azimuthal order, |m| at most n with n - |m| even; `rho`: the radius, 0 to 1.
**Result:** the value and the derivative.

### zernike
**In plain words:** Zernike polynomial at the polar point (rho, theta). Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`double zernike(long n, long m, double rho, double theta, ZernikeNorm norm)`
**Inputs:** `n`: the radial degree, 0 or more; `m`: the azimuthal order, |m| at most n with n - |m| even; `rho`: the radius, 0 to 1; `theta`: the angle in radians; `norm`: the normalisation.
**Result:** the value.

### zernikeWithGradient
**In plain words:** Zernike polynomial and its Cartesian gradient at (x, y). Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`Gradient zernikeWithGradient(long n, long m, double x, double y, ZernikeNorm norm)`
**Inputs:** `n`: the radial degree, 0 or more; `m`: the azimuthal order, |m| at most n with n - |m| even; `x`: the x coordinate, inside the unit disc; `y`: the y coordinate, inside the unit disc; `norm`: the normalisation.
**Result:** the value and the gradient.

### zernikeWavefront
**In plain words:** Wavefront sum of the Zernike terms at the polar point (rho, theta). Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`double zernikeWavefront(double[] coeffs, ZernikeOrder order, ZernikeNorm norm, double rho, double theta)`
**Inputs:** `coeffs`: the coefficients, from index 0; `order`: the index order; `norm`: the normalisation; `rho`: the radius, 0 to 1; `theta`: the angle in radians.
**Result:** the value.

### zernikeWavefrontWithGradient
**In plain words:** Wavefront sum and its Cartesian gradient at (x, y). Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`Gradient zernikeWavefrontWithGradient(double[] coeffs, ZernikeOrder order, ZernikeNorm norm, double x, double y)`
**Inputs:** `coeffs`: the coefficients, from index 0; `order`: the index order; `norm`: the normalisation; `x`: the x coordinate; `y`: the y coordinate.
**Result:** the value and the gradient.

### zernikeFit
**In plain words:** Least-squares fit of ncoeffs Zernike coefficients to values at the points (xs, ys). Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`double[] zernikeFit(ZernikeOrder order, ZernikeNorm norm, double[] xs, double[] ys, double[] values, int ncoeffs)`
**Inputs:** `order`: the index order; `norm`: the normalisation; `xs`: the x coordinates; `ys`: the y coordinates; `values`: the values at the points; `ncoeffs`: the number of coefficients, 1 or more.
**Result:** an array of ncoeffs coefficients.

### zernikeRms
**In plain words:** Rms wavefront error of the coefficients, piston left out. Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`double zernikeRms(double[] coeffs, ZernikeOrder order, ZernikeNorm norm)`
**Inputs:** `coeffs`: the coefficients, from index 0; `order`: the index order; `norm`: the normalisation.
**Result:** the value.

### zernikeRmsTotal
**In plain words:** Rms wavefront error of the coefficients, piston kept. Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`double zernikeRmsTotal(double[] coeffs, ZernikeOrder order, ZernikeNorm norm)`
**Inputs:** `coeffs`: the coefficients, from index 0; `order`: the index order; `norm`: the normalisation.
**Result:** the value.

### zernikeFitWorkLen
**In plain words:** Length of the work buffer of the fit, (ncoeffs + 1)^2. Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`long zernikeFitWorkLen(long ncoeffs)`
**Inputs:** `ncoeffs`: the number of coefficients.
**Result:** the length.

### zernikeOsaToNm
**In plain words:** Converts the Osa index j to (n, m). Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`ZernikeIndex zernikeOsaToNm(long j)`
**Inputs:** `j`: the index, 0 or more for Osa, 1 or more for Noll.
**Result:** n and m.

### zernikeNollToNm
**In plain words:** Converts the Noll index j to (n, m). Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`ZernikeIndex zernikeNollToNm(long j)`
**Inputs:** `j`: the index, 0 or more for Osa, 1 or more for Noll.
**Result:** n and m.

### zernikeNmToOsa
**In plain words:** Converts (n, m) to the Osa index j. Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`long zernikeNmToOsa(long n, long m)`
**Inputs:** `n`: the radial degree, 0 or more; `m`: the azimuthal order.
**Result:** the index j.

### zernikeNmToNoll
**In plain words:** Converts (n, m) to the Noll index j. Use it for the plain call first; the single-precision form takes `float` in place of `double`.
`long zernikeNmToNoll(long n, long m)`
**Inputs:** `n`: the radial degree, 0 or more; `m`: the azimuthal order.
**Result:** the index j.
## Measured inputs (uncertainty)

This section is separate from the plain calls above. You do not need it to use the package.

Each polynomial method and each `WithDerivative` method also has an overload with the same name that takes `Measured` inputs.
A `Measured` has `value()` and `stdDev()`. The inputs keep the order of the plain method; the order `n` stays a plain `long`.
The call returns a `Propagated` with `value()`, `stdDev()`, `gradient()` and `warnings()`.
For a method with a derivative, the result is a `PropagatedPair`.
A method that ends in `Propagate` takes the values, the standard deviations and a correlation matrix as arrays.

Side by side:

```java
double plain = Orthopoly.legendreP(3, 0.3);
Propagated measured = Orthopoly.legendreP(3, new Measured(0.3, 0.01));
// measured.value() has the same bits as plain.
System.out.println(plain + " " + measured.value() + " " + measured.stdDev());
```

- Plain calls do not change: the signatures, the types, the errors and the result bits are the same. Double and float arguments compile without a cast.
- A rejected measured call throws `OrthopolyException`. Near a corner or an input limit, the result comes with a `near_limit` warning.
- Use `Measured.exact(x)` for an input with no uncertainty.

## C functions represented differently

`rm_orthopoly_status_name` has no Java method. `OrthopolyException.kind()` gives the error name as an enum.
All other C header functions have Java methods. Scratch arrays and scalar output pointers are managed internally.
Methods ending in `All` take a length and return an array of that length.
The eight integer-only quadrature float functions use the method suffix `F32` described above.


The measured C functions have no page of their own. Java has them as same-name overloads and as methods that end in `Propagate`, described in the section above.

### recurrenceCoefficientsU

**In plain words:** Tells you the two recurrence numbers `alpha_k` and `beta_k` of `recurrence_coefficients` for family parameters with an uncertainty, together with the uncertainty of each result. Use it when a parameter of the family is a measured number.

`PropagatedPair recurrenceCoefficients(Family family, Measured a, Measured b, long k)`

**Result:** a `PropagatedPair` with alpha (first) and beta (second). An invalid parameter throws an `OrthopolyException`.

### recurrenceCoefficientsPropagate

**In plain words:** Tells you `alpha_k` and `beta_k` with their uncertainty and the full gradient. Use it when the two family parameters are correlated or when you need the partial derivatives.

`PropagatedPair recurrenceCoefficientsPropagate(Family family, long k, double[] values, double[] stdDevs, double[][] corr)`

**Result:** a `PropagatedPair` with alpha (first) and beta (second). `corr` is a 2 by 2 matrix, or null for the identity.

Not in this language: chebyshev_t_u, chebyshev_t_propagate, chebyshev_t_with_derivative_u, chebyshev_t_with_derivative_propagate, chebyshev_u_with_derivative_u, chebyshev_u_with_derivative_propagate, gegenbauer_c_u, gegenbauer_c_propagate, gegenbauer_c_with_derivative_u, gegenbauer_c_with_derivative_propagate, hermite_h_u, hermite_h_propagate, hermite_h_with_derivative_u, hermite_h_with_derivative_propagate, hermite_he_u, hermite_he_propagate, hermite_he_with_derivative_u, hermite_he_with_derivative_propagate, jacobi_p_u, jacobi_p_propagate, jacobi_p_with_derivative_u, jacobi_p_with_derivative_propagate, laguerre_l_u, laguerre_l_propagate, laguerre_l_with_derivative_u, laguerre_l_with_derivative_propagate, gen_laguerre_l_u, gen_laguerre_l_propagate, gen_laguerre_l_with_derivative_u, gen_laguerre_l_with_derivative_propagate, legendre_p_u, legendre_p_propagate, legendre_p_with_derivative_u, legendre_p_with_derivative_propagate

## Release notes

Version 0.1.2 adds the Java API over the C library, for double and float calculations.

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
