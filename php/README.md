# ricemath-orthopoly for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-orthopoly/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orthopoly/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orthopoly/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orthopoly/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orthopoly/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orthopoly/blob/main/cobol/README.md)

The PHP package gives you the orthogonal polynomials, the Gauss rules, the spherical harmonics and the Zernike polynomials of the ricemath-orthopoly library. It calls the C library with the FFI extension of PHP. Each function is a static method of the class `RiceMath\Orthopoly\Orthopoly`. The package needs PHP 8.2 or later and `ext-ffi`. It has no other package.

## Install

The package is not on a package index. Build it from the source folder:

1. Copy the `php/` folder of this repository into your project.
2. Build the C library with cargo, in a copy of this repository:

```sh
cargo build --release -p ricemath-orthopoly-capi
```

3. Tell the package where the library is. Use one of these ways. The package tries them in this order:
   - Set the environment variable `RICEMATH_ORTHOPOLY_LIB` to the full path of the library file.
   - Put the library file in `php/lib/`.
   - Put the library file where the system finds it, for example in a folder of `LD_LIBRARY_PATH`.

   The file is `libricemath_orthopoly_capi.so` on Linux, `libricemath_orthopoly_capi.dylib` on macOS and `ricemath_orthopoly_capi.dll` on Windows.
4. Use a Composer path repository. In the `composer.json` of your project:

```json
{
    "repositories": [{ "type": "path", "url": "php" }],
    "require": { "ricemath/orthopoly": "*" }
}
```

5. Run `composer update ricemath/orthopoly`. Without Composer, use `require 'php/src/autoload.php';`.

The FFI extension must be on. In the command line it is on when `ffi.enable` is `true` or `preload`. For a web server (PHP-FPM or Apache) the default is `ffi.enable=preload`: the extension then loads only from a preloaded file. Use one of these ways:

- Set `ffi.enable=1` in `php.ini` for a program that you trust. For the command line, use `php -d ffi.enable=1 program.php`.
- Keep `ffi.enable=preload` for the web server. Set `opcache.preload` to a file that loads the package, for example a file with `require '/path/to/php/src/autoload.php';`. A file that is preloaded can use the FFI extension, and a request cannot make new FFI declarations.

The package runs on PHP 8.2 to 8.5 with `error_reporting(E_ALL)` and writes no message.

## Example

Save this as `example.php` in a project that has the package from Composer:

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Orthopoly\Measured;
use RiceMath\Orthopoly\Orthopoly;
use RiceMath\Orthopoly\OrthopolyException;

// A value of the Legendre polynomial of order 2 at 0.5.
echo Orthopoly::legendreP(2, 0.5), "\n";

// A value with a standard deviation, and its note.
$r = Orthopoly::legendrePU(3, new Measured(0.3, 0.01));
echo $r->value, ' ', $r->stdDev, ' ', $r->noteKind(), "\n";

