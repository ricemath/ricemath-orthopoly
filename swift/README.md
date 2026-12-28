# ricemath-orthopoly for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-orthopoly/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orthopoly/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orthopoly/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orthopoly/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orthopoly/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orthopoly/blob/main/cobol/README.md)

This package evaluates orthogonal polynomials, their derivatives and series.
It also makes Gauss quadrature rules and monic recurrence coefficients.
The package is a Swift 6 package for Linux. It calls the C library of this project.
It needs no other Swift package. The parts for iPhone and Mac are not in this release.

## Install

The package is not on a Swift package index. Build it from the source.
You need Swift 6 and a Rust toolchain. Run these steps in a copy of this repository.

1. Build the C library:

```sh
cargo build --release -p ricemath-orthopoly-capi
```

2. Use the `swift/` folder as a path dependency in the `Package.swift` of your program:

```swift
dependencies: [
    .package(path: "/path/to/ricemath-orthopoly/swift"),
],
targets: [
    .executableTarget(
        name: "MyProgram",
        dependencies: [.product(name: "RiceMathOrthopoly", package: "swift")]),
]
```

3. Tell the linker where the C library is, when you build and when you run:

```sh
swift build -Xlinker -L/path/to/ricemath-orthopoly/target/release \
  -Xlinker -rpath -Xlinker /path/to/ricemath-orthopoly/target/release
```

Then write `import RiceMathOrthopoly` in your code.

## Example

This program is `swift/Sources/RiceMathOrthopolyExample/main.swift`. The gate runs it and compares the output with this page.

<!-- example:begin -->
```swift
import RiceMathOrthopoly

do {
    let value = try legendreP(3, 0.5)
    print("P3(0.5) = \(value)")
    let pair = try chebyshevTWithDerivative(4, 0.5)
    print("T4(0.5) = \(pair.value), slope \(pair.derivative)")
    let rule = try gaussLegendre(3)
    let integral = zip(rule.nodes, rule.weights).reduce(0.0) { $0 + $1.1 * $1.0 * $1.0 }
    print("integral of x^2 from -1 to 1 = \(integral)")
    let m = try legendrePU(3, Measured(0.5, stdDev: 0.01))
    print("P3 = \(m.value) +- \(m.stdDev), note: \(m.note.text)")
    _ = try legendreP(3, Double.nan)
} catch let error as OrthopolyError {
    print("error kind: \(error.kind), name: \(error.name)")
}
```

Output:

```text
P3(0.5) = -0.4375
T4(0.5) = -0.5, slope -4.0
integral of x^2 from -1 to 1 = 0.6666666666666666
P3 = -0.4375 +- 0.003750000000000001, note: no note
error kind: invalidInput, name: x
```
<!-- example:end -->

## Errors

Each function that can fail has `throws`. The error is an `OrthopolyError`.
Its `kind` is an `ErrorKind`: `invalidInput`, `orderTooLarge`, `lengthMismatch`, `emptySlice`,
`noConvergence`, `nullPointer`, `panic`, `unknownError`, `unknownFamily`, `badStdDev`,
`badCorrelation` or `unavailable`. Its `name` is the name of the input at fault (for example `x`),
and `reason`, `value` and `limit` give more detail when the library has it.

```swift
do {
    _ = try legendreP(3, Double.nan)
} catch let error as OrthopolyError {
    print(error.kind, error.name) // invalidInput x
}
```

A negative order or length gives `invalidInput`. Use `maxOrder()` to read the largest order.

## Results with a standard deviation

A function with the ending `U` (for example `legendrePU`) takes `Measured` numbers:
a value and its standard deviation (`Measured(0.5, stdDev: 0.01)`).
It gives a `MeasuredResult` with `value`, `stdDev` and `note`.
A function with the ending `Propagate` takes a list of values, a list of standard deviations
and, if you want, the correlation matrix as one list (row by row). It gives a `Propagated` result
with `values`, `stdDevs`, `notes` and the `gradient`.
Read the `note` of each result, also when no error is thrown: `note.kind` is 0 for no note,
1 for a value near a limit and 2 for a value that is not available. `note.input` is the position
of the input (from 1) and `note.text` is the text of the note.

## Inputs and results

All numbers have no unit. Each function with a real input also takes `Float` and gives `Float`.
A function with no real input has a form with the ending `F32` for `Float`.
A result with two parts is a `struct` (for example `Derivative`, `Rule` or `Support`); each
`struct` is `Sendable`. The families are the cases of `Family`.
The functions have no global state, so you can call them from several threads.

