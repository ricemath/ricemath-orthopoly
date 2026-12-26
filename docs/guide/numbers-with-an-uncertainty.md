# Numbers with an uncertainty

Use this page when your inputs are measured and you want to know how far the result can be wrong. You do not need it to use the library: every plain call works without it.

## When to use it

Use an uncertain call when each input has a measured value and a standard deviation (`std_dev`). The standard deviation says how much the measurement varies. It has the unit of the input. For a temperature it is a difference. A `std_dev` of 0 marks an exact input. If all inputs are exact, the result has `std_dev` 0.

The result has the same value, bit for bit, as the plain call. It also has a `std_dev`.

## Without uncertainty nothing changes

The plain call keeps its name, its arguments, its type and its speed. It takes no new argument. You install nothing more. Its errors and its result bits are the same as before.

## Plain and uncertain call, side by side

To change a plain call into an uncertain call, give one measured number (value and `std_dev`) for each real input, in the order of the plain call. The order `n` stays a plain number.

Rust, plain call first:

```rust
let plain = legendre_p(2, 0.5_f64)?;
let measured = legendre_p_u(2, Measured::new(0.5_f64, 0.1)?)?;
```

The `Measured` type is shared by the ricemath libraries (`ricemath_core::measured`): a measured value of another ricemath library goes into a `_u` function with no conversion, and `Measured::from_fraction` makes an exact input from a fraction.

Printed result:

```text
plain -0.1250
value -0.1250 std_dev 0.1500
```

The same call in the other languages. The plain call is the first line in each block.

Python (the inputs keep their correlation when you use the same object twice):

```python
plain = op.legendre_p(3, 0.3)
measured = op.legendre_p(3, Measured(0.3, 0.01))
```

JavaScript. The inputs count as independent here:

```js
const plain = o.f64.legendreP(3, 0.3);
const measured = o.f64.legendreP(3, { value: 0.3, stdDev: 0.01 });
```

Perl. The inputs count as independent here:

```perl
my $plain = legendre_p( 2, 0.5 );
my $r     = legendre_p( 2, { value => 0.5, std_dev => 0.1 } );
```

MATLAB and Octave. The inputs count as independent here:

```matlab
p = ricemath.orthopoly.legendre_p(3, 0.5);
m = ricemath.orthopoly.legendre_p(3, struct('value', 0.5, 'std_dev', 0.1));
```

C#. The inputs count as independent here:

```csharp
double plain = Orthopoly.LegendreP(3, 0.5);
MeasuredResult measured = Orthopoly.LegendreP(3, new Measured(0.5, 0.01));
```

Go, Java, Ada, Fortran, C, COBOL, R and Excel have the same step. See the section on measured inputs in the page of your language. Java uses `Measured`. Go uses the suffix `U`. Excel uses the suffix `_U`. C and COBOL use the suffix `_u`.

## A warning near a limit

A warning `near_limit` means that the value plus or minus 2 standard deviations leaves the range of an input, or is near a corner of the function. You get the full result and a warning that names the input. It is never a failure and it is never silent. In Rust it prints as `near_limit: x`. In Python it is `NearLimitWarning`. In JavaScript it is an entry in `warnings`. A nominal value outside the range is an error, as in the plain call.

Near a corner, the formula changes. The result then has the larger `std_dev`, so it is never too small.

## An output that is unavailable

Near a jump, the formula changes and the value moves by more than the `std_dev` can describe. Then that output is unavailable and the result gives the reason. The other outputs of the same call are normal. If a call has one output, or no output is left, you get an error. To get a number, move the input away from the jump or use the plain call.

## Correlated inputs

Most calls take the inputs as independent. If two inputs are linked, use the `_propagate` form (or the gradient of the result) with a correlation matrix. The variance of the result is the sum over i and j of g[i] g[j] u[i] u[j] r[i][j]. Here g are the partial derivatives, u the standard deviations and r the correlations. Without a matrix, r is the identity.

## A first order method

The `std_dev` of the result comes from the first derivatives. It is exact for a straight line and good when the `std_dev` is small against the size of the change in the function. When the `std_dev` is large, read it as a guide and not as an exact bound.

A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.

## Related

[Evaluate orthogonal polynomials](evaluate-orthogonal-polynomials.md), [functions](../pages/functions.md), [all guides](index.md).

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-orthopoly/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-orthopoly/blob/main/cobol/README.md)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