// A call that the library rejects.
try {
    Orthopoly::legendreP(Orthopoly::maxOrder() + 1, 0.5);
} catch (OrthopolyException $e) {
    echo $e->kind->name, ' ', $e->field, ' ', $e->limit, "\n";
}
```

Run it:

```sh
RICEMATH_ORTHOPOLY_LIB=/absolute/path/libricemath_orthopoly_capi.so php -d ffi.enable=1 example.php
```

Output:

```text
-0.125
-0.3825 0.00825 0
OrderTooLarge n 1048576
```

## Errors

A rejected call throws `OrthopolyException`. No status number is returned. The exception has these fields:

- `kind`: an `ErrorKind` (for example `InvalidInput`, `OrderTooLarge`, `LengthMismatch`, `EmptySlice`, `NoConvergence`, `UnknownFamily`, `BadStdDev`, `BadCorrelation`, `Unavailable`). `ErrorKind::LibraryNotFound` means that the C library did not load. Its message names each place that was tried.
- `field`: the name of the input that the library rejected.
- `reason`: a short text from the library.
- `value` and `limit`: the numbers of the C error detail, for example the order that was given and the largest order.

A count that is below 0 is rejected with the kind `InvalidInput` before the C library is called. Arrays that must have the same length and do not, give the kind `LengthMismatch`.

## Inputs and results

Numbers have no unit, with one exception: an angle (`theta`, `phi`) is in radians. Counts and orders are whole numbers. Inputs that are numbers must be finite. The `family` argument is one of the constants of the class `Family`, for example `Family::JACOBI`. For `LAGUERRE`, `a` is alpha. For `GEGENBAUER`, `a` is lambda. For `JACOBI`, `a` and `b` are alpha and beta. Other families ignore both.

A method with more than one result returns a readonly object with named fields, for example `ValueDerivative` has `value` and `derivative`, `NodesWeights` has `nodes` and `weights`, and `LoHi` has `lo` and `hi`. An array is a PHP list of `float`. A method that ends in `F32` does the work in `float` (32 bits) and gives the result as a PHP `float`.

## Results with a standard deviation

A `Measured` has a `value` and a `stdDev` (default 0). A method that ends in `U` takes `Measured` inputs and returns a `MeasuredResult` with `value`, `stdDev` and `note`. A method for a function with a derivative returns a `MeasuredPair` with `value` and `derivative`, each a `MeasuredResult`.

Read the note after each call, also when the call succeeds. `noteKind()` is 0 for no note, 1 when an input is near a limit (the result is valid, but weak), and 2 when the result of that output has no valid standard deviation (the value and the standard deviation are `NAN`). `noteInput()` is the position of the input, from 1. `Orthopoly::noteText($note)` gives the text of a note. The value of a measured call has the same bits as the plain call.

A method that ends in `Propagate` takes arrays: `$value`, `$stdDev`, an optional `$corr` (a flat list of the correlation matrix by rows, or `null` for no correlation) and `$gradient` (`true` to get the gradient). It returns a `Propagated` with the lists `value`, `stdDev`, `note` and `gradient`.

```php
$plain = Orthopoly::legendreP(3, 0.3);
$measured = Orthopoly::legendrePU(3, new Measured(0.3, 0.01));
echo $plain, ' ', $measured->value, ' ', $measured->stdDev, "\n";
```

<!-- functions:begin -->

## Functions

Each function is a static method of `RiceMath\Orthopoly\Orthopoly`. The name with `F32` is the form for `float`. The name that ends in `U` takes `Measured` inputs. The name that ends in `Propagate` takes arrays. The last column has the methods of each line.

| Function | Inputs, with unit | Result, with unit | PHP methods |
| --- | --- | --- | --- |
| `legendreP` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | the value (no unit) | `legendreP`, `legendrePF32`, `legendrePPropagate`, `legendrePPropagateF32`, `legendrePU`, `legendrePF32U` |
| `legendrePWithDerivative` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | a `ValueDerivative` with `value`, `derivative` (no unit) | `legendrePWithDerivative`, `legendrePWithDerivativeF32`, `legendrePWithDerivativePropagate`, `legendrePWithDerivativePropagateF32`, `legendrePWithDerivativeU`, `legendrePWithDerivativeF32U` |
| `legendrePAll` | `x`: the point (no unit); `len`: the number of values, 1 or more (no unit) | an array of numbers (no unit) | `legendrePAll`, `legendrePAllF32` |
| `chebyshevT` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | the value (no unit) | `chebyshevT`, `chebyshevTF32`, `chebyshevTPropagate`, `chebyshevTPropagateF32`, `chebyshevTU`, `chebyshevTF32U` |
| `chebyshevTWithDerivative` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | a `ValueDerivative` with `value`, `derivative` (no unit) | `chebyshevTWithDerivative`, `chebyshevTWithDerivativeF32`, `chebyshevTWithDerivativePropagate`, `chebyshevTWithDerivativePropagateF32`, `chebyshevTWithDerivativeU`, `chebyshevTWithDerivativeF32U` |
| `chebyshevTAll` | `x`: the point (no unit); `len`: the number of values, 1 or more (no unit) | an array of numbers (no unit) | `chebyshevTAll`, `chebyshevTAllF32` |
| `chebyshevU` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | the value (no unit) | `chebyshevU`, `chebyshevUF32`, `chebyshevUPropagate`, `chebyshevUPropagateF32`, `chebyshevUU`, `chebyshevUF32U` |
| `chebyshevUWithDerivative` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | a `ValueDerivative` with `value`, `derivative` (no unit) | `chebyshevUWithDerivative`, `chebyshevUWithDerivativeF32`, `chebyshevUWithDerivativePropagate`, `chebyshevUWithDerivativePropagateF32`, `chebyshevUWithDerivativeU`, `chebyshevUWithDerivativeF32U` |
| `chebyshevUAll` | `x`: the point (no unit); `len`: the number of values, 1 or more (no unit) | an array of numbers (no unit) | `chebyshevUAll`, `chebyshevUAllF32` |
| `hermiteH` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | the value (no unit) | `hermiteH`, `hermiteHF32`, `hermiteHPropagate`, `hermiteHPropagateF32`, `hermiteHU`, `hermiteHF32U` |
| `hermiteHWithDerivative` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | a `ValueDerivative` with `value`, `derivative` (no unit) | `hermiteHWithDerivative`, `hermiteHWithDerivativeF32`, `hermiteHWithDerivativePropagate`, `hermiteHWithDerivativePropagateF32`, `hermiteHWithDerivativeU`, `hermiteHWithDerivativeF32U` |
| `hermiteHAll` | `x`: the point (no unit); `len`: the number of values, 1 or more (no unit) | an array of numbers (no unit) | `hermiteHAll`, `hermiteHAllF32` |
| `hermiteHe` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | the value (no unit) | `hermiteHe`, `hermiteHeF32`, `hermiteHePropagate`, `hermiteHePropagateF32`, `hermiteHeU`, `hermiteHeF32U` |
| `hermiteHeWithDerivative` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | a `ValueDerivative` with `value`, `derivative` (no unit) | `hermiteHeWithDerivative`, `hermiteHeWithDerivativeF32`, `hermiteHeWithDerivativePropagate`, `hermiteHeWithDerivativePropagateF32`, `hermiteHeWithDerivativeU`, `hermiteHeWithDerivativeF32U` |
| `hermiteHeAll` | `x`: the point (no unit); `len`: the number of values, 1 or more (no unit) | an array of numbers (no unit) | `hermiteHeAll`, `hermiteHeAllF32` |
| `laguerreL` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | the value (no unit) | `laguerreL`, `laguerreLF32`, `laguerreLPropagate`, `laguerreLPropagateF32`, `laguerreLU`, `laguerreLF32U` |
| `laguerreLWithDerivative` | `n`: the order, 0 or more (no unit); `x`: the point (no unit) | a `ValueDerivative` with `value`, `derivative` (no unit) | `laguerreLWithDerivative`, `laguerreLWithDerivativeF32`, `laguerreLWithDerivativePropagate`, `laguerreLWithDerivativePropagateF32`, `laguerreLWithDerivativeU`, `laguerreLWithDerivativeF32U` |
| `laguerreLAll` | `x`: the point (no unit); `len`: the number of values, 1 or more (no unit) | an array of numbers (no unit) | `laguerreLAll`, `laguerreLAllF32` |
| `genLaguerreL` | `n`: the order, 0 or more (no unit); `alpha`: the parameter alpha (no unit); `x`: the point (no unit) | the value (no unit) | `genLaguerreL`, `genLaguerreLF32`, `genLaguerreLPropagate`, `genLaguerreLPropagateF32`, `genLaguerreLU`, `genLaguerreLF32U` |
| `genLaguerreLWithDerivative` | `n`: the order, 0 or more (no unit); `alpha`: the parameter alpha (no unit); `x`: the point (no unit) | a `ValueDerivative` with `value`, `derivative` (no unit) | `genLaguerreLWithDerivative`, `genLaguerreLWithDerivativeF32`, `genLaguerreLWithDerivativePropagate`, `genLaguerreLWithDerivativePropagateF32`, `genLaguerreLWithDerivativeU`, `genLaguerreLWithDerivativeF32U` |
| `genLaguerreLAll` | `alpha`: the parameter alpha (no unit); `x`: the point (no unit); `len`: the number of values, 1 or more (no unit) | an array of numbers (no unit) | `genLaguerreLAll`, `genLaguerreLAllF32` |
| `gegenbauerC` | `n`: the order, 0 or more (no unit); `lambda`: the parameter lambda (no unit); `x`: the point (no unit) | the value (no unit) | `gegenbauerC`, `gegenbauerCF32`, `gegenbauerCPropagate`, `gegenbauerCPropagateF32`, `gegenbauerCU`, `gegenbauerCF32U` |
| `gegenbauerCWithDerivative` | `n`: the order, 0 or more (no unit); `lambda`: the parameter lambda (no unit); `x`: the point (no unit) | a `ValueDerivative` with `value`, `derivative` (no unit) | `gegenbauerCWithDerivative`, `gegenbauerCWithDerivativeF32`, `gegenbauerCWithDerivativePropagate`, `gegenbauerCWithDerivativePropagateF32`, `gegenbauerCWithDerivativeU`, `gegenbauerCWithDerivativeF32U` |
| `gegenbauerCAll` | `lambda`: the parameter lambda (no unit); `x`: the point (no unit); `len`: the number of values, 1 or more (no unit) | an array of numbers (no unit) | `gegenbauerCAll`, `gegenbauerCAllF32` |
| `jacobiP` | `n`: the order, 0 or more (no unit); `alpha`: the parameter alpha (no unit); `beta`: the parameter beta (no unit); `x`: the point (no unit) | the value (no unit) | `jacobiP`, `jacobiPF32`, `jacobiPPropagate`, `jacobiPPropagateF32`, `jacobiPU`, `jacobiPF32U` |
| `jacobiPWithDerivative` | `n`: the order, 0 or more (no unit); `alpha`: the parameter alpha (no unit); `beta`: the parameter beta (no unit); `x`: the point (no unit) | a `ValueDerivative` with `value`, `derivative` (no unit) | `jacobiPWithDerivative`, `jacobiPWithDerivativeF32`, `jacobiPWithDerivativePropagate`, `jacobiPWithDerivativePropagateF32`, `jacobiPWithDerivativeU`, `jacobiPWithDerivativeF32U` |
| `jacobiPAll` | `alpha`: the parameter alpha (no unit); `beta`: the parameter beta (no unit); `x`: the point (no unit); `len`: the number of values, 1 or more (no unit) | an array of numbers (no unit) | `jacobiPAll`, `jacobiPAllF32` |
| `familyCheck` | `family`: the family code (no unit); `a`: the first family parameter (no unit); `b`: the second family parameter (no unit) | nothing | `familyCheck`, `familyCheckF32` |
| `familySupport` | `family`: the family code (no unit); `a`: the first family parameter (no unit); `b`: the second family parameter (no unit) | a `LoHi` with `lo`, `hi` (no unit) | `familySupport`, `familySupportF32` |
| `familyIsSymmetric` | `family`: the family code (no unit); `a`: the first family parameter (no unit); `b`: the second family parameter (no unit) | the value (no unit) | `familyIsSymmetric`, `familyIsSymmetricF32` |
| `recurrenceCoefficients` | `family`: the family code (no unit); `a`: the first family parameter (no unit); `b`: the second family parameter (no unit); `k`: the k (no unit) | a `AlphaBeta` with `alpha`, `beta` (no unit) | `recurrenceCoefficients`, `recurrenceCoefficientsF32`, `recurrenceCoefficientsPropagate`, `recurrenceCoefficientsPropagateF32`, `recurrenceCoefficientsU`, `recurrenceCoefficientsF32U` |
| `recurrenceTable` | `family`: the family code (no unit); `a`: the first family parameter (no unit); `b`: the second family parameter (no unit); `len`: the number of values, 1 or more (no unit) | a `AlphaBeta` with `alpha`, `beta` (no unit) | `recurrenceTable`, `recurrenceTableF32` |
| `chebyshevSeries` | `coeffs`: the coeffs (no unit); `x`: the point (no unit) | the value (no unit) | `chebyshevSeries`, `chebyshevSeriesF32` |
| `legendreSeries` | `coeffs`: the coeffs (no unit); `x`: the point (no unit) | the value (no unit) | `legendreSeries`, `legendreSeriesF32` |
| `gaussLegendre` | `n`: the order, 0 or more (no unit) | a `NodesWeights` with `nodes`, `weights` (no unit) | `gaussLegendre`, `gaussLegendreF32` |
| `gaussChebyshevT` | `n`: the order, 0 or more (no unit) | a `NodesWeights` with `nodes`, `weights` (no unit) | `gaussChebyshevT`, `gaussChebyshevTF32` |
| `gaussChebyshevU` | `n`: the order, 0 or more (no unit) | a `NodesWeights` with `nodes`, `weights` (no unit) | `gaussChebyshevU`, `gaussChebyshevUF32` |
| `gaussLobattoLegendre` | `n`: the order, 0 or more (no unit) | a `NodesWeights` with `nodes`, `weights` (no unit) | `gaussLobattoLegendre`, `gaussLobattoLegendreF32` |
| `gaussRadauLegendre` | `n`: the order, 0 or more (no unit) | a `NodesWeights` with `nodes`, `weights` (no unit) | `gaussRadauLegendre`, `gaussRadauLegendreF32` |
| `gaussHermite` | `n`: the order, 0 or more (no unit) | a `NodesWeights` with `nodes`, `weights` (no unit) | `gaussHermite`, `gaussHermiteF32` |
| `gaussHermiteE` | `n`: the order, 0 or more (no unit) | a `NodesWeights` with `nodes`, `weights` (no unit) | `gaussHermiteE`, `gaussHermiteEF32` |
| `gaussLaguerre` | `n`: the order, 0 or more (no unit) | a `NodesWeights` with `nodes`, `weights` (no unit) | `gaussLaguerre`, `gaussLaguerreF32` |
| `gaussGenLaguerre` | `alpha`: the parameter alpha (no unit); `n`: the order, 0 or more (no unit) | a `NodesWeights` with `nodes`, `weights` (no unit) | `gaussGenLaguerre`, `gaussGenLaguerreF32` |
| `gaussGegenbauer` | `lambda`: the parameter lambda (no unit); `n`: the order, 0 or more (no unit) | a `NodesWeights` with `nodes`, `weights` (no unit) | `gaussGegenbauer`, `gaussGegenbauerF32` |
| `gaussJacobi` | `alpha`: the parameter alpha (no unit); `beta`: the parameter beta (no unit); `n`: the order, 0 or more (no unit) | a `NodesWeights` with `nodes`, `weights` (no unit) | `gaussJacobi`, `gaussJacobiF32` |
| `gaussFromRecurrence` | `alpha`: the parameter alpha (no unit); `beta`: the parameter beta (no unit) | a `NodesWeights` with `nodes`, `weights` (no unit) | `gaussFromRecurrence`, `gaussFromRecurrenceF32` |
| `stieltjes` | `nodes`: the nodes (no unit); `weights`: the weights (no unit); `m`: the m (no unit) | a `AlphaBeta` with `alpha`, `beta` (no unit) | `stieltjes`, `stieltjesF32` |
| `lanczos` | `nodes`: the nodes (no unit); `weights`: the weights (no unit); `m`: the m (no unit) | a `AlphaBeta` with `alpha`, `beta` (no unit) | `lanczos`, `lanczosF32` |
| `assocLegendreP` | `l`: the l (no unit); `m`: the m (no unit); `x`: the point (no unit); `phase`: the phase (no unit) | the value (no unit) | `assocLegendreP`, `assocLegendrePF32` |
| `assocLegendrePWithDtheta` | `l`: the l (no unit); `m`: the m (no unit); `theta`: the angle (radian); `phase`: the phase (no unit) | a `ValueDtheta` with `value`, `dtheta` (no unit) | `assocLegendrePWithDtheta`, `assocLegendrePWithDthetaF32` |
| `assocLegendrePAll` | `lmax`: the lmax (no unit); `x`: the point (no unit); `phase`: the phase (no unit) | an array of numbers (no unit) | `assocLegendrePAll`, `assocLegendrePAllF32` |
| `assocLegendrePOrthonormal` | `l`: the l (no unit); `m`: the m (no unit); `x`: the point (no unit); `phase`: the phase (no unit) | the value (no unit) | `assocLegendrePOrthonormal`, `assocLegendrePOrthonormalF32` |
| `assocLegendrePOrthonormalWithDtheta` | `l`: the l (no unit); `m`: the m (no unit); `theta`: the angle (radian); `phase`: the phase (no unit) | a `ValueDtheta` with `value`, `dtheta` (no unit) | `assocLegendrePOrthonormalWithDtheta`, `assocLegendrePOrthonormalWithDthetaF32` |
| `assocLegendrePOrthonormalAll` | `lmax`: the lmax (no unit); `x`: the point (no unit); `phase`: the phase (no unit) | an array of numbers (no unit) | `assocLegendrePOrthonormalAll`, `assocLegendrePOrthonormalAllF32` |
| `assocLegendrePSchmidt` | `l`: the l (no unit); `m`: the m (no unit); `x`: the point (no unit); `phase`: the phase (no unit) | the value (no unit) | `assocLegendrePSchmidt`, `assocLegendrePSchmidtF32` |
| `assocLegendrePSchmidtWithDtheta` | `l`: the l (no unit); `m`: the m (no unit); `theta`: the angle (radian); `phase`: the phase (no unit) | a `ValueDtheta` with `value`, `dtheta` (no unit) | `assocLegendrePSchmidtWithDtheta`, `assocLegendrePSchmidtWithDthetaF32` |
| `assocLegendrePSchmidtAll` | `lmax`: the lmax (no unit); `x`: the point (no unit); `phase`: the phase (no unit) | an array of numbers (no unit) | `assocLegendrePSchmidtAll`, `assocLegendrePSchmidtAllF32` |
| `complexSphericalHarmonic` | `l`: the l (no unit); `m`: the m (no unit); `theta`: the angle (radian); `phi`: the angle (radian); `phase`: the phase (no unit) | a `ReIm` with `re`, `im` (no unit) | `complexSphericalHarmonic`, `complexSphericalHarmonicF32` |
| `realSphericalHarmonic` | `l`: the l (no unit); `m`: the m (no unit); `theta`: the angle (radian); `phi`: the angle (radian); `phase`: the phase (no unit) | the value (no unit) | `realSphericalHarmonic`, `realSphericalHarmonicF32` |
| `zernikeRadial` | `n`: the order, 0 or more (no unit); `m`: the m (no unit); `rho`: the radius, 0 to 1 (no unit) | the value (no unit) | `zernikeRadial`, `zernikeRadialF32` |
| `zernikeRadialWithDerivative` | `n`: the order, 0 or more (no unit); `m`: the m (no unit); `rho`: the radius, 0 to 1 (no unit) | a `ValueDerivative` with `value`, `derivative` (no unit) | `zernikeRadialWithDerivative`, `zernikeRadialWithDerivativeF32` |
| `zernike` | `n`: the order, 0 or more (no unit); `m`: the m (no unit); `rho`: the radius, 0 to 1 (no unit); `theta`: the angle (radian); `norm`: the norm (no unit) | the value (no unit) | `zernike`, `zernikeF32` |
| `zernikeWithGradient` | `n`: the order, 0 or more (no unit); `m`: the m (no unit); `x`: the point (no unit); `y`: the y (no unit); `norm`: the norm (no unit) | a `ValueDxDy` with `value`, `dx`, `dy` (no unit) | `zernikeWithGradient`, `zernikeWithGradientF32` |
| `zernikeWavefront` | `coeffs`: the coeffs (no unit); `order`: the order (no unit); `norm`: the norm (no unit); `rho`: the radius, 0 to 1 (no unit); `theta`: the angle (radian) | the value (no unit) | `zernikeWavefront`, `zernikeWavefrontF32` |
| `zernikeWavefrontWithGradient` | `coeffs`: the coeffs (no unit); `order`: the order (no unit); `norm`: the norm (no unit); `x`: the point (no unit); `y`: the y (no unit) | a `ValueDxDy` with `value`, `dx`, `dy` (no unit) | `zernikeWavefrontWithGradient`, `zernikeWavefrontWithGradientF32` |
| `zernikeFit` | `order`: the order (no unit); `norm`: the norm (no unit); `xs`: the xs (no unit); `ys`: the ys (no unit); `values`: the values (no unit); `ncoeffs`: the ncoeffs (no unit) | an array of numbers (no unit) | `zernikeFit`, `zernikeFitF32` |
| `zernikeRms` | `coeffs`: the coeffs (no unit); `order`: the order (no unit); `norm`: the norm (no unit) | the value (no unit) | `zernikeRms`, `zernikeRmsF32` |
| `zernikeRmsTotal` | `coeffs`: the coeffs (no unit); `order`: the order (no unit); `norm`: the norm (no unit) | the value (no unit) | `zernikeRmsTotal`, `zernikeRmsTotalF32` |
| `zernikeFitWorkLen` | `ncoeffs`: the ncoeffs (no unit) | a whole number (no unit) | `zernikeFitWorkLen` |
| `zernikeOsaToNm` | `j`: the j (no unit) | a `NM` with `n`, `m` (no unit) | `zernikeOsaToNm` |
| `zernikeNollToNm` | `j`: the j (no unit) | a `NM` with `n`, `m` (no unit) | `zernikeNollToNm` |
| `zernikeNmToOsa` | `n`: the order, 0 or more (no unit); `m`: the m (no unit) | the value (no unit) | `zernikeNmToOsa` |
| `zernikeNmToNoll` | `n`: the order, 0 or more (no unit); `m`: the m (no unit) | the value (no unit) | `zernikeNmToNoll` |
| `statusName` | `status`: the status (no unit) | a text | `statusName` |
| `version` | none | a text | `version` |
| `maxOrder` | none | a whole number (no unit) | `maxOrder` |
| `noteText` | `note`: the note (no unit) | a text | `noteText` |

### legendreP

**In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

`public static function legendreP(int $n, float $x): float`

**Result:** the value (no unit)

### legendrePWithDerivative

**In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`public static function legendrePWithDerivative(int $n, float $x): ValueDerivative`

**Result:** a `ValueDerivative` with `value`, `derivative` (no unit)

### legendrePAll

**In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`public static function legendrePAll(float $x, int $len): array`

**Result:** an array of numbers (no unit)

### chebyshevT

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

`public static function chebyshevT(int $n, float $x): float`

**Result:** the value (no unit)

### chebyshevTWithDerivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`public static function chebyshevTWithDerivative(int $n, float $x): ValueDerivative`

**Result:** a `ValueDerivative` with `value`, `derivative` (no unit)

### chebyshevTAll

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`public static function chebyshevTAll(float $x, int $len): array`

**Result:** an array of numbers (no unit)

### chebyshevU

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

`public static function chebyshevU(int $n, float $x): float`

**Result:** the value (no unit)

### chebyshevUWithDerivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`public static function chebyshevUWithDerivative(int $n, float $x): ValueDerivative`

**Result:** a `ValueDerivative` with `value`, `derivative` (no unit)

### chebyshevUAll

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`public static function chebyshevUAll(float $x, int $len): array`

**Result:** an array of numbers (no unit)

### hermiteH

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

`public static function hermiteH(int $n, float $x): float`

**Result:** the value (no unit)

### hermiteHWithDerivative

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`public static function hermiteHWithDerivative(int $n, float $x): ValueDerivative`

**Result:** a `ValueDerivative` with `value`, `derivative` (no unit)

### hermiteHAll

**In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`public static function hermiteHAll(float $x, int $len): array`

**Result:** an array of numbers (no unit)

### hermiteHe

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

`public static function hermiteHe(int $n, float $x): float`

**Result:** the value (no unit)

### hermiteHeWithDerivative

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`public static function hermiteHeWithDerivative(int $n, float $x): ValueDerivative`

**Result:** a `ValueDerivative` with `value`, `derivative` (no unit)

### hermiteHeAll

**In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`public static function hermiteHeAll(float $x, int $len): array`

**Result:** an array of numbers (no unit)

### laguerreL

**In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

`public static function laguerreL(int $n, float $x): float`

**Result:** the value (no unit)

### laguerreLWithDerivative

**In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`public static function laguerreLWithDerivative(int $n, float $x): ValueDerivative`

**Result:** a `ValueDerivative` with `value`, `derivative` (no unit)

### laguerreLAll

**In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`public static function laguerreLAll(float $x, int $len): array`

**Result:** an array of numbers (no unit)

### genLaguerreL

**In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

`public static function genLaguerreL(int $n, float $alpha, float $x): float`

**Result:** the value (no unit)

### genLaguerreLWithDerivative

**In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`public static function genLaguerreLWithDerivative(int $n, float $alpha, float $x): ValueDerivative`

**Result:** a `ValueDerivative` with `value`, `derivative` (no unit)

### genLaguerreLAll

**In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`public static function genLaguerreLAll(float $alpha, float $x, int $len): array`

**Result:** an array of numbers (no unit)

### gegenbauerC

**In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

`public static function gegenbauerC(int $n, float $lambda, float $x): float`

**Result:** the value (no unit)

### gegenbauerCWithDerivative

**In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`public static function gegenbauerCWithDerivative(int $n, float $lambda, float $x): ValueDerivative`

**Result:** a `ValueDerivative` with `value`, `derivative` (no unit)

### gegenbauerCAll

**In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`public static function gegenbauerCAll(float $lambda, float $x, int $len): array`

**Result:** an array of numbers (no unit)

### jacobiP

**In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

`public static function jacobiP(int $n, float $alpha, float $beta, float $x): float`

**Result:** the value (no unit)

### jacobiPWithDerivative

**In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

`public static function jacobiPWithDerivative(int $n, float $alpha, float $beta, float $x): ValueDerivative`

**Result:** a `ValueDerivative` with `value`, `derivative` (no unit)

### jacobiPAll

**In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

`public static function jacobiPAll(float $alpha, float $beta, float $x, int $len): array`

**Result:** an array of numbers (no unit)

### recurrenceCoefficients

**In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

`public static function recurrenceCoefficients(int $family, float $a, float $b, int $k): AlphaBeta`

**Result:** a `AlphaBeta` with `alpha`, `beta` (no unit)

### recurrenceTable

**In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

`public static function recurrenceTable(int $family, float $a, float $b, int $len): AlphaBeta`

**Result:** a `AlphaBeta` with `alpha`, `beta` (no unit)

### gaussLegendre

**In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

`public static function gaussLegendre(int $n): NodesWeights`

**Result:** a `NodesWeights` with `nodes`, `weights` (no unit)

### gaussChebyshevT

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

`public static function gaussChebyshevT(int $n): NodesWeights`

**Result:** a `NodesWeights` with `nodes`, `weights` (no unit)

### gaussChebyshevU

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

`public static function gaussChebyshevU(int $n): NodesWeights`

**Result:** a `NodesWeights` with `nodes`, `weights` (no unit)

### gaussLobattoLegendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

`public static function gaussLobattoLegendre(int $n): NodesWeights`

**Result:** a `NodesWeights` with `nodes`, `weights` (no unit)

### gaussRadauLegendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

`public static function gaussRadauLegendre(int $n): NodesWeights`

**Result:** a `NodesWeights` with `nodes`, `weights` (no unit)

### gaussHermite

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

`public static function gaussHermite(int $n): NodesWeights`

**Result:** a `NodesWeights` with `nodes`, `weights` (no unit)

### gaussHermiteE

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

`public static function gaussHermiteE(int $n): NodesWeights`

**Result:** a `NodesWeights` with `nodes`, `weights` (no unit)

### gaussLaguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

`public static function gaussLaguerre(int $n): NodesWeights`

**Result:** a `NodesWeights` with `nodes`, `weights` (no unit)

### gaussGenLaguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

`public static function gaussGenLaguerre(float $alpha, int $n): NodesWeights`

**Result:** a `NodesWeights` with `nodes`, `weights` (no unit)

### gaussGegenbauer

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

`public static function gaussGegenbauer(float $lambda, int $n): NodesWeights`

**Result:** a `NodesWeights` with `nodes`, `weights` (no unit)

### gaussJacobi

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

`public static function gaussJacobi(float $alpha, float $beta, int $n): NodesWeights`

**Result:** a `NodesWeights` with `nodes`, `weights` (no unit)

### gaussFromRecurrence

**In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

`public static function gaussFromRecurrence(array $alpha, array $beta): NodesWeights`

**Result:** a `NodesWeights` with `nodes`, `weights` (no unit)

### chebyshevSeries

**In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

`public static function chebyshevSeries(array $coeffs, float $x): float`

**Result:** the value (no unit)

### legendreSeries

**In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

`public static function legendreSeries(array $coeffs, float $x): float`

**Result:** the value (no unit)

### stieltjes

**In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

`public static function stieltjes(array $nodes, array $weights, int $m): AlphaBeta`

**Result:** a `AlphaBeta` with `alpha`, `beta` (no unit)

### lanczos

**In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

`public static function lanczos(array $nodes, array $weights, int $m): AlphaBeta`

**Result:** a `AlphaBeta` with `alpha`, `beta` (no unit)

### chebyshevTU

**In plain words:** Tells you the value of `chebyshev_t` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

`public static function chebyshevTU(int $n, Measured $x): MeasuredResult`

**Result:** a `MeasuredResult` with a value, a standard deviation and a note (no unit)

### chebyshevTPropagate

**In plain words:** Tells you the value of `chebyshev_t` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`public static function chebyshevTPropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated`

**Result:** a `Propagated` with the values, standard deviations, notes and gradient

### chebyshevTWithDerivativeU

**In plain words:** Tells you the value and the slope of `chebyshev_t_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