## Functions

One line for each function:

<!-- function-table:begin -->

| Function | Inputs | Result |
| --- | --- | --- |
| `legendreP(_:_:)` (also with `Float`) | `n` (whole number), `x` (number, no unit) | `Double` (numbers, no unit) |
| `legendrePWithDerivative(_:_:)` (also with `Float`) | `n` (whole number), `x` (number, no unit) | `Derivative<T>` (numbers, no unit) |
| `legendrePAll(_:count:)` (also with `Float`) | `x` (number, no unit), `count` (whole number) | `[T]` (numbers, no unit) |
| `chebyshevT(_:_:)` (also with `Float`) | `n` (whole number), `x` (number, no unit) | `Double` (numbers, no unit) |
| `chebyshevTWithDerivative(_:_:)` (also with `Float`) | `n` (whole number), `x` (number, no unit) | `Derivative<T>` (numbers, no unit) |
| `chebyshevTAll(_:count:)` (also with `Float`) | `x` (number, no unit), `count` (whole number) | `[T]` (numbers, no unit) |
| `chebyshevU(_:_:)` (also with `Float`) | `n` (whole number), `x` (number, no unit) | `Double` (numbers, no unit) |
| `chebyshevUWithDerivative(_:_:)` (also with `Float`) | `n` (whole number), `x` (number, no unit) | `Derivative<T>` (numbers, no unit) |
| `chebyshevUAll(_:count:)` (also with `Float`) | `x` (number, no unit), `count` (whole number) | `[T]` (numbers, no unit) |
| `hermiteH(_:_:)` (also with `Float`) | `n` (whole number), `x` (number, no unit) | `Double` (numbers, no unit) |
| `hermiteHWithDerivative(_:_:)` (also with `Float`) | `n` (whole number), `x` (number, no unit) | `Derivative<T>` (numbers, no unit) |
| `hermiteHAll(_:count:)` (also with `Float`) | `x` (number, no unit), `count` (whole number) | `[T]` (numbers, no unit) |
| `hermiteHe(_:_:)` (also with `Float`) | `n` (whole number), `x` (number, no unit) | `Double` (numbers, no unit) |
| `hermiteHeWithDerivative(_:_:)` (also with `Float`) | `n` (whole number), `x` (number, no unit) | `Derivative<T>` (numbers, no unit) |
| `hermiteHeAll(_:count:)` (also with `Float`) | `x` (number, no unit), `count` (whole number) | `[T]` (numbers, no unit) |
| `laguerreL(_:_:)` (also with `Float`) | `n` (whole number), `x` (number, no unit) | `Double` (numbers, no unit) |
| `laguerreLWithDerivative(_:_:)` (also with `Float`) | `n` (whole number), `x` (number, no unit) | `Derivative<T>` (numbers, no unit) |
| `laguerreLAll(_:count:)` (also with `Float`) | `x` (number, no unit), `count` (whole number) | `[T]` (numbers, no unit) |
| `genLaguerreL(_:_:_:)` (also with `Float`) | `n` (whole number), `alpha` (number, no unit), `x` (number, no unit) | `Double` (numbers, no unit) |
| `genLaguerreLWithDerivative(_:_:_:)` (also with `Float`) | `n` (whole number), `alpha` (number, no unit), `x` (number, no unit) | `Derivative<T>` (numbers, no unit) |
| `genLaguerreLAll(_:_:count:)` (also with `Float`) | `alpha` (number, no unit), `x` (number, no unit), `count` (whole number) | `[T]` (numbers, no unit) |
| `gegenbauerC(_:_:_:)` (also with `Float`) | `n` (whole number), `lambda` (number, no unit), `x` (number, no unit) | `Double` (numbers, no unit) |
| `gegenbauerCWithDerivative(_:_:_:)` (also with `Float`) | `n` (whole number), `lambda` (number, no unit), `x` (number, no unit) | `Derivative<T>` (numbers, no unit) |
| `gegenbauerCAll(_:_:count:)` (also with `Float`) | `lambda` (number, no unit), `x` (number, no unit), `count` (whole number) | `[T]` (numbers, no unit) |
| `jacobiP(_:_:_:_:)` (also with `Float`) | `n` (whole number), `alpha` (number, no unit), `beta` (number, no unit), `x` (number, no unit) | `Double` (numbers, no unit) |
| `jacobiPWithDerivative(_:_:_:_:)` (also with `Float`) | `n` (whole number), `alpha` (number, no unit), `beta` (number, no unit), `x` (number, no unit) | `Derivative<T>` (numbers, no unit) |
| `jacobiPAll(_:_:_:count:)` (also with `Float`) | `alpha` (number, no unit), `beta` (number, no unit), `x` (number, no unit), `count` (whole number) | `[T]` (numbers, no unit) |
| `familyCheck(_:_:_:)` (also with `Float`) | `family` (`Family`), `a` (number, no unit), `b` (number, no unit) | nothing (it throws on a fault) |
| `familySupport(_:_:_:)` (also with `Float`) | `family` (`Family`), `a` (number, no unit), `b` (number, no unit) | `Support<T>` (numbers, no unit) |
| `familyIsSymmetric(_:_:_:)` (also with `Float`) | `family` (`Family`), `a` (number, no unit), `b` (number, no unit) | `Bool` (numbers, no unit) |
| `recurrenceCoefficients(_:_:_:_:)` (also with `Float`) | `family` (`Family`), `a` (number, no unit), `b` (number, no unit), `k` (whole number) | `RecurrencePair<T>` (numbers, no unit) |
| `recurrenceTable(_:_:_:count:)` (also with `Float`) | `family` (`Family`), `a` (number, no unit), `b` (number, no unit), `count` (whole number) | `MonicPairs<T>` (numbers, no unit) |
| `chebyshevSeries(_:_:)` (also with `Float`) | `coeffs` (list of numbers, no unit), `x` (number, no unit) | `Double` (numbers, no unit) |
| `legendreSeries(_:_:)` (also with `Float`) | `coeffs` (list of numbers, no unit), `x` (number, no unit) | `Double` (numbers, no unit) |
| `gaussLegendre(_:)` (`F32` form: `Float`) | `n` (whole number) | `Rule<T>` (numbers, no unit) |
| `gaussLegendreF32(_:)` (`F32` form: `Float`) | `n` (whole number) | `Rule<Float>` (numbers, no unit) |
| `gaussChebyshevT(_:)` (`F32` form: `Float`) | `n` (whole number) | `Rule<T>` (numbers, no unit) |
| `gaussChebyshevTF32(_:)` (`F32` form: `Float`) | `n` (whole number) | `Rule<Float>` (numbers, no unit) |
| `gaussChebyshevU(_:)` (`F32` form: `Float`) | `n` (whole number) | `Rule<T>` (numbers, no unit) |
| `gaussChebyshevUF32(_:)` (`F32` form: `Float`) | `n` (whole number) | `Rule<Float>` (numbers, no unit) |
| `gaussLobattoLegendre(_:)` (`F32` form: `Float`) | `n` (whole number) | `Rule<T>` (numbers, no unit) |
| `gaussLobattoLegendreF32(_:)` (`F32` form: `Float`) | `n` (whole number) | `Rule<Float>` (numbers, no unit) |
| `gaussRadauLegendre(_:)` (`F32` form: `Float`) | `n` (whole number) | `Rule<T>` (numbers, no unit) |
| `gaussRadauLegendreF32(_:)` (`F32` form: `Float`) | `n` (whole number) | `Rule<Float>` (numbers, no unit) |
| `gaussHermite(_:)` (`F32` form: `Float`) | `n` (whole number) | `Rule<T>` (numbers, no unit) |
| `gaussHermiteF32(_:)` (`F32` form: `Float`) | `n` (whole number) | `Rule<Float>` (numbers, no unit) |
| `gaussHermiteE(_:)` (`F32` form: `Float`) | `n` (whole number) | `Rule<T>` (numbers, no unit) |
| `gaussHermiteEF32(_:)` (`F32` form: `Float`) | `n` (whole number) | `Rule<Float>` (numbers, no unit) |
| `gaussLaguerre(_:)` (`F32` form: `Float`) | `n` (whole number) | `Rule<T>` (numbers, no unit) |
| `gaussLaguerreF32(_:)` (`F32` form: `Float`) | `n` (whole number) | `Rule<Float>` (numbers, no unit) |
| `gaussGenLaguerre(_:_:)` (also with `Float`) | `alpha` (number, no unit), `n` (whole number) | `Rule<T>` (numbers, no unit) |
| `gaussGegenbauer(_:_:)` (also with `Float`) | `lambda` (number, no unit), `n` (whole number) | `Rule<T>` (numbers, no unit) |
| `gaussJacobi(_:_:_:)` (also with `Float`) | `alpha` (number, no unit), `beta` (number, no unit), `n` (whole number) | `Rule<T>` (numbers, no unit) |
| `gaussFromRecurrence(_:_:)` (also with `Float`) | `alpha` (list of numbers, no unit), `beta` (list of numbers, no unit) | `Rule<T>` (numbers, no unit) |
| `stieltjes(_:_:_:)` (also with `Float`) | `nodes` (list of numbers, no unit), `weights` (list of numbers, no unit), `m` (whole number) | `MonicPairs<T>` (numbers, no unit) |
| `lanczos(_:_:_:)` (also with `Float`) | `nodes` (list of numbers, no unit), `weights` (list of numbers, no unit), `m` (whole number) | `MonicPairs<T>` (numbers, no unit) |
| `assocLegendreP(_:_:_:_:)` (also with `Float`) | `l` (whole number), `m` (whole number), `x` (number, no unit), `phase` (option) | `Double` (numbers, no unit) |
| `assocLegendrePWithDtheta(_:_:_:_:)` (also with `Float`) | `l` (whole number), `m` (whole number), `theta` (number, no unit), `phase` (option) | `ThetaDerivative<T>` (numbers, no unit) |
| `assocLegendrePAll(_:_:_:count:)` (also with `Float`) | `lmax` (whole number), `x` (number, no unit), `phase` (option), `count` (whole number) | `[T]` (numbers, no unit) |
| `assocLegendrePOrthonormal(_:_:_:_:)` (also with `Float`) | `l` (whole number), `m` (whole number), `x` (number, no unit), `phase` (option) | `Double` (numbers, no unit) |
| `assocLegendrePOrthonormalWithDtheta(_:_:_:_:)` (also with `Float`) | `l` (whole number), `m` (whole number), `theta` (number, no unit), `phase` (option) | `ThetaDerivative<T>` (numbers, no unit) |
| `assocLegendrePOrthonormalAll(_:_:_:count:)` (also with `Float`) | `lmax` (whole number), `x` (number, no unit), `phase` (option), `count` (whole number) | `[T]` (numbers, no unit) |
| `assocLegendrePSchmidt(_:_:_:_:)` (also with `Float`) | `l` (whole number), `m` (whole number), `x` (number, no unit), `phase` (option) | `Double` (numbers, no unit) |
| `assocLegendrePSchmidtWithDtheta(_:_:_:_:)` (also with `Float`) | `l` (whole number), `m` (whole number), `theta` (number, no unit), `phase` (option) | `ThetaDerivative<T>` (numbers, no unit) |
| `assocLegendrePSchmidtAll(_:_:_:count:)` (also with `Float`) | `lmax` (whole number), `x` (number, no unit), `phase` (option), `count` (whole number) | `[T]` (numbers, no unit) |
| `complexSphericalHarmonic(_:_:_:_:_:)` (also with `Float`) | `l` (whole number), `m` (whole number), `theta` (number, no unit), `phi` (number, no unit), `phase` (option) | `ComplexValue<T>` (numbers, no unit) |
| `realSphericalHarmonic(_:_:_:_:_:)` (also with `Float`) | `l` (whole number), `m` (whole number), `theta` (number, no unit), `phi` (number, no unit), `phase` (option) | `Double` (numbers, no unit) |
| `zernikeRadial(_:_:_:)` (also with `Float`) | `n` (whole number), `m` (whole number), `rho` (number, no unit) | `Double` (numbers, no unit) |
| `zernikeRadialWithDerivative(_:_:_:)` (also with `Float`) | `n` (whole number), `m` (whole number), `rho` (number, no unit) | `Derivative<T>` (numbers, no unit) |
| `zernike(_:_:_:_:_:)` (also with `Float`) | `n` (whole number), `m` (whole number), `rho` (number, no unit), `theta` (number, no unit), `norm` (option) | `Double` (numbers, no unit) |
| `zernikeWithGradient(_:_:_:_:_:)` (also with `Float`) | `n` (whole number), `m` (whole number), `x` (number, no unit), `y` (number, no unit), `norm` (option) | `Gradient<T>` (numbers, no unit) |
| `zernikeWavefront(_:_:_:_:_:)` (also with `Float`) | `coeffs` (list of numbers, no unit), `order` (option), `norm` (option), `rho` (number, no unit), `theta` (number, no unit) | `Double` (numbers, no unit) |
| `zernikeWavefrontWithGradient(_:_:_:_:_:)` (also with `Float`) | `coeffs` (list of numbers, no unit), `order` (option), `norm` (option), `x` (number, no unit), `y` (number, no unit) | `Gradient<T>` (numbers, no unit) |
| `zernikeFit(_:_:_:_:_:ncoeffs:)` (also with `Float`) | `order` (option), `norm` (option), `xs` (list of numbers, no unit), `ys` (list of numbers, no unit), `values` (list of numbers, no unit), `ncoeffs` (whole number) | `[T]` (numbers, no unit) |
| `zernikeRms(_:_:_:)` (also with `Float`) | `coeffs` (list of numbers, no unit), `order` (option), `norm` (option) | `Double` (numbers, no unit) |
| `zernikeRmsTotal(_:_:_:)` (also with `Float`) | `coeffs` (list of numbers, no unit), `order` (option), `norm` (option) | `Double` (numbers, no unit) |
| `zernikeOsaToNm(_:)` (`F32` form: `Float`) | `j` (whole number) | `ZernikeIndex` (numbers, no unit) |
| `zernikeNollToNm(_:)` (`F32` form: `Float`) | `j` (whole number) | `ZernikeIndex` (numbers, no unit) |
| `zernikeNmToOsa(_:_:)` (`F32` form: `Float`) | `n` (whole number), `m` (whole number) | `Int` (numbers, no unit) |
| `zernikeNmToNoll(_:_:)` (`F32` form: `Float`) | `n` (whole number), `m` (whole number) | `Int` (numbers, no unit) |
| `chebyshevTPropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `chebyshevTPropagatePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `chebyshevTWithDerivativePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `chebyshevTWithDerivativePropagatePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `chebyshevUPropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `chebyshevUPropagatePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `chebyshevUWithDerivativePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `chebyshevUWithDerivativePropagatePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `legendrePPropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `legendrePPropagatePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `legendrePWithDerivativePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `legendrePWithDerivativePropagatePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `hermiteHPropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `hermiteHPropagatePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `hermiteHWithDerivativePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `hermiteHWithDerivativePropagatePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `hermiteHePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `hermiteHePropagatePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `hermiteHeWithDerivativePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `hermiteHeWithDerivativePropagatePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `laguerreLPropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `laguerreLPropagatePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `laguerreLWithDerivativePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `laguerreLWithDerivativePropagatePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `gegenbauerCPropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `gegenbauerCPropagatePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `gegenbauerCWithDerivativePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `gegenbauerCWithDerivativePropagatePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `genLaguerreLPropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `genLaguerreLPropagatePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `genLaguerreLWithDerivativePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `genLaguerreLWithDerivativePropagatePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `jacobiPPropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `jacobiPPropagatePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `jacobiPWithDerivativePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `jacobiPWithDerivativePropagatePropagate(_:values:stdDevs:corr:)` (also with `Float`) | `n` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `recurrenceCoefficientsPropagate(_:_:values:stdDevs:corr:)` (also with `Float`) | `family` (`Family`), `k` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `recurrenceCoefficientsPropagatePropagate(_:_:values:stdDevs:corr:)` (also with `Float`) | `family` (`Family`), `k` (whole number), `values` (list of numbers, no unit), `stdDevs` (list of numbers, no unit), `corr` (optional matrix as a list) | value, standard deviation and note (numbers, no unit) |
| `chebyshevTU(_:_:)` (also with `Float`) | `n` (whole number), `x` (`Measured` number, no unit) | value, standard deviation and note (numbers, no unit) |
| `chebyshevTWithDerivativeU(_:_:)` (also with `Float`) | `n` (whole number), `x` (`Measured` number, no unit) | value, standard deviation and note (numbers, no unit) |
| `chebyshevUU(_:_:)` (also with `Float`) | `n` (whole number), `x` (`Measured` number, no unit) | value, standard deviation and note (numbers, no unit) |
| `chebyshevUWithDerivativeU(_:_:)` (also with `Float`) | `n` (whole number), `x` (`Measured` number, no unit) | value, standard deviation and note (numbers, no unit) |
| `legendrePU(_:_:)` (also with `Float`) | `n` (whole number), `x` (`Measured` number, no unit) | value, standard deviation and note (numbers, no unit) |
| `legendrePWithDerivativeU(_:_:)` (also with `Float`) | `n` (whole number), `x` (`Measured` number, no unit) | value, standard deviation and note (numbers, no unit) |
| `hermiteHU(_:_:)` (also with `Float`) | `n` (whole number), `x` (`Measured` number, no unit) | value, standard deviation and note (numbers, no unit) |
| `hermiteHWithDerivativeU(_:_:)` (also with `Float`) | `n` (whole number), `x` (`Measured` number, no unit) | value, standard deviation and note (numbers, no unit) |
| `hermiteHeU(_:_:)` (also with `Float`) | `n` (whole number), `x` (`Measured` number, no unit) | value, standard deviation and note (numbers, no unit) |
| `hermiteHeWithDerivativeU(_:_:)` (also with `Float`) | `n` (whole number), `x` (`Measured` number, no unit) | value, standard deviation and note (numbers, no unit) |
| `laguerreLU(_:_:)` (also with `Float`) | `n` (whole number), `x` (`Measured` number, no unit) | value, standard deviation and note (numbers, no unit) |
| `laguerreLWithDerivativeU(_:_:)` (also with `Float`) | `n` (whole number), `x` (`Measured` number, no unit) | value, standard deviation and note (numbers, no unit) |
| `gegenbauerCU(_:_:_:)` (also with `Float`) | `n` (whole number), `lambda` (`Measured` number, no unit), `x` (`Measured` number, no unit) | value, standard deviation and note (numbers, no unit) |
| `gegenbauerCWithDerivativeU(_:_:_:)` (also with `Float`) | `n` (whole number), `lambda` (`Measured` number, no unit), `x` (`Measured` number, no unit) | value, standard deviation and note (numbers, no unit) |
| `genLaguerreLU(_:_:_:)` (also with `Float`) | `n` (whole number), `alpha` (`Measured` number, no unit), `x` (`Measured` number, no unit) | value, standard deviation and note (numbers, no unit) |
| `genLaguerreLWithDerivativeU(_:_:_:)` (also with `Float`) | `n` (whole number), `alpha` (`Measured` number, no unit), `x` (`Measured` number, no unit) | value, standard deviation and note (numbers, no unit) |
| `jacobiPU(_:_:_:_:)` (also with `Float`) | `n` (whole number), `alpha` (`Measured` number, no unit), `beta` (`Measured` number, no unit), `x` (`Measured` number, no unit) | value, standard deviation and note (numbers, no unit) |
| `jacobiPWithDerivativeU(_:_:_:_:)` (also with `Float`) | `n` (whole number), `alpha` (`Measured` number, no unit), `beta` (`Measured` number, no unit), `x` (`Measured` number, no unit) | value, standard deviation and note (numbers, no unit) |
| `recurrenceCoefficientsU(_:_:_:_:)` (also with `Float`) | `family` (`Family`), `k` (whole number), `a` (`Measured` number, no unit), `b` (`Measured` number, no unit) | value, standard deviation and note (numbers, no unit) |
| `version()` | none | text |
| `maxOrder()` | none | whole number, no unit |
| `statusName(_:)` | `status` (whole number) | text |
| `zernikeFitWorkLen(_:)` | `ncoeffs` (whole number) | whole number, no unit |
| `noteText(_:)` | `note` (whole number) | text |

<!-- function-table:end -->

Each section below has the words of the function page of this project and the Swift call.

<!-- function-sections:begin -->

### legendreP

**In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

Swift: `legendreP(_:_:)`.

### legendrePWithDerivative

**In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Swift: `legendrePWithDerivative(_:_:)`.

### legendrePAll

**In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

Swift: `legendrePAll(_:count:)`.

### chebyshevT

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

Swift: `chebyshevT(_:_:)`.

### chebyshevTWithDerivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Swift: `chebyshevTWithDerivative(_:_:)`.

### chebyshevTAll

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

Swift: `chebyshevTAll(_:count:)`.

### chebyshevU

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

Swift: `chebyshevU(_:_:)`.

### chebyshevUWithDerivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Swift: `chebyshevUWithDerivative(_:_:)`.

### chebyshevUAll

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

Swift: `chebyshevUAll(_:count:)`.

### hermiteH

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

Swift: `hermiteH(_:_:)`.

### hermiteHWithDerivative

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Swift: `hermiteHWithDerivative(_:_:)`.

### hermiteHAll

**In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

Swift: `hermiteHAll(_:count:)`.

### hermiteHe

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

Swift: `hermiteHe(_:_:)`.

### hermiteHeWithDerivative

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Swift: `hermiteHeWithDerivative(_:_:)`.

### hermiteHeAll

**In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

Swift: `hermiteHeAll(_:count:)`.

### laguerreL

**In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

Swift: `laguerreL(_:_:)`.

### laguerreLWithDerivative

**In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Swift: `laguerreLWithDerivative(_:_:)`.

### laguerreLAll

**In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

Swift: `laguerreLAll(_:count:)`.

### genLaguerreL

**In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

Swift: `genLaguerreL(_:_:_:)`.

### genLaguerreLWithDerivative

**In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Swift: `genLaguerreLWithDerivative(_:_:_:)`.

### genLaguerreLAll

**In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

Swift: `genLaguerreLAll(_:_:count:)`.

### gegenbauerC

**In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

Swift: `gegenbauerC(_:_:_:)`.

### gegenbauerCWithDerivative

**In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Swift: `gegenbauerCWithDerivative(_:_:_:)`.

### gegenbauerCAll

**In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

Swift: `gegenbauerCAll(_:_:count:)`.

### jacobiP

**In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

Swift: `jacobiP(_:_:_:_:)`.

### jacobiPWithDerivative

**In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Swift: `jacobiPWithDerivative(_:_:_:_:)`.

### jacobiPAll

**In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

Swift: `jacobiPAll(_:_:_:count:)`.

### recurrenceCoefficients

**In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

Swift: `recurrenceCoefficients(_:_:_:_:)`.

### recurrenceTable

**In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

Swift: `recurrenceTable(_:_:_:count:)`.

### gaussLegendre

**In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

Swift: `gaussLegendre(_:)`.

### gaussChebyshevT

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

Swift: `gaussChebyshevT(_:)`.

### gaussChebyshevU

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

Swift: `gaussChebyshevU(_:)`.

### gaussLobattoLegendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

Swift: `gaussLobattoLegendre(_:)`.

### gaussRadauLegendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

Swift: `gaussRadauLegendre(_:)`.

### gaussHermite

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

Swift: `gaussHermite(_:)`.

### gaussHermiteE

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

Swift: `gaussHermiteE(_:)`.

### gaussLaguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

Swift: `gaussLaguerre(_:)`.

### gaussGenLaguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

Swift: `gaussGenLaguerre(_:_:)`.

### gaussGegenbauer

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

Swift: `gaussGegenbauer(_:_:)`.

### gaussJacobi

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

Swift: `gaussJacobi(_:_:_:)`.

### gaussFromRecurrence

**In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

Swift: `gaussFromRecurrence(_:_:)`.

### chebyshevSeries

**In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

Swift: `chebyshevSeries(_:_:)`.

### legendreSeries

**In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

Swift: `legendreSeries(_:_:)`.

### stieltjes

**In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

Swift: `stieltjes(_:_:_:)`.

### lanczos

**In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

Swift: `lanczos(_:_:_:)`.

### familyCheck

**In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

Swift: `familyCheck(_:_:_:)`.

### familySupport

**In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

Swift: `familySupport(_:_:_:)`.

### familyIsSymmetric

**In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

Swift: `familyIsSymmetric(_:_:_:)`.

### chebyshevTU

**In plain words:** Tells you the value of `chebyshev_t` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

Swift: `chebyshevTU(_:_:)`.

### chebyshevTPropagate

**In plain words:** Tells you the value of `chebyshev_t` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

Swift: `chebyshevTPropagate(_:values:stdDevs:corr:)`.

### chebyshevTWithDerivativeU

**In plain words:** Tells you the value and the slope of `chebyshev_t_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

