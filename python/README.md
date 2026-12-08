# pyrmathorthopoly

`pyrmathorthopoly` calculates classical orthogonal polynomials and Gauss quadrature rules.
It is for engineers and scientists who use Python.
It includes the Legendre, Chebyshev, Hermite, Laguerre, Gegenbauer and Jacobi families.
It uses three-term recurrences, Golub-Welsch, Clenshaw summation, Stieltjes and Lanczos methods.

## Install

```sh
pip install pyrmathorthopoly
```

You need Python 3.11 or newer (`requires-python = ">=3.11"`).
Wheels are built for these platforms:

- Linux x86_64 (manylinux and musllinux).
- Linux aarch64 (manylinux).
- macOS x86_64 and arm64.
- Windows x64.

A wheel has no runtime dependency.
For more, read the [install guide](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/python-notes.md).

## Example

This example evaluates a Legendre polynomial and its derivative.
Then it integrates `x**2` over [-1, 1] with a 3-node Gauss-Legendre rule.

```python
import pyrmathorthopoly as op

value, derivative = op.legendre_p_with_derivative(3, 0.5)
print(f"P_3(0.5) = {value}, derivative = {derivative:.4f}")

nodes, weights = op.gauss_legendre(3)
integral = sum(w * x * x for x, w in zip(nodes, weights))
print(f"Integral of x^2 = {integral:.12f}")

try:
    op.gegenbauer_c(2, 0.0, 0.5)
except op.InvalidInputError as error:
    print(f"Invalid parameter: {error.name}")
```

Output:

```text
P_3(0.5) = -0.4375, derivative = 0.3750
Integral of x^2 = 0.666666666667
Invalid parameter: lambda
```

## What you can calculate

Each function in these groups has an `_f32` form, for example `legendre_p_f32`.

Polynomial values (also with the suffix `_with_derivative` or `_all`):

- `legendre_p`: Legendre.
- `chebyshev_t`, `chebyshev_u`: Chebyshev, first and second kind.
- `hermite_h`, `hermite_he`: Hermite, physicists' and probabilists' forms.
- `laguerre_l`, `gen_laguerre_l`: Laguerre and generalized Laguerre.
- `gegenbauer_c`: Gegenbauer (ultraspherical).
- `jacobi_p`: Jacobi.

Gauss quadrature rules (nodes in increasing order, and weights):

- `gauss_legendre`: weight 1 on [-1, 1].
- `gauss_lobatto_legendre`: includes both endpoints; `n` is at least 2.
- `gauss_radau_legendre`: includes the left endpoint -1.
- `gauss_chebyshev_t`, `gauss_chebyshev_u`: Chebyshev weights.
- `gauss_hermite`, `gauss_hermite_e`: Hermite weights on the real line.
- `gauss_laguerre`, `gauss_gen_laguerre`: Laguerre weights from 0 to infinity.
- `gauss_gegenbauer`, `gauss_jacobi`: Gegenbauer and Jacobi weights.
- `gauss_from_recurrence`: a rule from your recurrence coefficients.

Recurrence coefficients and families:

- `recurrence_coefficients`, `recurrence_table`: monic recurrence coefficients.
- `stieltjes`, `lanczos`: coefficients from a discrete measure.
- `family_check`, `family_support`, `family_is_symmetric`: facts about a `Family`.

Series:

- `chebyshev_series`, `legendre_series`: Clenshaw sums; coefficient 0 is not halved.

Batch calls write to your buffer (compiled module only):

- `eval_batch`, `eval_batch_f32`: one polynomial at many points.
- `chebyshev_series_batch`, `chebyshev_series_batch_f32`: one Chebyshev series at many points.
- `legendre_series_batch`, `legendre_series_batch_f32`: one Legendre series at many points.
- `batch_kernel`: the name of the selected kernel.

Limits:

- `max_order`: the largest supported order (`2^20`).

The [Python guide](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/python.md) gives the arguments and results.

## Errors and number types

The library errors are subclasses of `OrthopolyError`:

- `InvalidInputError`: an input is not finite or not in its range.
- `OrderTooLargeError`: an order, index or length is more than `2^20`.
- `LengthMismatchError`: paired lengths do not agree.
- `EmptySliceError`: a necessary list is empty.
- `NoConvergenceError`: an iteration or numerical result fails.
- `UnknownFamilyError`: a family code is not known.

These errors are not subclasses of `OrthopolyError`:

- `BatchLengthError` (a `ValueError`): `xs` and `out` have different lengths.
- `LibraryNotFoundError` (an `OSError`): the C library of a source checkout does not load.
- `ValueError`: a count is negative or too large.
- `TypeError`: an argument has an incorrect type.

Parameter ranges:

- Laguerre and Jacobi need `alpha > -1`. Jacobi also needs `beta > -1`.
- Gegenbauer needs `lam > -1/2` and `lam != 0`.

Number types:

- Pass Python numbers, and lists or sequences of numbers.
- Pass a `Family` member or its integer code as a family.
- A function without a suffix calculates in f64.
- A function with `_f32` rounds inputs and results to f32.
- Both forms return Python floats and lists.
- Batch calls need contiguous one-dimensional buffers, for example `array.array("d", ...)`.
- Use format `d` for f64 and format `f` for f32.

## Accuracy

The Rust core is checked against reference values from mpmath at 60 digits, and from scipy or a second formula.
The [validation report](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/validation-report.json) records 45 routines for each of f64 and f32.
Its maxima are scaled errors, so do not compare them as absolute errors.
Measured coverage is not a promise of accuracy for each accepted input.

## Rust core

The package calls the Rust crate [`ricemath-orthopoly`](https://crates.io/crates/ricemath-orthopoly).
The wheel holds a compiled module, so you do not need a Rust toolchain.

## Licence

`MIT OR Apache-2.0`