`public static function chebyshevTWithDerivativeU(int $n, Measured $x): MeasuredPair`

**Result:** a `MeasuredPair` for the value and the derivative

### chebyshevTWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `chebyshev_t_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`public static function chebyshevTWithDerivativePropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated`

**Result:** a `Propagated` with the values, standard deviations, notes and gradient

### chebyshevUWithDerivativeU

**In plain words:** Tells you the value and the slope of `chebyshev_u_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

`public static function chebyshevUWithDerivativeU(int $n, Measured $x): MeasuredPair`

**Result:** a `MeasuredPair` for the value and the derivative

### chebyshevUWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `chebyshev_u_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`public static function chebyshevUWithDerivativePropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated`

**Result:** a `Propagated` with the values, standard deviations, notes and gradient

### gegenbauerCU

**In plain words:** Tells you the value of `gegenbauer_c` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

`public static function gegenbauerCU(int $n, Measured $lambda, Measured $x): MeasuredResult`

**Result:** a `MeasuredResult` with a value, a standard deviation and a note (no unit)

### gegenbauerCPropagate

**In plain words:** Tells you the value of `gegenbauer_c` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`public static function gegenbauerCPropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated`

**Result:** a `Propagated` with the values, standard deviations, notes and gradient

### gegenbauerCWithDerivativeU

