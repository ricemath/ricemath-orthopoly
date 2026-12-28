# ricemath-orthopoly for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-orthopoly/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orthopoly/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orthopoly/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orthopoly/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orthopoly/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orthopoly/blob/main/cobol/README.md)

This library evaluates orthogonal polynomials, their derivatives and series.
It also makes Gauss quadrature rules and monic recurrence coefficients.
The Kotlin package is `com.ricemath.orthopoly.kotlin`. It is a thin layer over the Java package
`com.ricemath.orthopoly`. It does no calculation itself: each function calls the Java method of
the same name, and the Java method calls the C library.
Kotlin gives named arguments, default arguments and results with field names.

The package is for the desktop and server JVM, Java 22 or later. It does not run on Android.

## Install

The package is not on a package index. Build it from the source folder. You need Java 22 or later,
`kotlinc` and a Rust toolchain. Run these steps in a copy of this repository.

1. Build the C library:

```sh
cargo build --release -p ricemath-orthopoly-capi
```

2. Compile the Java classes and then the Kotlin layer:

```sh
mkdir -p classes
javac --release 22 -d classes java/src/main/java/com/ricemath/orthopoly/*.java
kotlinc -jvm-target 22 -cp classes -d classes kotlin/src/main/kotlin/com/ricemath/orthopoly/kotlin/*.kt
```

3. Run your program with `classes` and `kotlin-stdlib.jar` in the class path. Set the system
property `ricemath.orthopoly.lib` to the full path of the C library (in `target/release/` of the copy).
On macOS the file is `libricemath_orthopoly_capi.dylib`; on Windows it is `ricemath_orthopoly_capi.dll`.
Enable native access with `--enable-native-access=ALL-UNNAMED`.

## Example

Save this as `Example.kt`:

```kotlin
import com.ricemath.orthopoly.kotlin.Orthopoly

fun main() {
    println(Orthopoly.legendreP(2, 0.5))
}
```

Compile and run on Linux:

```sh
kotlinc -jvm-target 22 -cp classes Example.kt -d example
java --enable-native-access=ALL-UNNAMED -Dricemath.orthopoly.lib=/absolute/path/libricemath_orthopoly_capi.so -cp classes:example:/path/to/kotlin-stdlib.jar ExampleKt
```

Output:

```text
-0.125
```

## Errors

A rejected call throws the unchecked `OrthopolyException`. No numeric status is returned.
`kind` gives an `ErrorKind`. `field` and `reason` give the text of the C detail;
`value` and `limit` give the unsigned 64-bit counts of the C detail.
For example:

```kotlin
try {
    Orthopoly.legendreP(Orthopoly.maxOrder() + 1, 0.5)
} catch (error: OrthopolyException) {
    println(error.kind())
    println(error.field())
    println(java.lang.Long.toUnsignedString(error.limit()))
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
Floating inputs must be finite. Family parameters have no unit.
For `Family.LAGUERRE`, `a` is alpha; for `GEGENBAUER`, `a` is lambda;
for `JACOBI`, `a` and `b` are alpha and beta. Other families ignore both parameters.
The arguments `a` and `b` of the `Double` forms have the default value 0.0.
A result with more than one number has field names, for example `Derivative` has `value` and
`derivative`, `Rule` has `nodes` and `weights`, and `Support` has `lo` and `hi`.
Results of the `Float` forms have the suffix `F32`. Returned arrays belong to the caller.

## Results with a standard deviation

A `Measured` has a `value` and a `stdDev`. Use `Measured.exact(x)` for an input with no uncertainty.
A call with `Measured` inputs returns a `Propagated`. It has `value`, `stdDev`, `gradient` and
`warnings`. Each warning has `input`, `name` and `text`. A warning named `near_limit` means that an
input is near a corner or an input limit. A function with a derivative returns a `PropagatedPair`
with `value` and `derivative`. A function that ends in `Propagate` takes arrays of values and of
standard deviations and a correlation matrix, or `null` for no correlation.

```kotlin
val plain = Orthopoly.legendreP(3, 0.3)
val measured = Orthopoly.legendreP(3, Measured(0.3, 0.01))
println("$plain ${measured.value()} ${measured.stdDev()}")
```

The value of the measured call has the same bits as the plain call.

<!-- functions:begin -->

## Functions

Each function is a method of `Orthopoly`. A function has the form for `Double` and the form for `Float`. A function with a standard deviation takes `Measured` inputs, and a function that ends in `Propagate` takes arrays. The C functions of each line are in the last column.

| Function | Inputs, with unit | Result, with unit | C functions |
| --- | --- | --- | --- |
| `legendreP` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | the value (no unit) | `legendre_p`, `legendre_p_f32`, `legendre_p_u` |
| `legendrePWithDerivative` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | the value and the derivative (no unit) | `legendre_p_with_derivative`, `legendre_p_with_derivative_f32`, `legendre_p_with_derivative_u` |
| `legendrePAll` | `x`: the point (no unit); `len`: the number of orders, 1 or more (no unit) | an array of `len` values (no unit) | `legendre_p_all`, `legendre_p_all_f32` |
| `chebyshevT` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | the value (no unit) | `chebyshev_t`, `chebyshev_t_f32`, `chebyshev_t_u` |
| `chebyshevTWithDerivative` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | the value and the derivative (no unit) | `chebyshev_t_with_derivative`, `chebyshev_t_with_derivative_f32`, `chebyshev_t_with_derivative_u` |
| `chebyshevTAll` | `x`: the point (no unit); `len`: the number of orders, 1 or more (no unit) | an array of `len` values (no unit) | `chebyshev_t_all`, `chebyshev_t_all_f32` |
| `chebyshevU` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | the value (no unit) | `chebyshev_u`, `chebyshev_u_f32`, `chebyshev_u_u` |
| `chebyshevUWithDerivative` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | the value and the derivative (no unit) | `chebyshev_u_with_derivative`, `chebyshev_u_with_derivative_f32`, `chebyshev_u_with_derivative_u` |
| `chebyshevUAll` | `x`: the point (no unit); `len`: the number of orders, 1 or more (no unit) | an array of `len` values (no unit) | `chebyshev_u_all`, `chebyshev_u_all_f32` |
| `hermiteH` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | the value (no unit) | `hermite_h`, `hermite_h_f32`, `hermite_h_u` |
| `hermiteHWithDerivative` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | the value and the derivative (no unit) | `hermite_h_with_derivative`, `hermite_h_with_derivative_f32`, `hermite_h_with_derivative_u` |
| `hermiteHAll` | `x`: the point (no unit); `len`: the number of orders, 1 or more (no unit) | an array of `len` values (no unit) | `hermite_h_all`, `hermite_h_all_f32` |
| `hermiteHe` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | the value (no unit) | `hermite_he`, `hermite_he_f32`, `hermite_he_u` |
| `hermiteHeWithDerivative` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | the value and the derivative (no unit) | `hermite_he_with_derivative`, `hermite_he_with_derivative_f32`, `hermite_he_with_derivative_u` |
| `hermiteHeAll` | `x`: the point (no unit); `len`: the number of orders, 1 or more (no unit) | an array of `len` values (no unit) | `hermite_he_all`, `hermite_he_all_f32` |
| `laguerreL` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | the value (no unit) | `laguerre_l`, `laguerre_l_f32`, `laguerre_l_u` |
| `laguerreLWithDerivative` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | the value and the derivative (no unit) | `laguerre_l_with_derivative`, `laguerre_l_with_derivative_f32`, `laguerre_l_with_derivative_u` |
| `laguerreLAll` | `x`: the point (no unit); `len`: the number of orders, 1 or more (no unit) | an array of `len` values (no unit) | `laguerre_l_all`, `laguerre_l_all_f32` |
| `genLaguerreL` | `n`: the order, 0 or more (no unit); `alpha`: the parameter alpha (no unit); `x`: the point (no unit) | the value (no unit) | `gen_laguerre_l`, `gen_laguerre_l_f32`, `gen_laguerre_l_u` |
| `genLaguerreLWithDerivative` | `n`: the order, 0 or more (no unit); `alpha`: the parameter alpha (no unit); `x`: the point (no unit) | the value and the derivative (no unit) | `gen_laguerre_l_with_derivative`, `gen_laguerre_l_with_derivative_f32`, `gen_laguerre_l_with_derivative_u` |
| `genLaguerreLAll` | `alpha`: the parameter alpha (no unit); `x`: the point (no unit); `len`: the number of orders, 1 or more (no unit) | an array of `len` values (no unit) | `gen_laguerre_l_all`, `gen_laguerre_l_all_f32` |
| `gegenbauerC` | `n`: the order, 0 or more (no unit); `lambda`: the parameter lambda (no unit); `x`: the point (no unit) | the value (no unit) | `gegenbauer_c`, `gegenbauer_c_f32`, `gegenbauer_c_u` |
| `gegenbauerCWithDerivative` | `n`: the order, 0 or more (no unit); `lambda`: the parameter lambda (no unit); `x`: the point (no unit) | the value and the derivative (no unit) | `gegenbauer_c_with_derivative`, `gegenbauer_c_with_derivative_f32`, `gegenbauer_c_with_derivative_u` |
| `gegenbauerCAll` | `lambda`: the parameter lambda (no unit); `x`: the point (no unit); `len`: the number of orders, 1 or more (no unit) | an array of `len` values (no unit) | `gegenbauer_c_all`, `gegenbauer_c_all_f32` |
| `jacobiP` | `n`: the order, 0 or more (no unit); `alpha`: the parameter alpha (no unit); `beta`: the parameter beta (no unit); `x`: the point (no unit) | the value (no unit) | `jacobi_p`, `jacobi_p_f32`, `jacobi_p_u` |
| `jacobiPWithDerivative` | `n`: the order, 0 or more (no unit); `alpha`: the parameter alpha (no unit); `beta`: the parameter beta (no unit); `x`: the point (no unit) | the value and the derivative (no unit) | `jacobi_p_with_derivative`, `jacobi_p_with_derivative_f32`, `jacobi_p_with_derivative_u` |
| `jacobiPAll` | `alpha`: the parameter alpha (no unit); `beta`: the parameter beta (no unit); `x`: the point (no unit); `len`: the number of orders, 1 or more (no unit) | an array of `len` values (no unit) | `jacobi_p_all`, `jacobi_p_all_f32` |
| `familyCheck` | `family`: the family (no unit); `a`: the first parameter of the family, ignored by some families (no unit); `b`: the second parameter of the family, ignored by some families (no unit) | none (no unit) | `family_check`, `family_check_f32` |
| `familySupport` | `family`: the family (no unit); `a`: the first parameter of the family, ignored by some families (no unit); `b`: the second parameter of the family, ignored by some families (no unit) | the end points (no unit) | `family_support`, `family_support_f32` |
| `familyIsSymmetric` | `family`: the family (no unit); `a`: the first parameter of the family, ignored by some families (no unit); `b`: the second parameter of the family, ignored by some families (no unit) | true when the weight is symmetric (no unit) | `family_is_symmetric`, `family_is_symmetric_f32` |
| `recurrenceCoefficients` | `family`: the family (no unit); `a`: the first parameter of the family, ignored by some families (no unit); `b`: the second parameter of the family, ignored by some families (no unit); `k`: the index, 0 or more (no unit) | the pair alpha and beta (no unit) | `recurrence_coefficients`, `recurrence_coefficients_f32`, `recurrence_coefficients_u` |
| `recurrenceTable` | `family`: the family (no unit); `a`: the first parameter of the family, ignored by some families (no unit); `b`: the second parameter of the family, ignored by some families (no unit); `len`: the number of pairs, 1 or more (no unit) | the arrays alpha and beta (no unit) | `recurrence_table`, `recurrence_table_f32` |
| `chebyshevSeries` | `coeffs`: the coefficients, lowest order first (no unit); `x`: the point (no unit) | the sum (no unit) | `chebyshev_series`, `chebyshev_series_f32` |
| `legendreSeries` | `coeffs`: the coefficients, lowest order first (no unit); `x`: the point (no unit) | the sum (no unit) | `legendre_series`, `legendre_series_f32` |
| `gaussLegendre` | `n`: the number of nodes, 1 or more (no unit) | the nodes and the weights (no unit) | `gauss_legendre` |
| `gaussChebyshevT` | `n`: the number of nodes, 1 or more (no unit) | the nodes and the weights (no unit) | `gauss_chebyshev_t` |
| `gaussChebyshevU` | `n`: the number of nodes, 1 or more (no unit) | the nodes and the weights (no unit) | `gauss_chebyshev_u` |
| `gaussLobattoLegendre` | `n`: the number of nodes, 1 or more (no unit) | the nodes and the weights (no unit) | `gauss_lobatto_legendre` |
| `gaussRadauLegendre` | `n`: the number of nodes, 1 or more (no unit) | the nodes and the weights (no unit) | `gauss_radau_legendre` |
| `gaussHermite` | `n`: the number of nodes, 1 or more (no unit) | the nodes and the weights (no unit) | `gauss_hermite` |
| `gaussHermiteE` | `n`: the number of nodes, 1 or more (no unit) | the nodes and the weights (no unit) | `gauss_hermite_e` |
| `gaussLaguerre` | `n`: the number of nodes, 1 or more (no unit) | the nodes and the weights (no unit) | `gauss_laguerre` |
| `gaussGenLaguerre` | `alpha`: the parameter alpha (no unit); `n`: the number of nodes, 1 or more (no unit) | the nodes and the weights (no unit) | `gauss_gen_laguerre`, `gauss_gen_laguerre_f32` |
| `gaussGegenbauer` | `lambda`: the parameter lambda (no unit); `n`: the number of nodes, 1 or more (no unit) | the nodes and the weights (no unit) | `gauss_gegenbauer`, `gauss_gegenbauer_f32` |
| `gaussJacobi` | `alpha`: the parameter alpha (no unit); `beta`: the parameter beta (no unit); `n`: the number of nodes, 1 or more (no unit) | the nodes and the weights (no unit) | `gauss_jacobi`, `gauss_jacobi_f32` |
| `gaussFromRecurrence` | `alpha`: the coefficients alpha (no unit); `beta`: the coefficients beta, as many as alpha (no unit) | the nodes and the weights (no unit) | `gauss_from_recurrence`, `gauss_from_recurrence_f32` |
| `stieltjes` | `nodes`: the nodes of the measure (no unit); `weights`: the weights of the measure, as many as nodes (no unit); `m`: the number of pairs, from 1 to the number of nodes (no unit) | the arrays alpha and beta (no unit) | `stieltjes`, `stieltjes_f32` |
| `lanczos` | `nodes`: the nodes of the measure (no unit); `weights`: the weights of the measure, as many as nodes (no unit); `m`: the number of pairs, from 1 to the number of nodes (no unit) | the arrays alpha and beta (no unit) | `lanczos`, `lanczos_f32` |
| `gaussLegendreF32` | `n`: the number of nodes, 1 or more (no unit) | the nodes and the weights (no unit) | `gauss_legendre_f32` |
| `gaussChebyshevTF32` | `n`: the number of nodes, 1 or more (no unit) | the nodes and the weights (no unit) | `gauss_chebyshev_t_f32` |
| `gaussChebyshevUF32` | `n`: the number of nodes, 1 or more (no unit) | the nodes and the weights (no unit) | `gauss_chebyshev_u_f32` |
| `gaussLobattoLegendreF32` | `n`: the number of nodes, 1 or more (no unit) | the nodes and the weights (no unit) | `gauss_lobatto_legendre_f32` |
| `gaussRadauLegendreF32` | `n`: the number of nodes, 1 or more (no unit) | the nodes and the weights (no unit) | `gauss_radau_legendre_f32` |
| `gaussHermiteF32` | `n`: the number of nodes, 1 or more (no unit) | the nodes and the weights (no unit) | `gauss_hermite_f32` |
| `gaussHermiteEF32` | `n`: the number of nodes, 1 or more (no unit) | the nodes and the weights (no unit) | `gauss_hermite_e_f32` |
| `gaussLaguerreF32` | `n`: the number of nodes, 1 or more (no unit) | the nodes and the weights (no unit) | `gauss_laguerre_f32` |
| `version` | none | the version text (no unit) | `version` |
| `maxOrder` | none | the largest order (no unit) | `max_order` |
| `legendrePPropagate` | `n`: the order, 0 or more (no unit); `values`: the input values (no unit); `stdDevs`: the input standard deviations, finite and not negative (no unit); `corr`: the row-major correlation matrix with one row for each input, or null for the identity (no unit) | the value, its standard deviation, its gradient and its warnings (no unit) | `legendre_p_propagate`, `legendre_p_propagate_f32` |
| `legendrePWithDerivativePropagate` | `n`: the order, 0 or more (no unit); `values`: the input values (no unit); `stdDevs`: the input standard deviations, finite and not negative (no unit); `corr`: the correlation matrix, or null for the identity (no unit) | the results for the value and for the derivative (no unit) | `legendre_p_with_derivative_propagate`, `legendre_p_with_derivative_propagate_f32` |
| `chebyshevTPropagate` | `n`: the order, 0 or more (no unit); `values`: the input values (no unit); `stdDevs`: the input standard deviations, finite and not negative (no unit); `corr`: the correlation matrix, or null for the identity (no unit) | the value, its standard deviation, its gradient and its warnings (no unit) | `chebyshev_t_propagate`, `chebyshev_t_propagate_f32` |
| `chebyshevTWithDerivativePropagate` | `n`: the order, 0 or more (no unit); `values`: the input values (no unit); `stdDevs`: the input standard deviations, finite and not negative (no unit); `corr`: the correlation matrix, or null for the identity (no unit) | the results for the value and for the derivative (no unit) | `chebyshev_t_with_derivative_propagate`, `chebyshev_t_with_derivative_propagate_f32` |
| `chebyshevUPropagate` | `n`: the order, 0 or more (no unit); `values`: the input values (no unit); `stdDevs`: the input standard deviations, finite and not negative (no unit); `corr`: the correlation matrix, or null for the identity (no unit) | the value, its standard deviation, its gradient and its warnings (no unit) | `chebyshev_u_propagate`, `chebyshev_u_propagate_f32` |
| `chebyshevUWithDerivativePropagate` | `n`: the order, 0 or more (no unit); `values`: the input values (no unit); `stdDevs`: the input standard deviations, finite and not negative (no unit); `corr`: the correlation matrix, or null for the identity (no unit) | the results for the value and for the derivative (no unit) | `chebyshev_u_with_derivative_propagate`, `chebyshev_u_with_derivative_propagate_f32` |
| `hermiteHPropagate` | `n`: the order, 0 or more (no unit); `values`: the input values (no unit); `stdDevs`: the input standard deviations, finite and not negative (no unit); `corr`: the correlation matrix, or null for the identity (no unit) | the value, its standard deviation, its gradient and its warnings (no unit) | `hermite_h_propagate`, `hermite_h_propagate_f32` |
| `hermiteHWithDerivativePropagate` | `n`: the order, 0 or more (no unit); `values`: the input values (no unit); `stdDevs`: the input standard deviations, finite and not negative (no unit); `corr`: the correlation matrix, or null for the identity (no unit) | the results for the value and for the derivative (no unit) | `hermite_h_with_derivative_propagate`, `hermite_h_with_derivative_propagate_f32` |
| `hermiteHePropagate` | `n`: the order, 0 or more (no unit); `values`: the input values (no unit); `stdDevs`: the input standard deviations, finite and not negative (no unit); `corr`: the correlation matrix, or null for the identity (no unit) | the value, its standard deviation, its gradient and its warnings (no unit) | `hermite_he_propagate`, `hermite_he_propagate_f32` |
| `hermiteHeWithDerivativePropagate` | `n`: the order, 0 or more (no unit); `values`: the input values (no unit); `stdDevs`: the input standard deviations, finite and not negative (no unit); `corr`: the correlation matrix, or null for the identity (no unit) | the results for the value and for the derivative (no unit) | `hermite_he_with_derivative_propagate`, `hermite_he_with_derivative_propagate_f32` |
| `laguerreLPropagate` | `n`: the order, 0 or more (no unit); `values`: the input values (no unit); `stdDevs`: the input standard deviations, finite and not negative (no unit); `corr`: the correlation matrix, or null for the identity (no unit) | the value, its standard deviation, its gradient and its warnings (no unit) | `laguerre_l_propagate`, `laguerre_l_propagate_f32` |
| `laguerreLWithDerivativePropagate` | `n`: the order, 0 or more (no unit); `values`: the input values (no unit); `stdDevs`: the input standard deviations, finite and not negative (no unit); `corr`: the correlation matrix, or null for the identity (no unit) | the results for the value and for the derivative (no unit) | `laguerre_l_with_derivative_propagate`, `laguerre_l_with_derivative_propagate_f32` |
| `gegenbauerCPropagate` | `n`: the order, 0 or more (no unit); `values`: the input values (no unit); `stdDevs`: the input standard deviations, finite and not negative (no unit); `corr`: the correlation matrix, or null for the identity (no unit) | the value, its standard deviation, its gradient and its warnings (no unit) | `gegenbauer_c_propagate`, `gegenbauer_c_propagate_f32` |
| `gegenbauerCWithDerivativePropagate` | `n`: the order, 0 or more (no unit); `values`: the input values: lambda, then x (no unit); `stdDevs`: the input standard deviations, finite and not negative (no unit); `corr`: the correlation matrix, or null for the identity (no unit) | the results for the value and for the derivative (no unit) | `gegenbauer_c_with_derivative_propagate`, `gegenbauer_c_with_derivative_propagate_f32` |
| `genLaguerreLPropagate` | `n`: the order, 0 or more (no unit); `values`: the input values (no unit); `stdDevs`: the input standard deviations, finite and not negative (no unit); `corr`: the correlation matrix, or null for the identity (no unit) | the value, its standard deviation, its gradient and its warnings (no unit) | `gen_laguerre_l_propagate`, `gen_laguerre_l_propagate_f32` |
| `genLaguerreLWithDerivativePropagate` | `n`: the order, 0 or more (no unit); `values`: the input values: alpha, then x (no unit); `stdDevs`: the input standard deviations, finite and not negative (no unit); `corr`: the correlation matrix, or null for the identity (no unit) | the results for the value and for the derivative (no unit) | `gen_laguerre_l_with_derivative_propagate`, `gen_laguerre_l_with_derivative_propagate_f32` |
| `jacobiPPropagate` | `n`: the order, 0 or more (no unit); `values`: the input values (no unit); `stdDevs`: the input standard deviations, finite and not negative (no unit); `corr`: the correlation matrix, or null for the identity (no unit) | the value, its standard deviation, its gradient and its warnings (no unit) | `jacobi_p_propagate`, `jacobi_p_propagate_f32` |
| `jacobiPWithDerivativePropagate` | `n`: the order, 0 or more (no unit); `values`: the input values: alpha, beta, then x (no unit); `stdDevs`: the input standard deviations, finite and not negative (no unit); `corr`: the correlation matrix, or null for the identity (no unit) | the results for the value and for the derivative (no unit) | `jacobi_p_with_derivative_propagate`, `jacobi_p_with_derivative_propagate_f32` |
| `recurrenceCoefficientsPropagate` | `family`: the family (no unit); `k`: the index, 0 or more (no unit); `values`: the values of the two parameters a and b (no unit); `stdDevs`: the standard deviations of a and b, finite and not negative (no unit); `corr`: the 2 by 2 correlation matrix, or null for the identity (no unit) | the results alpha (first) and beta (second) (no unit) | `recurrence_coefficients_propagate`, `recurrence_coefficients_propagate_f32` |
| `assocLegendreP` | `l`: the degree, 0 or more (no unit); `m`: the order, 0 to l (no unit); `x`: the point x = cos(theta), -1 to 1 (no unit); `phase`: the sign convention (no unit) | the value (no unit) | `assoc_legendre_p`, `assoc_legendre_p_f32` |
| `assocLegendrePWithDtheta` | `l`: the degree, 0 or more (no unit); `m`: the order, 0 to l (no unit); `theta`: the polar angle in radians; `phase`: the sign convention (no unit) | the value and the derivative (no unit) | `assoc_legendre_p_with_dtheta`, `assoc_legendre_p_with_dtheta_f32` |
| `assocLegendrePAll` | `lmax`: the largest degree, 0 or more (no unit); `x`: the point x = cos(theta), -1 to 1 (no unit); `phase`: the sign convention (no unit) | an array of (lmax+1)(lmax+2)/2 values (no unit) | `assoc_legendre_p_all`, `assoc_legendre_p_all_f32` |
| `assocLegendrePOrthonormal` | `l`: the degree, 0 or more (no unit); `m`: the order, 0 to l (no unit); `x`: the point x = cos(theta), -1 to 1 (no unit); `phase`: the sign convention (no unit) | the value (no unit) | `assoc_legendre_p_orthonormal`, `assoc_legendre_p_orthonormal_f32` |
| `assocLegendrePOrthonormalWithDtheta` | `l`: the degree, 0 or more (no unit); `m`: the order, 0 to l (no unit); `theta`: the polar angle in radians; `phase`: the sign convention (no unit) | the value and the derivative (no unit) | `assoc_legendre_p_orthonormal_with_dtheta`, `assoc_legendre_p_orthonormal_with_dtheta_f32` |
| `assocLegendrePOrthonormalAll` | `lmax`: the largest degree, 0 or more (no unit); `x`: the point x = cos(theta), -1 to 1 (no unit); `phase`: the sign convention (no unit) | an array of (lmax+1)(lmax+2)/2 values (no unit) | `assoc_legendre_p_orthonormal_all`, `assoc_legendre_p_orthonormal_all_f32` |
| `assocLegendrePSchmidt` | `l`: the degree, 0 or more (no unit); `m`: the order, 0 to l (no unit); `x`: the point x = cos(theta), -1 to 1 (no unit); `phase`: the sign convention (no unit) | the value (no unit) | `assoc_legendre_p_schmidt`, `assoc_legendre_p_schmidt_f32` |
| `assocLegendrePSchmidtWithDtheta` | `l`: the degree, 0 or more (no unit); `m`: the order, 0 to l (no unit); `theta`: the polar angle in radians; `phase`: the sign convention (no unit) | the value and the derivative (no unit) | `assoc_legendre_p_schmidt_with_dtheta`, `assoc_legendre_p_schmidt_with_dtheta_f32` |
| `assocLegendrePSchmidtAll` | `lmax`: the largest degree, 0 or more (no unit); `x`: the point x = cos(theta), -1 to 1 (no unit); `phase`: the sign convention (no unit) | an array of (lmax+1)(lmax+2)/2 values (no unit) | `assoc_legendre_p_schmidt_all`, `assoc_legendre_p_schmidt_all_f32` |
| `complexSphericalHarmonic` | `l`: the degree, 0 or more (no unit); `m`: the order, -l to l (no unit); `theta`: the polar angle in radians; `phi`: the azimuth in radians; `phase`: the sign convention (no unit) | the real and imaginary parts (no unit) | `complex_spherical_harmonic`, `complex_spherical_harmonic_f32` |
| `realSphericalHarmonic` | `l`: the degree, 0 or more (no unit); `m`: the order, -l to l (no unit); `theta`: the polar angle in radians; `phi`: the azimuth in radians; `phase`: the sign convention (no unit) | the value (no unit) | `real_spherical_harmonic`, `real_spherical_harmonic_f32` |
| `zernikeRadial` | `n`: the radial degree, 0 or more (no unit); `m`: the azimuthal order, |m| at most n with n - |m| even (no unit); `rho`: the radius, 0 to 1 (no unit) | the value (no unit) | `zernike_radial`, `zernike_radial_f32` |
| `zernikeRadialWithDerivative` | `n`: the radial degree, 0 or more (no unit); `m`: the azimuthal order, |m| at most n with n - |m| even (no unit); `rho`: the radius, 0 to 1 (no unit) | the value and the derivative (no unit) | `zernike_radial_with_derivative`, `zernike_radial_with_derivative_f32` |
| `zernike` | `n`: the radial degree, 0 or more (no unit); `m`: the azimuthal order, |m| at most n with n - |m| even (no unit); `rho`: the radius, 0 to 1 (no unit); `theta`: the angle in radians; `norm`: the normalisation (no unit) | the value (no unit) | `zernike`, `zernike_f32` |
| `zernikeWithGradient` | `n`: the radial degree, 0 or more (no unit); `m`: the azimuthal order, |m| at most n with n - |m| even (no unit); `x`: the x coordinate, inside the unit disc; `y`: the y coordinate, inside the unit disc; `norm`: the normalisation (no unit) | the value and the gradient (no unit) | `zernike_with_gradient`, `zernike_with_gradient_f32` |
| `zernikeWavefront` | `coeffs`: the coefficients, from index 0 (no unit); `order`: the index order (no unit); `norm`: the normalisation (no unit); `rho`: the radius, 0 to 1 (no unit); `theta`: the angle in radians | the value (no unit) | `zernike_wavefront`, `zernike_wavefront_f32` |
| `zernikeWavefrontWithGradient` | `coeffs`: the coefficients, from index 0 (no unit); `order`: the index order (no unit); `norm`: the normalisation (no unit); `x`: the x coordinate (no unit); `y`: the y coordinate (no unit) | the value and the gradient (no unit) | `zernike_wavefront_with_gradient`, `zernike_wavefront_with_gradient_f32` |
| `zernikeFit` | `order`: the index order (no unit); `norm`: the normalisation (no unit); `xs`: the x coordinates (no unit); `ys`: the y coordinates (no unit); `values`: the values at the points (no unit); `ncoeffs`: the number of coefficients, 1 or more (no unit) | an array of ncoeffs coefficients (no unit) | `zernike_fit`, `zernike_fit_f32` |
| `zernikeRms` | `coeffs`: the coefficients, from index 0 (no unit); `order`: the index order (no unit); `norm`: the normalisation (no unit) | the value (no unit) | `zernike_rms`, `zernike_rms_f32` |
| `zernikeRmsTotal` | `coeffs`: the coefficients, from index 0 (no unit); `order`: the index order (no unit); `norm`: the normalisation (no unit) | the value (no unit) | `zernike_rms_total`, `zernike_rms_total_f32` |
| `zernikeFitWorkLen` | `ncoeffs`: the number of coefficients (no unit) | the length (no unit) | `zernike_fit_work_len` |
| `zernikeOsaToNm` | `j`: the index, 0 or more for Osa, 1 or more for Noll (no unit) | n and m (no unit) | `zernike_osa_to_nm` |
| `zernikeNollToNm` | `j`: the index, 0 or more for Osa, 1 or more for Noll (no unit) | n and m (no unit) | `zernike_noll_to_nm` |
| `zernikeNmToOsa` | `n`: the radial degree, 0 or more (no unit); `m`: the azimuthal order (no unit) | the index j (no unit) | `zernike_nm_to_osa` |
| `zernikeNmToNoll` | `n`: the radial degree, 0 or more (no unit); `m`: the azimuthal order (no unit) | the index j (no unit) | `zernike_nm_to_noll` |

The `Measured` and `Propagate` forms of a function have the same name as the plain function. The sections below give the plain words of each function.

### legendreP

**In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

`fun legendreP(n: Long, x: Double): Double`

**Result:** the value

### legendrePWithDerivative

**In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`fun legendrePWithDerivative(n: Long, x: Double): Derivative`

**Result:** the value and the derivative

### legendrePAll

**In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`fun legendrePAll(x: Double, len: Int): DoubleArray`

**Result:** an array of `len` values

### chebyshevT

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

`fun chebyshevT(n: Long, x: Double): Double`

**Result:** the value

### chebyshevTWithDerivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`fun chebyshevTWithDerivative(n: Long, x: Double): Derivative`

**Result:** the value and the derivative

### chebyshevTAll

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`fun chebyshevTAll(x: Double, len: Int): DoubleArray`

**Result:** an array of `len` values

### chebyshevU

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

`fun chebyshevU(n: Long, x: Double): Double`

**Result:** the value

### chebyshevUWithDerivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`fun chebyshevUWithDerivative(n: Long, x: Double): Derivative`

**Result:** the value and the derivative

### chebyshevUAll

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`fun chebyshevUAll(x: Double, len: Int): DoubleArray`

**Result:** an array of `len` values

### hermiteH

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

`fun hermiteH(n: Long, x: Double): Double`

**Result:** the value

### hermiteHWithDerivative

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`fun hermiteHWithDerivative(n: Long, x: Double): Derivative`

**Result:** the value and the derivative

### hermiteHAll

**In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`fun hermiteHAll(x: Double, len: Int): DoubleArray`

**Result:** an array of `len` values

### hermiteHe

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

`fun hermiteHe(n: Long, x: Double): Double`

**Result:** the value

### hermiteHeWithDerivative

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`fun hermiteHeWithDerivative(n: Long, x: Double): Derivative`

**Result:** the value and the derivative

### hermiteHeAll

**In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`fun hermiteHeAll(x: Double, len: Int): DoubleArray`

**Result:** an array of `len` values

### laguerreL

**In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

`fun laguerreL(n: Long, x: Double): Double`

**Result:** the value

### laguerreLWithDerivative

**In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`fun laguerreLWithDerivative(n: Long, x: Double): Derivative`

**Result:** the value and the derivative

### laguerreLAll

**In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`fun laguerreLAll(x: Double, len: Int): DoubleArray`

**Result:** an array of `len` values

### genLaguerreL

**In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

`fun genLaguerreL(n: Long, alpha: Double, x: Double): Double`

**Result:** the value

### genLaguerreLWithDerivative

**In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`fun genLaguerreLWithDerivative(n: Long, alpha: Double, x: Double): Derivative`

**Result:** the value and the derivative

### genLaguerreLAll

**In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`fun genLaguerreLAll(alpha: Double, x: Double, len: Int): DoubleArray`

**Result:** an array of `len` values

### gegenbauerC

**In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

`fun gegenbauerC(n: Long, lambda: Double, x: Double): Double`

**Result:** the value

### gegenbauerCWithDerivative

**In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`fun gegenbauerCWithDerivative(n: Long, lambda: Double, x: Double): Derivative`

**Result:** the value and the derivative

### gegenbauerCAll

**In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`fun gegenbauerCAll(lambda: Double, x: Double, len: Int): DoubleArray`

**Result:** an array of `len` values

### jacobiP

**In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

`fun jacobiP(n: Long, alpha: Double, beta: Double, x: Double): Double`

**Result:** the value

### jacobiPWithDerivative

**In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`fun jacobiPWithDerivative(n: Long, alpha: Double, beta: Double, x: Double): Derivative`

**Result:** the value and the derivative

### jacobiPAll

**In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`fun jacobiPAll(alpha: Double, beta: Double, x: Double, len: Int): DoubleArray`

**Result:** an array of `len` values

### recurrenceCoefficients

**In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

`fun recurrenceCoefficients(family: Family, a: Double = 0.0, b: Double = 0.0, k: Long): RecurrencePair`

**Result:** the pair alpha and beta

### recurrenceTable

**In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

`fun recurrenceTable(family: Family, a: Double = 0.0, b: Double = 0.0, len: Int): MonicPairs`

**Result:** the arrays alpha and beta

### gaussLegendre

**In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

`fun gaussLegendre(n: Int): Rule`

**Result:** the nodes and the weights

### gaussChebyshevT

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

`fun gaussChebyshevT(n: Int): Rule`

**Result:** the nodes and the weights

### gaussChebyshevU

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

`fun gaussChebyshevU(n: Int): Rule`

**Result:** the nodes and the weights

### gaussLobattoLegendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

`fun gaussLobattoLegendre(n: Int): Rule`

**Result:** the nodes and the weights

### gaussRadauLegendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

`fun gaussRadauLegendre(n: Int): Rule`

**Result:** the nodes and the weights

### gaussHermite

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

`fun gaussHermite(n: Int): Rule`

**Result:** the nodes and the weights

### gaussHermiteE

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

`fun gaussHermiteE(n: Int): Rule`

**Result:** the nodes and the weights

### gaussLaguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

`fun gaussLaguerre(n: Int): Rule`

**Result:** the nodes and the weights

### gaussGenLaguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

`fun gaussGenLaguerre(alpha: Double, n: Int): Rule`

**Result:** the nodes and the weights

### gaussGegenbauer

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

`fun gaussGegenbauer(lambda: Double, n: Int): Rule`

**Result:** the nodes and the weights

### gaussJacobi

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

`fun gaussJacobi(alpha: Double, beta: Double, n: Int): Rule`

**Result:** the nodes and the weights

### gaussFromRecurrence

**In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

`fun gaussFromRecurrence(alpha: DoubleArray, beta: DoubleArray): Rule`

**Result:** the nodes and the weights

### chebyshevSeries

**In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

`fun chebyshevSeries(coeffs: DoubleArray, x: Double): Double`

**Result:** the sum

### legendreSeries

**In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

`fun legendreSeries(coeffs: DoubleArray, x: Double): Double`

**Result:** the sum

### stieltjes

**In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

`fun stieltjes(nodes: DoubleArray, weights: DoubleArray, m: Int): MonicPairs`

**Result:** the arrays alpha and beta

### lanczos

**In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

`fun lanczos(nodes: DoubleArray, weights: DoubleArray, m: Int): MonicPairs`

**Result:** the arrays alpha and beta

### familyCheck

**In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

`fun familyCheck(family: Family, a: Double = 0.0, b: Double = 0.0): Unit`

**Result:** none

### familySupport

**In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

`fun familySupport(family: Family, a: Double = 0.0, b: Double = 0.0): Support`

**Result:** the end points

### familyIsSymmetric

**In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

`fun familyIsSymmetric(family: Family, a: Double = 0.0, b: Double = 0.0): Boolean`

**Result:** true when the weight is symmetric

### chebyshevTPropagate

**In plain words:** Tells you the value of `chebyshev_t` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`fun chebyshevTPropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Propagated`

**Result:** the value, its standard deviation, its gradient and its warnings

### chebyshevTWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `chebyshev_t_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`fun chebyshevTWithDerivativePropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): PropagatedPair`