Swift: `chebyshevTWithDerivativeU(_:_:)`.

### chebyshevTWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `chebyshev_t_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

Swift: `chebyshevTWithDerivativePropagate(_:values:stdDevs:corr:)`.

### chebyshevUWithDerivativeU

**In plain words:** Tells you the value and the slope of `chebyshev_u_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

Swift: `chebyshevUWithDerivativeU(_:_:)`.

### chebyshevUWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `chebyshev_u_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

Swift: `chebyshevUWithDerivativePropagate(_:values:stdDevs:corr:)`.

### gegenbauerCU

**In plain words:** Tells you the value of `gegenbauer_c` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

Swift: `gegenbauerCU(_:_:_:)`.

### gegenbauerCPropagate

**In plain words:** Tells you the value of `gegenbauer_c` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

Swift: `gegenbauerCPropagate(_:values:stdDevs:corr:)`.

### gegenbauerCWithDerivativeU

**In plain words:** Tells you the value and the slope of `gegenbauer_c_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

Swift: `gegenbauerCWithDerivativeU(_:_:_:)`.

### gegenbauerCWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `gegenbauer_c_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

Swift: `gegenbauerCWithDerivativePropagate(_:values:stdDevs:corr:)`.

### hermiteHU

**In plain words:** Tells you the value of `hermite_h` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