**In plain words:** Tells you the value and the slope of `gegenbauer_c_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

`public static function gegenbauerCWithDerivativeU(int $n, Measured $lambda, Measured $x): MeasuredPair`

**Result:** a `MeasuredPair` for the value and the derivative

### gegenbauerCWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `gegenbauer_c_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`public static function gegenbauerCWithDerivativePropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated`

**Result:** a `Propagated` with the values, standard deviations, notes and gradient

### hermiteHU

**In plain words:** Tells you the value of `hermite_h` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

`public static function hermiteHU(int $n, Measured $x): MeasuredResult`

**Result:** a `MeasuredResult` with a value, a standard deviation and a note (no unit)

### hermiteHPropagate

**In plain words:** Tells you the value of `hermite_h` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`public static function hermiteHPropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated`

**Result:** a `Propagated` with the values, standard deviations, notes and gradient

### hermiteHWithDerivativeU

**In plain words:** Tells you the value and the slope of `hermite_h_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

`public static function hermiteHWithDerivativeU(int $n, Measured $x): MeasuredPair`

**Result:** a `MeasuredPair` for the value and the derivative

### hermiteHWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `hermite_h_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`public static function hermiteHWithDerivativePropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated`

**Result:** a `Propagated` with the values, standard deviations, notes and gradient