**Result:** the results for the value and for the derivative

### chebyshevUWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `chebyshev_u_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`fun chebyshevUWithDerivativePropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): PropagatedPair`

**Result:** the results for the value and for the derivative

### gegenbauerCPropagate

**In plain words:** Tells you the value of `gegenbauer_c` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`fun gegenbauerCPropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Propagated`

**Result:** the value, its standard deviation, its gradient and its warnings

### gegenbauerCWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `gegenbauer_c_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`fun gegenbauerCWithDerivativePropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): PropagatedPair`

**Result:** the results for the value and for the derivative

### hermiteHPropagate

**In plain words:** Tells you the value of `hermite_h` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`fun hermiteHPropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Propagated`

**Result:** the value, its standard deviation, its gradient and its warnings

### hermiteHWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `hermite_h_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`fun hermiteHWithDerivativePropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): PropagatedPair`

**Result:** the results for the value and for the derivative

### hermiteHePropagate

**In plain words:** Tells you the value of `hermite_he` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`fun hermiteHePropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Propagated`

**Result:** the value, its standard deviation, its gradient and its warnings

### hermiteHeWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `hermite_he_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`fun hermiteHeWithDerivativePropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): PropagatedPair`

**Result:** the results for the value and for the derivative

### jacobiPPropagate