Swift: `hermiteHU(_:_:)`.

### hermiteHPropagate

**In plain words:** Tells you the value of `hermite_h` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

Swift: `hermiteHPropagate(_:values:stdDevs:corr:)`.

### hermiteHWithDerivativeU

**In plain words:** Tells you the value and the slope of `hermite_h_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

Swift: `hermiteHWithDerivativeU(_:_:)`.

### hermiteHWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `hermite_h_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

Swift: `hermiteHWithDerivativePropagate(_:values:stdDevs:corr:)`.

### hermiteHeU

**In plain words:** Tells you the value of `hermite_he` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

Swift: `hermiteHeU(_:_:)`.

### hermiteHePropagate

**In plain words:** Tells you the value of `hermite_he` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

Swift: `hermiteHePropagate(_:values:stdDevs:corr:)`.

### hermiteHeWithDerivativeU

**In plain words:** Tells you the value and the slope of `hermite_he_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

Swift: `hermiteHeWithDerivativeU(_:_:)`.

### hermiteHeWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `hermite_he_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

Swift: `hermiteHeWithDerivativePropagate(_:values:stdDevs:corr:)`.

### jacobiPU

**In plain words:** Tells you the value of `jacobi_p` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

Swift: `jacobiPU(_:_:_:_:)`.