### hermiteHeU

**In plain words:** Tells you the value of `hermite_he` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

`public static function hermiteHeU(int $n, Measured $x): MeasuredResult`

**Result:** a `MeasuredResult` with a value, a standard deviation and a note (no unit)

### hermiteHePropagate

**In plain words:** Tells you the value of `hermite_he` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`public static function hermiteHePropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated`

**Result:** a `Propagated` with the values, standard deviations, notes and gradient

### hermiteHeWithDerivativeU

**In plain words:** Tells you the value and the slope of `hermite_he_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

`public static function hermiteHeWithDerivativeU(int $n, Measured $x): MeasuredPair`

**Result:** a `MeasuredPair` for the value and the derivative

### hermiteHeWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `hermite_he_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`public static function hermiteHeWithDerivativePropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated`

**Result:** a `Propagated` with the values, standard deviations, notes and gradient

### jacobiPU

**In plain words:** Tells you the value of `jacobi_p` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

`public static function jacobiPU(int $n, Measured $alpha, Measured $beta, Measured $x): MeasuredResult`

**Result:** a `MeasuredResult` with a value, a standard deviation and a note (no unit)

### jacobiPPropagate

**In plain words:** Tells you the value of `jacobi_p` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`public static function jacobiPPropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated`