**In plain words:** Tells you the value of `jacobi_p` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`fun jacobiPPropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Propagated`

**Result:** the value, its standard deviation, its gradient and its warnings

### recurrenceCoefficientsPropagate

**In plain words:** Tells you `alpha_k` and `beta_k` with their uncertainty and the full gradient. Use it when the two family parameters are correlated or when you need the partial derivatives.

`fun recurrenceCoefficientsPropagate(family: Family, k: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): PropagatedPair`

**Result:** the results alpha (first) and beta (second)

### jacobiPWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `jacobi_p_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`fun jacobiPWithDerivativePropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): PropagatedPair`

**Result:** the results for the value and for the derivative

### laguerreLPropagate

**In plain words:** Tells you the value of `laguerre_l` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`fun laguerreLPropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Propagated`

**Result:** the value, its standard deviation, its gradient and its warnings

### laguerreLWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `laguerre_l_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`fun laguerreLWithDerivativePropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): PropagatedPair`

**Result:** the results for the value and for the derivative

### genLaguerreLPropagate

**In plain words:** Tells you the value of `gen_laguerre_l` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`fun genLaguerreLPropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Propagated`

**Result:** the value, its standard deviation, its gradient and its warnings

### genLaguerreLWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `gen_laguerre_l_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`fun genLaguerreLWithDerivativePropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): PropagatedPair`

**Result:** the results for the value and for the derivative

### legendrePPropagate

**In plain words:** Tells you the value of `legendre_p` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`fun legendrePPropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): Propagated`

**Result:** the value, its standard deviation, its gradient and its warnings

### legendrePWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `legendre_p_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`fun legendrePWithDerivativePropagate(n: Long, values: DoubleArray, stdDevs: DoubleArray, corr: Array<DoubleArray>? = null): PropagatedPair`

**Result:** the results for the value and for the derivative

Not in this language: chebyshev_t_u, chebyshev_t_with_derivative_u, chebyshev_u_with_derivative_u, gegenbauer_c_u, gegenbauer_c_with_derivative_u, hermite_h_u, hermite_h_with_derivative_u, hermite_he_u, hermite_he_with_derivative_u, jacobi_p_u, recurrence_coefficients_u, jacobi_p_with_derivative_u, laguerre_l_u, laguerre_l_with_derivative_u, gen_laguerre_l_u, gen_laguerre_l_with_derivative_u, legendre_p_u, legendre_p_with_derivative_u

<!-- functions:end -->

## Release notes

Version 0.1.2 adds the Kotlin package over the Java package, for `Double` and `Float` calculations.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