### jacobiPPropagate

**In plain words:** Tells you the value of `jacobi_p` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

Swift: `jacobiPPropagate(_:values:stdDevs:corr:)`.

### recurrenceCoefficientsU

**In plain words:** Tells you the two recurrence numbers `alpha_k` and `beta_k` of `recurrence_coefficients` for family parameters with an uncertainty, together with the uncertainty of each result. Use it when a parameter of the family is a measured number.

Swift: `recurrenceCoefficientsU(_:_:_:_:)`.

### recurrenceCoefficientsPropagate

**In plain words:** Tells you `alpha_k` and `beta_k` with their uncertainty and the full gradient. Use it when the two family parameters are correlated or when you need the partial derivatives.

Swift: `recurrenceCoefficientsPropagate(_:_:values:stdDevs:corr:)`.

### jacobiPWithDerivativeU

**In plain words:** Tells you the value and the slope of `jacobi_p_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

Swift: `jacobiPWithDerivativeU(_:_:_:_:)`.

### jacobiPWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `jacobi_p_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

Swift: `jacobiPWithDerivativePropagate(_:values:stdDevs:corr:)`.

### laguerreLU

**In plain words:** Tells you the value of `laguerre_l` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

Swift: `laguerreLU(_:_:)`.

### laguerreLPropagate