**Result:** a `Propagated` with the values, standard deviations, notes and gradient

### recurrenceCoefficientsU

**In plain words:** Tells you the two recurrence numbers `alpha_k` and `beta_k` of `recurrence_coefficients` for family parameters with an uncertainty, together with the uncertainty of each result. Use it when a parameter of the family is a measured number.

`public static function recurrenceCoefficientsU(int $family, int $k, Measured $a, Measured $b): MeasuredPair`

**Result:** a `MeasuredPair` for the value and the derivative

### recurrenceCoefficientsPropagate

**In plain words:** Tells you `alpha_k` and `beta_k` with their uncertainty and the full gradient. Use it when the two family parameters are correlated or when you need the partial derivatives.

`public static function recurrenceCoefficientsPropagate(int $family, int $k, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated`

**Result:** a `Propagated` with the values, standard deviations, notes and gradient

### jacobiPWithDerivativeU

**In plain words:** Tells you the value and the slope of `jacobi_p_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

`public static function jacobiPWithDerivativeU(int $n, Measured $alpha, Measured $beta, Measured $x): MeasuredPair`

**Result:** a `MeasuredPair` for the value and the derivative

### jacobiPWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `jacobi_p_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`public static function jacobiPWithDerivativePropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated`

**Result:** a `Propagated` with the values, standard deviations, notes and gradient

### laguerreLU

**In plain words:** Tells you the value of `laguerre_l` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

`public static function laguerreLU(int $n, Measured $x): MeasuredResult`

**Result:** a `MeasuredResult` with a value, a standard deviation and a note (no unit)

### laguerreLPropagate

**In plain words:** Tells you the value of `laguerre_l` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`public static function laguerreLPropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated`

**Result:** a `Propagated` with the values, standard deviations, notes and gradient

### laguerreLWithDerivativeU

**In plain words:** Tells you the value and the slope of `laguerre_l_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

`public static function laguerreLWithDerivativeU(int $n, Measured $x): MeasuredPair`

**Result:** a `MeasuredPair` for the value and the derivative

### laguerreLWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `laguerre_l_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`public static function laguerreLWithDerivativePropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated`

**Result:** a `Propagated` with the values, standard deviations, notes and gradient

### genLaguerreLU

**In plain words:** Tells you the value of `gen_laguerre_l` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

`public static function genLaguerreLU(int $n, Measured $alpha, Measured $x): MeasuredResult`

**Result:** a `MeasuredResult` with a value, a standard deviation and a note (no unit)

### genLaguerreLPropagate

**In plain words:** Tells you the value of `gen_laguerre_l` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`public static function genLaguerreLPropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated`