**In plain words:** Tells you the value of `laguerre_l` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

Swift: `laguerreLPropagate(_:values:stdDevs:corr:)`.

### laguerreLWithDerivativeU

**In plain words:** Tells you the value and the slope of `laguerre_l_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

Swift: `laguerreLWithDerivativeU(_:_:)`.

### laguerreLWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `laguerre_l_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

Swift: `laguerreLWithDerivativePropagate(_:values:stdDevs:corr:)`.

### genLaguerreLU

**In plain words:** Tells you the value of `gen_laguerre_l` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

Swift: `genLaguerreLU(_:_:_:)`.

### genLaguerreLPropagate

**In plain words:** Tells you the value of `gen_laguerre_l` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

Swift: `genLaguerreLPropagate(_:values:stdDevs:corr:)`.

### genLaguerreLWithDerivativeU

**In plain words:** Tells you the value and the slope of `gen_laguerre_l_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

Swift: `genLaguerreLWithDerivativeU(_:_:_:)`.

### genLaguerreLWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `gen_laguerre_l_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

Swift: `genLaguerreLWithDerivativePropagate(_:values:stdDevs:corr:)`.

### legendrePU

**In plain words:** Tells you the value of `legendre_p` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

Swift: `legendrePU(_:_:)`.

### legendrePPropagate

**In plain words:** Tells you the value of `legendre_p` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

Swift: `legendrePPropagate(_:values:stdDevs:corr:)`.

### legendrePWithDerivativeU

**In plain words:** Tells you the value and the slope of `legendre_p_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

Swift: `legendrePWithDerivativeU(_:_:)`.

### legendrePWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `legendre_p_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

Swift: `legendrePWithDerivativePropagate(_:values:stdDevs:corr:)`.

<!-- function-sections:end -->

## Release notes

This is the first release of the Swift package. It is for Swift 6 on Linux.
The parts for iPhone and Mac are not in this release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