**Result:** a `Propagated` with the values, standard deviations, notes and gradient

### genLaguerreLWithDerivativeU

**In plain words:** Tells you the value and the slope of `gen_laguerre_l_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

`public static function genLaguerreLWithDerivativeU(int $n, Measured $alpha, Measured $x): MeasuredPair`

**Result:** a `MeasuredPair` for the value and the derivative

### genLaguerreLWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `gen_laguerre_l_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`public static function genLaguerreLWithDerivativePropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated`

**Result:** a `Propagated` with the values, standard deviations, notes and gradient

### legendrePU

**In plain words:** Tells you the value of `legendre_p` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

`public static function legendrePU(int $n, Measured $x): MeasuredResult`

**Result:** a `MeasuredResult` with a value, a standard deviation and a note (no unit)

### legendrePPropagate

**In plain words:** Tells you the value of `legendre_p` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`public static function legendrePPropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated`

**Result:** a `Propagated` with the values, standard deviations, notes and gradient

### legendrePWithDerivativeU

**In plain words:** Tells you the value and the slope of `legendre_p_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

`public static function legendrePWithDerivativeU(int $n, Measured $x): MeasuredPair`

**Result:** a `MeasuredPair` for the value and the derivative

### legendrePWithDerivativePropagate

**In plain words:** Tells you the value and the slope of `legendre_p_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

`public static function legendrePWithDerivativePropagate(int $n, array $value, array $stdDev, ?array $corr = null, bool $gradient = false): Propagated`

**Result:** a `Propagated` with the values, standard deviations, notes and gradient

Not in this language: Family::check, Family::support, Family::is_symmetric

<!-- functions:end -->

## Release notes

Version 0.1.2 adds the PHP package over the C library with FFI, for `float` (64 bits) and `F32` calculations.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
