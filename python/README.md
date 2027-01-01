# pyrmathorthopoly

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-orthopoly/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orthopoly/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orthopoly/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orthopoly/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orthopoly/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orthopoly/blob/main/cobol/README.md)

This library does two jobs with special families of curves called orthogonal polynomials. First, it gives you the values of those curves at any point. Second, it gives you short lists of points and factors, called Gauss rules, to find the area under a curve. Engineers, scientists and data analysts use it when they must integrate or fit a smooth curve and do not want to compute it at thousands of points. For example, suppose each computation of your curve takes a long time. A Gauss rule with 5 points lets you compute the curve only 5 times, multiply each result by its factor and add them. For a smooth curve, the sum is very close to the true area. The library works on small devices, makes no memory requests and gives the same result on every platform.

`pyrmathorthopoly` is the Python package of this library. It gives the Legendre, Chebyshev, Hermite, Laguerre, Gegenbauer and Jacobi families, and Gauss rules for them. You do not need to know Rust. The package calls the Rust core and gives the same results as the Rust crate.

## Install

```sh
pip install pyrmathorthopoly
```

The package is on PyPI.

You need Python 3.11 or newer. Wheels are built for these platforms:

- Linux x86_64 (manylinux and musllinux).
- Linux aarch64 (manylinux).
- macOS x86_64 and arm64.
- Windows x64.

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS, Windows (listed above) | Wheel | On PyPI |
| Any other platform with Rust (for example FreeBSD, riscv64, ppc64le) | Source package | Not on PyPI yet |
| Free-threaded Python 3.14t | Wheel built with the feature `free-threaded` | Built by the workflow, not on PyPI yet |

A wheel has no runtime dependency, and you do not need a Rust toolchain. Then add this line to your program:

```python
import pyrmathorthopoly as op
```

For more, read the [install guide](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/python-notes.md). The [Python guide](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/python.md) holds technical details.

## Quick start

This program evaluates a Legendre polynomial and its derivative. Then it integrates `x**2` over [-1, 1] with a 3-node Gauss-Legendre rule.

```python
import pyrmathorthopoly as op

value, derivative = op.legendre_p_with_derivative(3, 0.5)
print(f"P_3(0.5) = {value}, derivative = {derivative:.4f}")

nodes, weights = op.gauss_legendre(3)
integral = sum(w * x * x for x, w in zip(nodes, weights))
print(f"Integral of x^2 = {integral:.12f}")
```

Output:

```text
P_3(0.5) = -0.4375, derivative = 0.3750
Integral of x^2 = 0.666666666667
```

This program shows an error. The Gegenbauer parameter `lam` must not be 0, so the call raises `InvalidInputError`.

```python
import pyrmathorthopoly as op

try:
    op.gegenbauer_c(2, 0.0, 0.5)
except op.InvalidInputError as error:
    print(f"Invalid parameter: {error.name}")
    print(f"Reason: {error.reason}")
```

Output:

```text
Invalid parameter: lambda
Reason: must be finite, greater than -1/2 and not 0
```

## Functions

Each function has a form with the suffix `_f32`, which calculates in single precision (f32). Its section names it. Click a name to go to its section.

- Polynomial values: [`legendre_p`](#legendre_p), [`legendre_p_with_derivative`](#legendre_p_with_derivative), [`legendre_p_all`](#legendre_p_all), [`chebyshev_t`](#chebyshev_t), [`chebyshev_t_with_derivative`](#chebyshev_t_with_derivative), [`chebyshev_t_all`](#chebyshev_t_all), [`chebyshev_u`](#chebyshev_u), [`chebyshev_u_with_derivative`](#chebyshev_u_with_derivative), [`chebyshev_u_all`](#chebyshev_u_all), [`hermite_h`](#hermite_h), [`hermite_h_with_derivative`](#hermite_h_with_derivative), [`hermite_h_all`](#hermite_h_all), [`hermite_he`](#hermite_he), [`hermite_he_with_derivative`](#hermite_he_with_derivative), [`hermite_he_all`](#hermite_he_all), [`laguerre_l`](#laguerre_l), [`laguerre_l_with_derivative`](#laguerre_l_with_derivative), [`laguerre_l_all`](#laguerre_l_all), [`gen_laguerre_l`](#gen_laguerre_l), [`gen_laguerre_l_with_derivative`](#gen_laguerre_l_with_derivative), [`gen_laguerre_l_all`](#gen_laguerre_l_all), [`gegenbauer_c`](#gegenbauer_c), [`gegenbauer_c_with_derivative`](#gegenbauer_c_with_derivative), [`gegenbauer_c_all`](#gegenbauer_c_all), [`jacobi_p`](#jacobi_p), [`jacobi_p_with_derivative`](#jacobi_p_with_derivative), [`jacobi_p_all`](#jacobi_p_all)

- Associated Legendre functions, spherical harmonics and Zernike polynomials: [`assoc_legendre_p`](#assoc_legendre_p), [`assoc_legendre_p_with_dtheta`](#assoc_legendre_p_with_dtheta), [`assoc_legendre_p_orthonormal`](#assoc_legendre_p_orthonormal), [`assoc_legendre_p_orthonormal_with_dtheta`](#assoc_legendre_p_orthonormal_with_dtheta), [`assoc_legendre_p_schmidt`](#assoc_legendre_p_schmidt), [`assoc_legendre_p_schmidt_with_dtheta`](#assoc_legendre_p_schmidt_with_dtheta), [`complex_spherical_harmonic`](#complex_spherical_harmonic), [`real_spherical_harmonic`](#real_spherical_harmonic), [`zernike_radial`](#zernike_radial), [`zernike_radial_with_derivative`](#zernike_radial_with_derivative), [`zernike`](#zernike), [`zernike_with_gradient`](#zernike_with_gradient), [`zernike_wavefront`](#zernike_wavefront), [`zernike_wavefront_with_gradient`](#zernike_wavefront_with_gradient), [`zernike_rms`](#zernike_rms), [`zernike_rms_total`](#zernike_rms_total), [`assoc_legendre_p_all`](#assoc_legendre_p_all), [`assoc_legendre_p_orthonormal_all`](#assoc_legendre_p_orthonormal_all), [`assoc_legendre_p_schmidt_all`](#assoc_legendre_p_schmidt_all), [`zernike_fit`](#zernike_fit), [`zernike_osa_to_nm`](#zernike_osa_to_nm), [`zernike_noll_to_nm`](#zernike_noll_to_nm), [`zernike_nm_to_osa`](#zernike_nm_to_osa), [`zernike_nm_to_noll`](#zernike_nm_to_noll), [`zernike_fit_work_len`](#zernike_fit_work_len)

- Recurrence coefficients: [`recurrence_coefficients`](#recurrence_coefficients), [`recurrence_table`](#recurrence_table)

- Gauss rules: [`gauss_legendre`](#gauss_legendre), [`gauss_chebyshev_t`](#gauss_chebyshev_t), [`gauss_chebyshev_u`](#gauss_chebyshev_u), [`gauss_lobatto_legendre`](#gauss_lobatto_legendre), [`gauss_radau_legendre`](#gauss_radau_legendre), [`gauss_hermite`](#gauss_hermite), [`gauss_hermite_e`](#gauss_hermite_e), [`gauss_laguerre`](#gauss_laguerre), [`gauss_gen_laguerre`](#gauss_gen_laguerre), [`gauss_gegenbauer`](#gauss_gegenbauer), [`gauss_jacobi`](#gauss_jacobi), [`gauss_from_recurrence`](#gauss_from_recurrence)

- Series sums: [`chebyshev_series`](#chebyshev_series), [`legendre_series`](#legendre_series)

- Discrete measures: [`stieltjes`](#stieltjes), [`lanczos`](#lanczos)

- Families: [`family_check`](#family_check), [`family_support`](#family_support), [`family_is_symmetric`](#family_is_symmetric)

- Batch calls (compiled module only): [`eval_batch`](#eval_batch), [`chebyshev_series_batch`](#chebyshev_series_batch), [`legendre_series_batch`](#legendre_series_batch), [`batch_kernel`](#batch_kernel)

- Other: [`max_order`](#max_order), [`Family`](#family)

A result that is a pair of numbers is a `tuple[float, float]`. A result that holds nodes and weights is a `tuple[list[float], list[float]]`. Python gives back plain `float` and `list` objects, not special classes. Each section names the meaning of each entry.

### `legendre_p`

**In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

**Call:** `legendre_p(n: int, x: float) -> float`

`legendre_p_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |

**Result:** A `float`: the value of the polynomial at `x`. It has no unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller order.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(round(op.legendre_p(3, 0.5), 6))
```

Output:

```text
-0.4375
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `legendre_p_with_derivative`

**In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Call:** `legendre_p_with_derivative(n: int, x: float) -> tuple[float, float]`

`legendre_p_with_derivative_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |

**Result:** A `tuple[float, float]`: the value and the derivative (slope) at `x`. Neither has a unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller order.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(tuple(round(v, 6) for v in op.legendre_p_with_derivative(3, 0.5)))
```

Output:

```text
(-0.4375, 0.375)
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `legendre_p_all`

**In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Call:** `legendre_p_all(x: float, length: int) -> list[float]`

`legendre_p_all_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |
| `length` | int | none | How many orders you want. The result holds orders 0 to `length - 1`. | 1 or more. The largest order, `length - 1`, is at most 1,048,576. |

**Result:** A `list[float]` of `length` values. Entry `i` is the value of the polynomial of order `i` at `x`. It has no unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `length` is 0. Ask for at least 1 order.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `length - 1` is above 1,048,576. Use a smaller `length`.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print([round(v, 6) for v in op.legendre_p_all(0.5, 4)])
```

Output:

```text
[1.0, 0.5, -0.125, -0.4375]
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_t`

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

**Call:** `chebyshev_t(n: int, x: float) -> float`

`chebyshev_t_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |

**Result:** A `float`: the value of the polynomial at `x`. It has no unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller order.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(round(op.chebyshev_t(3, 0.5), 6))
```

Output:

```text
-1.0
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_t_with_derivative`

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Call:** `chebyshev_t_with_derivative(n: int, x: float) -> tuple[float, float]`

`chebyshev_t_with_derivative_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |

**Result:** A `tuple[float, float]`: the value and the derivative (slope) at `x`. Neither has a unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller order.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(tuple(round(v, 6) for v in op.chebyshev_t_with_derivative(3, 0.5)))
```

Output:

```text
(-1.0, 0.0)
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_t_all`

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Call:** `chebyshev_t_all(x: float, length: int) -> list[float]`

`chebyshev_t_all_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |
| `length` | int | none | How many orders you want. The result holds orders 0 to `length - 1`. | 1 or more. The largest order, `length - 1`, is at most 1,048,576. |

**Result:** A `list[float]` of `length` values. Entry `i` is the value of the polynomial of order `i` at `x`. It has no unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `length` is 0. Ask for at least 1 order.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `length - 1` is above 1,048,576. Use a smaller `length`.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print([round(v, 6) for v in op.chebyshev_t_all(0.5, 4)])
```

Output:

```text
[1.0, 0.5, -0.5, -1.0]
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_u`

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

**Call:** `chebyshev_u(n: int, x: float) -> float`

`chebyshev_u_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |

**Result:** A `float`: the value of the polynomial at `x`. It has no unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller order.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(round(op.chebyshev_u(3, 0.5), 6))
```

Output:

```text
-1.0
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_u_with_derivative`

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Call:** `chebyshev_u_with_derivative(n: int, x: float) -> tuple[float, float]`

`chebyshev_u_with_derivative_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |

**Result:** A `tuple[float, float]`: the value and the derivative (slope) at `x`. Neither has a unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller order.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(tuple(round(v, 6) for v in op.chebyshev_u_with_derivative(3, 0.5)))
```

Output:

```text
(-1.0, 2.0)
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_u_all`

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Call:** `chebyshev_u_all(x: float, length: int) -> list[float]`

`chebyshev_u_all_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |
| `length` | int | none | How many orders you want. The result holds orders 0 to `length - 1`. | 1 or more. The largest order, `length - 1`, is at most 1,048,576. |

**Result:** A `list[float]` of `length` values. Entry `i` is the value of the polynomial of order `i` at `x`. It has no unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `length` is 0. Ask for at least 1 order.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `length - 1` is above 1,048,576. Use a smaller `length`.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print([round(v, 6) for v in op.chebyshev_u_all(0.5, 4)])
```

Output:

```text
[1.0, 1.0, 0.0, -1.0]
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_h`

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

**Call:** `hermite_h(n: int, x: float) -> float`

`hermite_h_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |

**Result:** A `float`: the value of the polynomial at `x`. It has no unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller order.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(round(op.hermite_h(3, 0.5), 6))
```

Output:

```text
-5.0
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_h_with_derivative`

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Call:** `hermite_h_with_derivative(n: int, x: float) -> tuple[float, float]`

`hermite_h_with_derivative_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |

**Result:** A `tuple[float, float]`: the value and the derivative (slope) at `x`. Neither has a unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller order.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(tuple(round(v, 6) for v in op.hermite_h_with_derivative(3, 0.5)))
```

Output:

```text
(-5.0, -6.0)
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_h_all`

**In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Call:** `hermite_h_all(x: float, length: int) -> list[float]`

`hermite_h_all_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |
| `length` | int | none | How many orders you want. The result holds orders 0 to `length - 1`. | 1 or more. The largest order, `length - 1`, is at most 1,048,576. |

**Result:** A `list[float]` of `length` values. Entry `i` is the value of the polynomial of order `i` at `x`. It has no unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `length` is 0. Ask for at least 1 order.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `length - 1` is above 1,048,576. Use a smaller `length`.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print([round(v, 6) for v in op.hermite_h_all(0.5, 4)])
```

Output:

```text
[1.0, 1.0, -1.0, -5.0]
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_he`

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

**Call:** `hermite_he(n: int, x: float) -> float`

`hermite_he_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |

**Result:** A `float`: the value of the polynomial at `x`. It has no unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller order.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(round(op.hermite_he(3, 0.5), 6))
```

Output:

```text
-1.375
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_he_with_derivative`

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Call:** `hermite_he_with_derivative(n: int, x: float) -> tuple[float, float]`

`hermite_he_with_derivative_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |

**Result:** A `tuple[float, float]`: the value and the derivative (slope) at `x`. Neither has a unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller order.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(tuple(round(v, 6) for v in op.hermite_he_with_derivative(3, 0.5)))
```

Output:

```text
(-1.375, -2.25)
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_he_all`

**In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Call:** `hermite_he_all(x: float, length: int) -> list[float]`

`hermite_he_all_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |
| `length` | int | none | How many orders you want. The result holds orders 0 to `length - 1`. | 1 or more. The largest order, `length - 1`, is at most 1,048,576. |

**Result:** A `list[float]` of `length` values. Entry `i` is the value of the polynomial of order `i` at `x`. It has no unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `length` is 0. Ask for at least 1 order.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `length - 1` is above 1,048,576. Use a smaller `length`.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print([round(v, 6) for v in op.hermite_he_all(0.5, 4)])
```

Output:

```text
[1.0, 0.5, -0.75, -1.375]
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerre_l`

**In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

**Call:** `laguerre_l(n: int, x: float) -> float`

`laguerre_l_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |

**Result:** A `float`: the value of the polynomial at `x`. It has no unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller order.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(round(op.laguerre_l(3, 0.5), 6))
```

Output:

```text
-0.145833
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerre_l_with_derivative`

**In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Call:** `laguerre_l_with_derivative(n: int, x: float) -> tuple[float, float]`

`laguerre_l_with_derivative_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |

**Result:** A `tuple[float, float]`: the value and the derivative (slope) at `x`. Neither has a unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller order.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(tuple(round(v, 6) for v in op.laguerre_l_with_derivative(3, 0.5)))
```

Output:

```text
(-0.145833, -1.625)
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerre_l_all`

**In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Call:** `laguerre_l_all(x: float, length: int) -> list[float]`

`laguerre_l_all_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |
| `length` | int | none | How many orders you want. The result holds orders 0 to `length - 1`. | 1 or more. The largest order, `length - 1`, is at most 1,048,576. |

**Result:** A `list[float]` of `length` values. Entry `i` is the value of the polynomial of order `i` at `x`. It has no unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `length` is 0. Ask for at least 1 order.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `length - 1` is above 1,048,576. Use a smaller `length`.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print([round(v, 6) for v in op.laguerre_l_all(0.5, 4)])
```

Output:

```text
[1.0, 0.5, 0.125, -0.145833]
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gen_laguerre_l`

**In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

**Call:** `gen_laguerre_l(n: int, alpha: float, x: float) -> float`

`gen_laguerre_l_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
| `alpha` | float | none | The shape parameter alpha. | Finite and greater than -1. |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |

**Result:** A `float`: the value of the polynomial at `x`. It has no unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller order.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(round(op.gen_laguerre_l(3, 0.5, 0.5), 6))
```

Output:

```text
0.416667
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gen_laguerre_l_with_derivative`

**In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Call:** `gen_laguerre_l_with_derivative(n: int, alpha: float, x: float) -> tuple[float, float]`

`gen_laguerre_l_with_derivative_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
| `alpha` | float | none | The shape parameter alpha. | Finite and greater than -1. |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |

**Result:** A `tuple[float, float]`: the value and the derivative (slope) at `x`. Neither has a unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller order.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(tuple(round(v, 6) for v in op.gen_laguerre_l_with_derivative(3, 0.5, 0.5)))
```

Output:

```text
(0.416667, -2.75)
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gen_laguerre_l_all`

**In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Call:** `gen_laguerre_l_all(alpha: float, x: float, length: int) -> list[float]`

`gen_laguerre_l_all_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | float | none | The shape parameter alpha. | Finite and greater than -1. |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |
| `length` | int | none | How many orders you want. The result holds orders 0 to `length - 1`. | 1 or more. The largest order, `length - 1`, is at most 1,048,576. |

**Result:** A `list[float]` of `length` values. Entry `i` is the value of the polynomial of order `i` at `x`. It has no unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `length` is 0. Ask for at least 1 order.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `length - 1` is above 1,048,576. Use a smaller `length`.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print([round(v, 6) for v in op.gen_laguerre_l_all(0.5, 0.5, 4)])
```

Output:

```text
[1.0, 1.0, 0.75, 0.416667]
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauer_c`

**In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

**Call:** `gegenbauer_c(n: int, lam: float, x: float) -> float`

`gegenbauer_c_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
| `lam` | float | none | The shape parameter lambda. | Finite, greater than -1/2 and not 0. |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |

**Result:** A `float`: the value of the polynomial at `x`. It has no unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller order.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(round(op.gegenbauer_c(3, 1.0, 0.5), 6))
```

Output:

```text
-1.0
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauer_c_with_derivative`

**In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Call:** `gegenbauer_c_with_derivative(n: int, lam: float, x: float) -> tuple[float, float]`

`gegenbauer_c_with_derivative_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
| `lam` | float | none | The shape parameter lambda. | Finite, greater than -1/2 and not 0. |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |

**Result:** A `tuple[float, float]`: the value and the derivative (slope) at `x`. Neither has a unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller order.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(tuple(round(v, 6) for v in op.gegenbauer_c_with_derivative(3, 1.0, 0.5)))
```

Output:

```text
(-1.0, 2.0)
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauer_c_all`

**In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Call:** `gegenbauer_c_all(lam: float, x: float, length: int) -> list[float]`

`gegenbauer_c_all_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lam` | float | none | The shape parameter lambda. | Finite, greater than -1/2 and not 0. |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |
| `length` | int | none | How many orders you want. The result holds orders 0 to `length - 1`. | 1 or more. The largest order, `length - 1`, is at most 1,048,576. |

**Result:** A `list[float]` of `length` values. Entry `i` is the value of the polynomial of order `i` at `x`. It has no unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `length` is 0. Ask for at least 1 order.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `length - 1` is above 1,048,576. Use a smaller `length`.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print([round(v, 6) for v in op.gegenbauer_c_all(1.0, 0.5, 4)])
```

Output:

```text
[1.0, 1.0, 0.0, -1.0]
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobi_p`

**In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

**Call:** `jacobi_p(n: int, alpha: float, beta: float, x: float) -> float`

`jacobi_p_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
| `alpha` | float | none | The shape parameter alpha. | Finite and greater than -1. |
| `beta` | float | none | The shape parameter beta. | Finite and greater than -1. |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |

**Result:** A `float`: the value of the polynomial at `x`. It has no unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller order.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(round(op.jacobi_p(3, 0.5, -0.5, 0.5), 6))
```

Output:

```text
-0.3125
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobi_p_with_derivative`

**In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

**Call:** `jacobi_p_with_derivative(n: int, alpha: float, beta: float, x: float) -> tuple[float, float]`

`jacobi_p_with_derivative_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
| `alpha` | float | none | The shape parameter alpha. | Finite and greater than -1. |
| `beta` | float | none | The shape parameter beta. | Finite and greater than -1. |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |

**Result:** A `tuple[float, float]`: the value and the derivative (slope) at `x`. Neither has a unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller order.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(tuple(round(v, 6) for v in op.jacobi_p_with_derivative(3, 0.5, -0.5, 0.5)))
```

Output:

```text
(-0.3125, 1.875)
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobi_p_all`

**In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Call:** `jacobi_p_all(alpha: float, beta: float, x: float, length: int) -> list[float]`

`jacobi_p_all_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | float | none | The shape parameter alpha. | Finite and greater than -1. |
| `beta` | float | none | The shape parameter beta. | Finite and greater than -1. |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |
| `length` | int | none | How many orders you want. The result holds orders 0 to `length - 1`. | 1 or more. The largest order, `length - 1`, is at most 1,048,576. |

**Result:** A `list[float]` of `length` values. Entry `i` is the value of the polynomial of order `i` at `x`. It has no unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `length` is 0. Ask for at least 1 order.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `length - 1` is above 1,048,576. Use a smaller `length`.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print([round(v, 6) for v in op.jacobi_p_all(0.5, -0.5, 0.5, 4)])
```

Output:

```text
[1.0, 1.0, 0.375, -0.3125]
```

**Method:** Each order comes from the two orders before it by the three-term recurrence.

### `recurrence_coefficients`

**In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

**Call:** `recurrence_coefficients(family: Family | int, k: int, a: float = 0.0, b: float = 0.0) -> tuple[float, float]`

`recurrence_coefficients_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | `Family` or int | none | The family. Use a `Family` member or its code, 0 to 7. | A known family. An unknown code raises `UnknownFamilyError`. |
| `k` | int | none | The index of the coefficient pair. | 0 to 1,048,576. |
| `a` | float | none | The first shape parameter. Laguerre: alpha. Gegenbauer: lambda. Jacobi: alpha. Other families ignore it. | Default 0.0. Same limits as the shape parameter that it holds. |
| `b` | float | none | The second shape parameter. Jacobi: beta. Other families ignore it. | Default 0.0. Greater than -1 for Jacobi. |

**Result:** A `tuple[float, float]`: `(alpha_k, beta_k)`, the monic recurrence coefficients at index `k`. `beta_0` is the total weight of the measure. No unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): A shape parameter is NaN, infinite or outside its limits for the family. Use a value inside the limits.
- `UnknownFamilyError` (base `OrthopolyError`, then `Exception`): `family` is not a known code. Use a `Family` member or a code from 0 to 7.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `k` is above 1,048,576. Use a smaller index.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(op.recurrence_coefficients(op.Family.LAGUERRE, 2, 0.5))
```

Output:

```text
(5.5, 5.0)
```

**Method:** It uses closed formulas for each family.

### `recurrence_coefficients_u`

**In plain words:** Tells you the two recurrence numbers `alpha_k` and `beta_k` of `recurrence_coefficients` for family parameters with an uncertainty, together with the uncertainty of each result. Use it when a parameter of the family is a measured number.

**Call:** `recurrence_coefficients_u(family: Family | int, k: int, a=0.0, b=0.0) -> tuple`. `recurrence_coefficients_u_f32` is the single precision form.

**Inputs:** `family` and `k` as in `recurrence_coefficients`; `a` and `b` are the family parameters, each a number or an object with numeric `nominal` and `std_dev` attributes.

**Result:** a pair `(alpha_k, beta_k)`. Each item has the bits of the plain result and carries the standard deviation through the object operators; it is `None` when the output is unavailable.

**Errors:** a parameter outside its range raises the same error as the plain call (for example `lambda` equal to 0); a negative, infinite or NaN standard deviation raises the bad standard deviation error.

**Example:**

```python
import pyrmathorthopoly as op

print(op.recurrence_coefficients_u(op.Family.LAGUERRE, 3, 0.5))
```

Output:

```text
(7.5, 10.5)
```

**Method:** It runs the plain recurrence and carries the standard deviation through the object operators.

### `recurrence_coefficients_propagate`

**In plain words:** Tells you `alpha_k` and `beta_k` with their uncertainty and the full gradient. Use it when the two family parameters are correlated or when you need the partial derivatives.

**Call:** `recurrence_coefficients_propagate(family: Family | int, k: int, a=0.0, b=0.0) -> tuple`. `recurrence_coefficients_propagate_f32` is the single precision form.

**Inputs:** as for `recurrence_coefficients_u`.

**Result:** a pair of `RecurrencePropagated` objects (or `None`), each with `value`, `std_dev`, `gradient` (two partial derivatives over `a` and `b`) and `note`.

**Errors:** a parameter outside its range raises the same error as the plain call (for example `lambda` equal to 0); a negative, infinite or NaN standard deviation raises the bad standard deviation error.

**Example:**

```python
import pyrmathorthopoly as op

alpha, beta = op.recurrence_coefficients_propagate(op.Family.LAGUERRE, 3, 0.5)
print(alpha.value, alpha.gradient)
```

Output:

```text
7.5 (1.0, 0.0)
```

**Method:** It differentiates the recurrence formulas of the family for the two parameters and combines the gradient with the standard deviations and the correlation.

### `recurrence_table`

**In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

**Call:** `recurrence_table(family: Family | int, length: int, a: float = 0.0, b: float = 0.0) -> tuple[list[float], list[float]]`

`recurrence_table_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | `Family` or int | none | The family. Use a `Family` member or its code, 0 to 7. | A known family. An unknown code raises `UnknownFamilyError`. |
| `length` | int | none | How many coefficient pairs you want (indices 0 to `length - 1`). | 1 or more, at most 1,048,577. |
| `a` | float | none | The first shape parameter. Laguerre: alpha. Gegenbauer: lambda. Jacobi: alpha. Other families ignore it. | Default 0.0. Same limits as the shape parameter that it holds. |
| `b` | float | none | The second shape parameter. Jacobi: beta. Other families ignore it. | Default 0.0. Greater than -1 for Jacobi. |

**Result:** A `tuple[list[float], list[float]]`: `(alpha, beta)`, each with `length` entries for the indices 0 to `length - 1`. No unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): A shape parameter is NaN, infinite or outside its limits for the family. Use a value inside the limits.
- `UnknownFamilyError` (base `OrthopolyError`, then `Exception`): `family` is not a known code. Use a `Family` member or a code from 0 to 7.
- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `length` is 0. Ask for at least 1 entry.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `length` is above 1,048,577. Use a smaller value.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

alpha, beta = op.recurrence_table(op.Family.LAGUERRE, 3, 0.5)
print([round(v, 6) for v in alpha])
print([round(v, 6) for v in beta])
```

Output:

```text
[1.5, 3.5, 5.5]
[0.886227, 1.5, 5.0]
```

**Method:** It uses closed formulas for each family.

### `gauss_legendre`

**In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

**Call:** `gauss_legendre(n: int) -> tuple[list[float], list[float]]`

`gauss_legendre_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The number of nodes (and of weights). | 1 to 1,048,576. |

**Result:** A `tuple[list[float], list[float]]`: `(nodes, weights)`. Both lists have `n` entries. Nodes are in increasing order. Neither list has a unit.

**Errors:**

- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `n` is 0. Ask for at least 1 node.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller `n`.
- `NoConvergenceError` (base `OrthopolyError`, then `Exception`): The method does not converge. This is rare. Try a smaller `n`.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

nodes, weights = op.gauss_legendre(3)
print([round(v, 6) for v in nodes])
print([round(v, 6) for v in weights])
```

Output:

```text
[-0.774597, 0.0, 0.774597]
[0.555556, 0.888889, 0.555556]
```

**Method:** It refines each node with Newton steps on the Legendre polynomial.

### `gauss_chebyshev_t`

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

**Call:** `gauss_chebyshev_t(n: int) -> tuple[list[float], list[float]]`

`gauss_chebyshev_t_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The number of nodes (and of weights). | 1 to 1,048,576. |

**Result:** A `tuple[list[float], list[float]]`: `(nodes, weights)`. Both lists have `n` entries. Nodes are in increasing order. Neither list has a unit.

**Errors:**

- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `n` is 0. Ask for at least 1 node.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller `n`.
- `NoConvergenceError` (base `OrthopolyError`, then `Exception`): The method does not converge. This is rare. Try a smaller `n`.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

nodes, weights = op.gauss_chebyshev_t(3)
print([round(v, 6) for v in nodes])
print([round(v, 6) for v in weights])
```

Output:

```text
[-0.866025, 0.0, 0.866025]
[1.047198, 1.047198, 1.047198]
```

**Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### `gauss_chebyshev_u`

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

**Call:** `gauss_chebyshev_u(n: int) -> tuple[list[float], list[float]]`

`gauss_chebyshev_u_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The number of nodes (and of weights). | 1 to 1,048,576. |

**Result:** A `tuple[list[float], list[float]]`: `(nodes, weights)`. Both lists have `n` entries. Nodes are in increasing order. Neither list has a unit.

**Errors:**

- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `n` is 0. Ask for at least 1 node.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller `n`.
- `NoConvergenceError` (base `OrthopolyError`, then `Exception`): The method does not converge. This is rare. Try a smaller `n`.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

nodes, weights = op.gauss_chebyshev_u(3)
print([round(v, 6) for v in nodes])
print([round(v, 6) for v in weights])
```

Output:

```text
[-0.707107, 0.0, 0.707107]
[0.392699, 0.785398, 0.392699]
```

**Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### `gauss_lobatto_legendre`

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

**Call:** `gauss_lobatto_legendre(n: int) -> tuple[list[float], list[float]]`

`gauss_lobatto_legendre_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The number of nodes (and of weights). The rule includes both end points. | 2 to 1,048,576. |

**Result:** A `tuple[list[float], list[float]]`: `(nodes, weights)`. Both lists have `n` entries. Nodes are in increasing order. Neither list has a unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `n` is 1. This rule needs at least 2 nodes. Use `n` of 2 or more.
- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `n` is 0. Ask for at least 1 node.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller `n`.
- `NoConvergenceError` (base `OrthopolyError`, then `Exception`): The method does not converge. This is rare. Try a smaller `n`.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

nodes, weights = op.gauss_lobatto_legendre(3)
print([round(v, 6) for v in nodes])
print([round(v, 6) for v in weights])
```

Output:

```text
[-1.0, -0.0, 1.0]
[0.333333, 1.333333, 0.333333]
```

**Method:** It finds the inner nodes with Newton steps on the slope of a Legendre polynomial.

### `gauss_radau_legendre`

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

**Call:** `gauss_radau_legendre(n: int) -> tuple[list[float], list[float]]`

`gauss_radau_legendre_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The number of nodes (and of weights). | 1 to 1,048,576. |

**Result:** A `tuple[list[float], list[float]]`: `(nodes, weights)`. Both lists have `n` entries. Nodes are in increasing order. Neither list has a unit.

**Errors:**

- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `n` is 0. Ask for at least 1 node.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller `n`.
- `NoConvergenceError` (base `OrthopolyError`, then `Exception`): The method does not converge. This is rare. Try a smaller `n`.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

nodes, weights = op.gauss_radau_legendre(3)
print([round(v, 6) for v in nodes])
print([round(v, 6) for v in weights])
```

Output:

```text
[-1.0, -0.289898, 0.689898]
[0.222222, 1.024972, 0.752806]
```

**Method:** It finds the other nodes with Newton steps on a mix of two Legendre polynomials.

### `gauss_hermite`

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

**Call:** `gauss_hermite(n: int) -> tuple[list[float], list[float]]`

`gauss_hermite_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The number of nodes (and of weights). | 1 to 1,048,576. |

**Result:** A `tuple[list[float], list[float]]`: `(nodes, weights)`. Both lists have `n` entries. Nodes are in increasing order. Neither list has a unit.

**Errors:**

- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `n` is 0. Ask for at least 1 node.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller `n`.
- `NoConvergenceError` (base `OrthopolyError`, then `Exception`): The method does not converge. This is rare. Try a smaller `n`.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

nodes, weights = op.gauss_hermite(3)
print([round(v, 6) for v in nodes])
print([round(v, 6) for v in weights])
```

Output:

```text
[-1.224745, 0.0, 1.224745]
[0.295409, 1.181636, 0.295409]
```

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_hermite_e`

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

**Call:** `gauss_hermite_e(n: int) -> tuple[list[float], list[float]]`

`gauss_hermite_e_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The number of nodes (and of weights). | 1 to 1,048,576. |

**Result:** A `tuple[list[float], list[float]]`: `(nodes, weights)`. Both lists have `n` entries. Nodes are in increasing order. Neither list has a unit.

**Errors:**

- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `n` is 0. Ask for at least 1 node.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller `n`.
- `NoConvergenceError` (base `OrthopolyError`, then `Exception`): The method does not converge. This is rare. Try a smaller `n`.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

nodes, weights = op.gauss_hermite_e(3)
print([round(v, 6) for v in nodes])
print([round(v, 6) for v in weights])
```

Output:

```text
[-1.732051, 0.0, 1.732051]
[0.417771, 1.671086, 0.417771]
```

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_laguerre`

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

**Call:** `gauss_laguerre(n: int) -> tuple[list[float], list[float]]`

`gauss_laguerre_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The number of nodes (and of weights). | 1 to 1,048,576. |

**Result:** A `tuple[list[float], list[float]]`: `(nodes, weights)`. Both lists have `n` entries. Nodes are in increasing order. Neither list has a unit.

**Errors:**

- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `n` is 0. Ask for at least 1 node.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller `n`.
- `NoConvergenceError` (base `OrthopolyError`, then `Exception`): The method does not converge. This is rare. Try a smaller `n`.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

nodes, weights = op.gauss_laguerre(3)
print([round(v, 6) for v in nodes])
print([round(v, 6) for v in weights])
```

Output:

```text
[0.415775, 2.29428, 6.289945]
[0.711093, 0.278518, 0.010389]
```

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_gen_laguerre`

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

**Call:** `gauss_gen_laguerre(alpha: float, n: int) -> tuple[list[float], list[float]]`

`gauss_gen_laguerre_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | float | none | The shape parameter alpha. | Finite and greater than -1. |
| `n` | int | none | The number of nodes (and of weights). | 1 to 1,048,576. |

**Result:** A `tuple[list[float], list[float]]`: `(nodes, weights)`. Both lists have `n` entries. Nodes are in increasing order. Neither list has a unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): A shape parameter is outside its limits or is not finite. Use a value inside the limits.
- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `n` is 0. Ask for at least 1 node.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller `n`.
- `NoConvergenceError` (base `OrthopolyError`, then `Exception`): The method does not converge. This is rare. Try a smaller `n`.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

nodes, weights = op.gauss_gen_laguerre(0.5, 3)
print([round(v, 6) for v in nodes])
print([round(v, 6) for v in weights])
```

Output:

```text
[0.666326, 2.800775, 7.032899]
[0.567186, 0.305372, 0.013669]
```

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_gegenbauer`

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

**Call:** `gauss_gegenbauer(lam: float, n: int) -> tuple[list[float], list[float]]`

`gauss_gegenbauer_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lam` | float | none | The shape parameter lambda. | Finite, greater than -1/2 and not 0. |
| `n` | int | none | The number of nodes (and of weights). | 1 to 1,048,576. |

**Result:** A `tuple[list[float], list[float]]`: `(nodes, weights)`. Both lists have `n` entries. Nodes are in increasing order. Neither list has a unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): A shape parameter is outside its limits or is not finite. Use a value inside the limits.
- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `n` is 0. Ask for at least 1 node.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller `n`.
- `NoConvergenceError` (base `OrthopolyError`, then `Exception`): The method does not converge. This is rare. Try a smaller `n`.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

nodes, weights = op.gauss_gegenbauer(1.0, 3)
print([round(v, 6) for v in nodes])
print([round(v, 6) for v in weights])
```

Output:

```text
[-0.707107, 0.0, 0.707107]
[0.392699, 0.785398, 0.392699]
```

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_jacobi`

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

**Call:** `gauss_jacobi(alpha: float, beta: float, n: int) -> tuple[list[float], list[float]]`

`gauss_jacobi_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | float | none | The shape parameter alpha. | Finite and greater than -1. |
| `beta` | float | none | The shape parameter beta. | Finite and greater than -1. |
| `n` | int | none | The number of nodes (and of weights). | 1 to 1,048,576. |

**Result:** A `tuple[list[float], list[float]]`: `(nodes, weights)`. Both lists have `n` entries. Nodes are in increasing order. Neither list has a unit.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): A shape parameter is outside its limits or is not finite. Use a value inside the limits.
- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `n` is 0. Ask for at least 1 node.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller `n`.
- `NoConvergenceError` (base `OrthopolyError`, then `Exception`): The method does not converge. This is rare. Try a smaller `n`.
- `ValueError` (built in): `n` or `length` is negative or too large for the library. Pass a whole number of 0 or more.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

nodes, weights = op.gauss_jacobi(0.5, -0.5, 3)
print([round(v, 6) for v in nodes])
print([round(v, 6) for v in weights])
```

Output:

```text
[-0.900969, -0.222521, 0.62349]
[1.706306, 1.097332, 0.337955]
```

**Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_from_recurrence`

**In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

**Call:** `gauss_from_recurrence(alpha: Sequence[float], beta: Sequence[float]) -> tuple[list[float], list[float]]`

`gauss_from_recurrence_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | Sequence[float] | none | The recurrence coefficients alpha, one for each node. | At least 1 entry. Same length as `beta`. |
| `beta` | Sequence[float] | none | The recurrence coefficients beta. Entry 0 is the total weight of the measure. | Same length as `alpha`. |

**Result:** A `tuple[list[float], list[float]]`: `(nodes, weights)`. Both have as many entries as `alpha`. Nodes are in increasing order.

**Errors:**

- `EmptySliceError` (base `OrthopolyError`, then `Exception`): The lists are empty. Pass at least 1 entry in each.
- `LengthMismatchError` (base `OrthopolyError`, then `Exception`): `alpha` and `beta` have different lengths. Make them equal.
- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An entry is not finite, or a `beta` entry is not positive. Correct the coefficients.
- `NoConvergenceError` (base `OrthopolyError`, then `Exception`): The method does not converge. Check the coefficients.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

alpha, beta = op.recurrence_table(op.Family.LEGENDRE, 3)
nodes, weights = op.gauss_from_recurrence(alpha, beta)
print([round(v, 6) for v in nodes])
print([round(v, 6) for v in weights])
```

Output:

```text
[-0.774597, 0.0, 0.774597]
[0.555556, 0.888889, 0.555556]
```

**Method:** It finds the nodes as the eigenvalues of a small matrix that the coefficients make (Golub–Welsch method).

### `chebyshev_series`

**In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

**Call:** `chebyshev_series(coeffs: Sequence[float], x: float) -> float`

`chebyshev_series_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | Sequence[float] | none | The series coefficients. Entry `i` multiplies the polynomial of order `i`. Entry 0 is not halved. | At least 1 entry, at most 1,048,577. Finite numbers. |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |

**Result:** A `float`: the sum of the series at `x`. No unit.

**Errors:**

- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `coeffs` has no entry. Pass at least 1 coefficient.
- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `coeffs` has more than 1,048,577 entries. Pass a shorter list.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(round(op.chebyshev_series([1.0, 2.0, 3.0], 0.5), 6))
```

Output:

```text
0.5
```

**Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### `legendre_series`

**In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

**Call:** `legendre_series(coeffs: Sequence[float], x: float) -> float`

`legendre_series_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | Sequence[float] | none | The series coefficients. Entry `i` multiplies the polynomial of order `i`. Entry 0 is not halved. | At least 1 entry, at most 1,048,577. Finite numbers. |
| `x` | float | none | The point where you want the value. | Finite (not NaN, not infinite). |

**Result:** A `float`: the sum of the series at `x`. No unit.

**Errors:**

- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `coeffs` has no entry. Pass at least 1 coefficient.
- `InvalidInputError` (base `OrthopolyError`, then `Exception`): `x` is NaN or infinite, or a shape parameter is outside its limits. Pass a finite `x` and a shape parameter in its range.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `coeffs` has more than 1,048,577 entries. Pass a shorter list.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(round(op.legendre_series([1.0, 2.0, 3.0], 0.5), 6))
```

Output:

```text
1.625
```

**Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### `stieltjes`

**In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

**Call:** `stieltjes(nodes: Sequence[float], weights: Sequence[float], m: int) -> tuple[list[float], list[float]]`

`stieltjes_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | Sequence[float] | none | The points of your discrete measure. | At least 1 entry. Finite numbers. |
| `weights` | Sequence[float] | none | The weight of each point. | Same length as `nodes`. |
| `m` | int | none | How many coefficient pairs you want. | 1 to the number of nodes. |

**Result:** A `tuple[list[float], list[float]]`: `(alpha, beta)`, each with `m` entries. No unit.

**Errors:**

- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `nodes` is empty. Pass at least 1 point.
- `LengthMismatchError` (base `OrthopolyError`, then `Exception`): `nodes` and `weights` have different lengths, or `m` is more than the number of nodes. Correct the lengths.
- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An entry is not finite, or a weight is not positive. Correct the data.
- `NoConvergenceError` (base `OrthopolyError`, then `Exception`): The method does not converge. Check the data.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

nodes, weights = op.gauss_legendre(5)
alpha, beta = op.stieltjes(nodes, weights, 3)
print([round(v, 6) for v in alpha])
print([round(v, 6) for v in beta])
```

Output:

```text
[0.0, 0.0, 0.0]
[2.0, 0.333333, 0.266667]
```

**Method:** It builds each polynomial from the two before it and measures its size with the weights (the discrete Stieltjes procedure).

### `lanczos`

**In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

**Call:** `lanczos(nodes: Sequence[float], weights: Sequence[float], m: int) -> tuple[list[float], list[float]]`

`lanczos_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | Sequence[float] | none | The points of your discrete measure. | At least 1 entry. Finite numbers. |
| `weights` | Sequence[float] | none | The weight of each point. | Same length as `nodes`. |
| `m` | int | none | How many coefficient pairs you want. | 1 to the number of nodes. |

**Result:** A `tuple[list[float], list[float]]`: `(alpha, beta)`, each with `m` entries. No unit.

**Errors:**

- `EmptySliceError` (base `OrthopolyError`, then `Exception`): `nodes` is empty. Pass at least 1 point.
- `LengthMismatchError` (base `OrthopolyError`, then `Exception`): `nodes` and `weights` have different lengths, or `m` is more than the number of nodes. Correct the lengths.
- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An entry is not finite, or a weight is not positive. Correct the data.
- `NoConvergenceError` (base `OrthopolyError`, then `Exception`): The method does not converge. Check the data.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

nodes, weights = op.gauss_legendre(5)
alpha, beta = op.lanczos(nodes, weights, 3)
print([round(v, 6) for v in alpha])
print([round(v, 6) for v in beta])
```

Output:

```text
[-0.0, -0.0, 0.0]
[2.0, 0.333333, 0.266667]
```

**Method:** It turns the problem into a matrix and reduces it with plane rotations (the Lanczos method).

### `family_check`

**In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

**Call:** `family_check(family: Family | int, a: float = 0.0, b: float = 0.0) -> None`

`family_check_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | `Family` or int | none | The family. Use a `Family` member or its code, 0 to 7. | A known family. An unknown code raises `UnknownFamilyError`. |
| `a` | float | none | The first shape parameter. Laguerre: alpha. Gegenbauer: lambda. Jacobi: alpha. Other families ignore it. | Default 0.0. Same limits as the shape parameter that it holds. |
| `b` | float | none | The second shape parameter. Jacobi: beta. Other families ignore it. | Default 0.0. Greater than -1 for Jacobi. |

**Result:** `None`. The call returns normally when the parameters are allowed.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): A shape parameter is NaN, infinite or outside its limits for the family. Use a value inside the limits.
- `UnknownFamilyError` (base `OrthopolyError`, then `Exception`): `family` is not a known code. Use a `Family` member or a code from 0 to 7.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

op.family_check(op.Family.JACOBI, 0.5, -0.5)
print("allowed")
```

Output:

```text
allowed
```

**Method:** It compares each parameter with its bound.

### `family_support`

**In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

**Call:** `family_support(family: Family | int, a: float = 0.0, b: float = 0.0) -> tuple[float, float]`

`family_support_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | `Family` or int | none | The family. Use a `Family` member or its code, 0 to 7. | A known family. An unknown code raises `UnknownFamilyError`. |
| `a` | float | none | The first shape parameter. Laguerre: alpha. Gegenbauer: lambda. Jacobi: alpha. Other families ignore it. | Default 0.0. Same limits as the shape parameter that it holds. |
| `b` | float | none | The second shape parameter. Jacobi: beta. Other families ignore it. | Default 0.0. Greater than -1 for Jacobi. |

**Result:** A `tuple[float, float]`: `(low, high)`, the ends of the range where the family weight is not zero. `high` can be `inf`. No unit.

**Errors:**

- `UnknownFamilyError` (base `OrthopolyError`, then `Exception`): `family` is not a known code. Use a `Family` member or a code from 0 to 7.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(op.family_support(op.Family.LAGUERRE, 0.5))
print(op.family_support(op.Family.LEGENDRE))
```

Output:

```text
(0.0, inf)
(-1.0, 1.0)
```

**Method:** It reads the range from a table of families.

### `family_is_symmetric`

**In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

**Call:** `family_is_symmetric(family: Family | int, a: float = 0.0, b: float = 0.0) -> bool`

`family_is_symmetric_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | `Family` or int | none | The family. Use a `Family` member or its code, 0 to 7. | A known family. An unknown code raises `UnknownFamilyError`. |
| `a` | float | none | The first shape parameter. Laguerre: alpha. Gegenbauer: lambda. Jacobi: alpha. Other families ignore it. | Default 0.0. Same limits as the shape parameter that it holds. |
| `b` | float | none | The second shape parameter. Jacobi: beta. Other families ignore it. | Default 0.0. Greater than -1 for Jacobi. |

**Result:** A `bool`: `True` when the family is symmetric about 0.

**Errors:**

- `UnknownFamilyError` (base `OrthopolyError`, then `Exception`): `family` is not a known code. Use a `Family` member or a code from 0 to 7.
- `TypeError` (built in): An argument has the wrong type, for example a string for `x`. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(op.family_is_symmetric(op.Family.JACOBI, 0.5, -0.5))
print(op.family_is_symmetric(op.Family.LAGUERRE, 0.5))
```

Output:

```text
False
False
```

**Method:** It reads the answer from a table of families.

### `eval_batch`

**In plain words:** Fills a buffer with the values of one polynomial at many points. Use it when you have thousands of points, because one call is faster than a loop. It needs the compiled module.

**Call:** `eval_batch(family: Family | int, n: int, xs: Buffer, out: Buffer, a: float = 0.0, b: float = 0.0) -> None`

`eval_batch_f32` takes the same arguments. It uses buffers of format `f` (f32) in place of `d` (f64).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | `Family` or int | none | The family. Use a `Family` member or its code, 0 to 7. | A known family. An unknown code raises `UnknownFamilyError`. |
| `n` | int | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
| `xs` | Buffer of float | none | The points. | Finite numbers. |
| `out` | Buffer of float | none | The buffer that receives the values. Same length as `xs`. | Writable. |
| `a` | float | none | The first shape parameter. Laguerre: alpha. Gegenbauer: lambda. Jacobi: alpha. Other families ignore it. | Default 0.0. Same limits as the shape parameter that it holds. |
| `b` | float | none | The second shape parameter. Jacobi: beta. Other families ignore it. | Default 0.0. Greater than -1 for Jacobi. |

**Result:** `None`. `out[i]` holds the value of the polynomial of order `n` at `xs[i]`.

**Errors:**

- `ValueError` (built in): `xs` and `out` have different lengths. The exception is `BatchLengthError` (a subclass of `ValueError`). Make the buffers equal in length.
- `InvalidInputError` (base `OrthopolyError`, then `Exception`): A point is NaN or infinite, or a shape parameter is outside its limits. Read `lane` for the index of the bad point (`None` for a shared input). The call changes no output. Correct the input.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller order.
- `TypeError` (built in): A buffer is not contiguous, not one-dimensional, not writable (`out`), or has the wrong format (`d` for f64, `f` for f32). Use `array.array('d', ...)`.

**Example:**

```python
import pyrmathorthopoly as op
import array

xs = array.array("d", [0.25, 0.5, 0.75])
out = array.array("d", [0.0] * 3)
op.eval_batch(op.Family.LEGENDRE, 3, xs, out)
print([round(v, 6) for v in out])
```

Output:

```text
[-0.335938, -0.4375, -0.070312]
```

**Method:** Each point runs the same three-term recurrence as `legendre_p` and its relatives.

### `chebyshev_series_batch`

**In plain words:** Fills a buffer with the sums of one Chebyshev series at many points. Use it for many points, because one call is faster than a loop. It needs the compiled module.

**Call:** `chebyshev_series_batch(coeffs: Buffer, xs: Buffer, out: Buffer) -> None`

`chebyshev_series_batch_f32` takes the same arguments. It uses buffers of format `f` (f32) in place of `d` (f64).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | Buffer of float | none | The series coefficients. Coefficient 0 is not halved. | At least 1 entry. |
| `xs` | Buffer of float | none | The points. | Finite numbers. |
| `out` | Buffer of float | none | The buffer that receives the sums. Same length as `xs`. | Writable. |

**Result:** `None`. `out[i]` holds the series sum at `xs[i]`.

**Errors:**

- `ValueError` (built in): `xs` and `out` have different lengths. The exception is `BatchLengthError` (a subclass of `ValueError`). Make the buffers equal in length.
- `InvalidInputError` (base `OrthopolyError`, then `Exception`): A point is NaN or infinite, or a shape parameter is outside its limits. Read `lane` for the index of the bad point (`None` for a shared input). The call changes no output. Correct the input.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller order.
- `TypeError` (built in): A buffer is not contiguous, not one-dimensional, not writable (`out`), or has the wrong format (`d` for f64, `f` for f32). Use `array.array('d', ...)`.

**Example:**

```python
import pyrmathorthopoly as op
import array

xs = array.array("d", [0.25, 0.5, 0.75])
out = array.array("d", [0.0] * 3)
op.chebyshev_series_batch(array.array("d", [1.0, 2.0, 3.0]), xs, out)
print([round(v, 6) for v in out])
```

Output:

```text
[-1.125, 0.5, 2.875]
```

**Method:** Each point uses Clenshaw summation, as `chebyshev_series` does.

### `legendre_series_batch`

**In plain words:** Fills a buffer with the sums of one Legendre series at many points. Use it for many points, because one call is faster than a loop. It needs the compiled module.

**Call:** `legendre_series_batch(coeffs: Buffer, xs: Buffer, out: Buffer) -> None`

`legendre_series_batch_f32` takes the same arguments. It uses buffers of format `f` (f32) in place of `d` (f64).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | Buffer of float | none | The series coefficients. Coefficient 0 is not halved. | At least 1 entry. |
| `xs` | Buffer of float | none | The points. | Finite numbers. |
| `out` | Buffer of float | none | The buffer that receives the sums. Same length as `xs`. | Writable. |

**Result:** `None`. `out[i]` holds the series sum at `xs[i]`.

**Errors:**

- `ValueError` (built in): `xs` and `out` have different lengths. The exception is `BatchLengthError` (a subclass of `ValueError`). Make the buffers equal in length.
- `InvalidInputError` (base `OrthopolyError`, then `Exception`): A point is NaN or infinite, or a shape parameter is outside its limits. Read `lane` for the index of the bad point (`None` for a shared input). The call changes no output. Correct the input.
- `OrderTooLargeError` (base `OrthopolyError`, then `Exception`): `n` is above 1,048,576. Use a smaller order.
- `TypeError` (built in): A buffer is not contiguous, not one-dimensional, not writable (`out`), or has the wrong format (`d` for f64, `f` for f32). Use `array.array('d', ...)`.

**Example:**

```python
import pyrmathorthopoly as op
import array

xs = array.array("d", [0.25, 0.5, 0.75])
out = array.array("d", [0.0] * 3)
op.legendre_series_batch(array.array("d", [1.0, 2.0, 3.0]), xs, out)
print([round(v, 6) for v in out])
```

Output:

```text
[0.28125, 1.625, 3.53125]
```

**Method:** Each point uses Clenshaw summation, as `legendre_series` does.

### `batch_kernel`

**In plain words:** Tells you the name of the fast routine that the batch calls use on this computer. Use it to see which routine runs.

**Call:** `batch_kernel() -> str`

**Inputs:** none.

**Result:** A `str`: the kernel name, for example `scalar` or `x86-64-v3 avx2`.

**Errors:** none.

**Example:**

```python
import pyrmathorthopoly as op

print(type(op.batch_kernel()).__name__)
```

Output:

```text
str
```

**Method:** The package picks the routine when it loads, from the features of the processor.

### `max_order`

**In plain words:** Tells you the largest order that the library accepts.

**Call:** `max_order() -> int`

**Inputs:** none.

**Result:** An `int`: 1,048,576 (2 to the power 20). It is a count, so it has no unit.

**Errors:** none.

**Example:**

```python
import pyrmathorthopoly as op

print(op.max_order())
```

Output:

```text
1048576
```

**Method:** The function returns a fixed limit of the library.

### `Family`

**In plain words:** Names the eight families of polynomials. Pass a member (or its code) to the family functions, to `recurrence_coefficients`, to `recurrence_table` and to `eval_batch`.

**Call:** `class Family(enum.IntEnum)`

**Inputs:** none. A member is a whole number.

**Result:** These members. The columns `a` and `b` show how the family functions read their shape parameters.

| Code | Member | a | b |
|---|---|---|---|
| 0 | `Family.LEGENDRE` | ignored | ignored |
| 1 | `Family.CHEBYSHEV_T` | ignored | ignored |
| 2 | `Family.CHEBYSHEV_U` | ignored | ignored |
| 3 | `Family.HERMITE_H` | ignored | ignored |
| 4 | `Family.HERMITE_HE` | ignored | ignored |
| 5 | `Family.LAGUERRE` | alpha | ignored |
| 6 | `Family.GEGENBAUER` | lambda | ignored |
| 7 | `Family.JACOBI` | alpha | beta |

**Errors:** A function that takes a family raises `UnknownFamilyError` for a code that is not in the table.

**Example:**

```python
import pyrmathorthopoly as op

print(op.Family.JACOBI.name, int(op.Family.JACOBI))
```

Output:

```text
JACOBI 7
```

**Method:** It is an integer enumeration, so a plain integer code works in its place.

## Measured inputs (uncertainty)

This section is separate from the plain calls above. You do not need it to use the package.

A scalar argument of an in-scope function may also be an object with numeric `nominal` and `std_dev` attributes. The function keeps its name. The result is built from the same operators as the inputs, so one measured input used in two calls keeps its correlation. A `_with_derivative` call returns an `UncertainResult` with `value`, `derivative` and `unavailable`. An `_all` call does not take a measured element.

Side by side:

```python
import pyrmathorthopoly as op


class Measured:
    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev


plain = op.legendre_p(3, 0.3)
measured = op.legendre_p(3, Measured(0.3, 0.01))
```

- Plain calls do not change: the types, the errors and the result bits are the same, and no uncertainty code is loaded.
- A rejected measured call raises the error class of the binding with the input name. A bad `std_dev` raises `BadStdDevError`. Near a corner or an input limit, the result comes with `NearLimitWarning`.

### `assoc_legendre_p`

**In plain words:** Gives the associated Legendre function of degree `l` and order `m` at `x` in [-1, 1].

**Call:** `assoc_legendre_p(l: int, m: int, x: float, phase: int)`

`assoc_legendre_p_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | int | none | The argument `l` of the C function. | See the C API page for the limits. |
| `m` | int | none | The argument `m` of the C function. | See the C API page for the limits. |
| `x` | float | none | The argument `x` of the C function. | See the C API page for the limits. |
| `phase` | int | none | The argument `phase` of the C function. | See the C API page for the limits. |

**Result:** A `float`: the associated Legendre function of degree `l` and order `m` at `x` in [-1, 1].

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(round(op.assoc_legendre_p(3, 1, 0.5, 0), 6))
```

Output:

```text
-0.32476
```

**Method:** The function calls the C library of this package.

### `assoc_legendre_p_with_dtheta`

**In plain words:** Gives the associated Legendre function of degree `l` and order `m` and its derivative with respect to `theta` at the angle `theta` in radians.

**Call:** `assoc_legendre_p_with_dtheta(l: int, m: int, theta: float, phase: int)`

`assoc_legendre_p_with_dtheta_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | int | none | The argument `l` of the C function. | See the C API page for the limits. |
| `m` | int | none | The argument `m` of the C function. | See the C API page for the limits. |
| `theta` | float | radians | The argument `theta` of the C function. | See the C API page for the limits. |
| `phase` | int | none | The argument `phase` of the C function. | See the C API page for the limits. |

**Result:** A `tuple`: the associated Legendre function of degree `l` and order `m` and its derivative with respect to `theta` at the angle `theta` in radians.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(tuple(round(v, 6) for v in op.assoc_legendre_p_with_dtheta(3, 1, 0.8, 0)))
```

Output:

```text
(-1.535502, 3.886575)
```

**Method:** The function calls the C library of this package.

### `assoc_legendre_p_orthonormal`

**In plain words:** Gives the orthonormal associated Legendre function of degree `l` and order `m` at `x` in [-1, 1].

**Call:** `assoc_legendre_p_orthonormal(l: int, m: int, x: float, phase: int)`

`assoc_legendre_p_orthonormal_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | int | none | The argument `l` of the C function. | See the C API page for the limits. |
| `m` | int | none | The argument `m` of the C function. | See the C API page for the limits. |
| `x` | float | none | The argument `x` of the C function. | See the C API page for the limits. |
| `phase` | int | none | The argument `phase` of the C function. | See the C API page for the limits. |

**Result:** A `float`: the orthonormal associated Legendre function of degree `l` and order `m` at `x` in [-1, 1].

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(round(op.assoc_legendre_p_orthonormal(3, 1, 0.5, 0), 6))
```

Output:

```text
-0.069971
```

**Method:** The function calls the C library of this package.

### `assoc_legendre_p_orthonormal_with_dtheta`

**In plain words:** Gives the orthonormal associated Legendre function of degree `l` and order `m` and its derivative with respect to `theta` at the angle `theta` in radians.

**Call:** `assoc_legendre_p_orthonormal_with_dtheta(l: int, m: int, theta: float, phase: int)`

`assoc_legendre_p_orthonormal_with_dtheta_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | int | none | The argument `l` of the C function. | See the C API page for the limits. |
| `m` | int | none | The argument `m` of the C function. | See the C API page for the limits. |
| `theta` | float | radians | The argument `theta` of the C function. | See the C API page for the limits. |
| `phase` | int | none | The argument `phase` of the C function. | See the C API page for the limits. |

**Result:** A `tuple`: the orthonormal associated Legendre function of degree `l` and order `m` and its derivative with respect to `theta` at the angle `theta` in radians.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(tuple(round(v, 6) for v in op.assoc_legendre_p_orthonormal_with_dtheta(3, 1, 0.8, 0)))
```

Output:

```text
(-0.330829, 0.837376)
```

**Method:** The function calls the C library of this package.

### `assoc_legendre_p_schmidt`

**In plain words:** Gives the Schmidt semi-normalised associated Legendre function of degree `l` and order `m` at `x` in [-1, 1].

**Call:** `assoc_legendre_p_schmidt(l: int, m: int, x: float, phase: int)`

`assoc_legendre_p_schmidt_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | int | none | The argument `l` of the C function. | See the C API page for the limits. |
| `m` | int | none | The argument `m` of the C function. | See the C API page for the limits. |
| `x` | float | none | The argument `x` of the C function. | See the C API page for the limits. |
| `phase` | int | none | The argument `phase` of the C function. | See the C API page for the limits. |

**Result:** A `float`: the Schmidt semi-normalised associated Legendre function of degree `l` and order `m` at `x` in [-1, 1].

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(round(op.assoc_legendre_p_schmidt(3, 1, 0.5, 0), 6))
```

Output:

```text
-0.132583
```

**Method:** The function calls the C library of this package.

### `assoc_legendre_p_schmidt_with_dtheta`

**In plain words:** Gives the Schmidt semi-normalised associated Legendre function of degree `l` and order `m` and its derivative with respect to `theta` at the angle `theta` in radians.

**Call:** `assoc_legendre_p_schmidt_with_dtheta(l: int, m: int, theta: float, phase: int)`

`assoc_legendre_p_schmidt_with_dtheta_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | int | none | The argument `l` of the C function. | See the C API page for the limits. |
| `m` | int | none | The argument `m` of the C function. | See the C API page for the limits. |
| `theta` | float | radians | The argument `theta` of the C function. | See the C API page for the limits. |
| `phase` | int | none | The argument `phase` of the C function. | See the C API page for the limits. |

**Result:** A `tuple`: the Schmidt semi-normalised associated Legendre function of degree `l` and order `m` and its derivative with respect to `theta` at the angle `theta` in radians.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(tuple(round(v, 6) for v in op.assoc_legendre_p_schmidt_with_dtheta(3, 1, 0.8, 0)))
```

Output:

```text
(-0.626866, 1.586687)
```

**Method:** The function calls the C library of this package.

### `complex_spherical_harmonic`

**In plain words:** Gives the complex spherical harmonic of degree `l` and order `m` at the polar angle `theta` and the azimuth `phi`, both in radians.

**Call:** `complex_spherical_harmonic(l: int, m: int, theta: float, phi: float, phase: int)`

`complex_spherical_harmonic_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | int | none | The argument `l` of the C function. | See the C API page for the limits. |
| `m` | int | none | The argument `m` of the C function. | See the C API page for the limits. |
| `theta` | float | radians | The argument `theta` of the C function. | See the C API page for the limits. |
| `phi` | float | radians | The argument `phi` of the C function. | See the C API page for the limits. |
| `phase` | int | none | The argument `phase` of the C function. | See the C API page for the limits. |

**Result:** A `tuple`: the complex spherical harmonic of degree `l` and order `m` at the polar angle `theta` and the azimuth `phi`, both in radians.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(tuple(round(v, 6) for v in op.complex_spherical_harmonic(2, 1, 0.8, 0.3, 0)))
```

Output:

```text
(-0.368864, -0.114103)
```

**Method:** The function calls the C library of this package.

### `real_spherical_harmonic`

**In plain words:** Gives the real spherical harmonic of degree `l` and order `m` at the polar angle `theta` and the azimuth `phi`, both in radians.

**Call:** `real_spherical_harmonic(l: int, m: int, theta: float, phi: float, phase: int)`

`real_spherical_harmonic_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | int | none | The argument `l` of the C function. | See the C API page for the limits. |
| `m` | int | none | The argument `m` of the C function. | See the C API page for the limits. |
| `theta` | float | radians | The argument `theta` of the C function. | See the C API page for the limits. |
| `phi` | float | radians | The argument `phi` of the C function. | See the C API page for the limits. |
| `phase` | int | none | The argument `phase` of the C function. | See the C API page for the limits. |

**Result:** A `float`: the real spherical harmonic of degree `l` and order `m` at the polar angle `theta` and the azimuth `phi`, both in radians.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(round(op.real_spherical_harmonic(2, 1, 0.8, 0.3, 0), 6))
```

Output:

```text
-0.521653
```

**Method:** The function calls the C library of this package.

### `zernike_radial`

**In plain words:** Gives the radial part of the Zernike polynomial of radial order `n` and azimuthal order `m` at `rho` in [0, 1].

**Call:** `zernike_radial(n: int, m: int, rho: float)`

`zernike_radial_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The argument `n` of the C function. | See the C API page for the limits. |
| `m` | int | none | The argument `m` of the C function. | See the C API page for the limits. |
| `rho` | float | none | The argument `rho` of the C function. | See the C API page for the limits. |

**Result:** A `float`: the radial part of the Zernike polynomial of radial order `n` and azimuthal order `m` at `rho` in [0, 1].

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(round(op.zernike_radial(4, 2, 0.5), 6))
```

Output:

```text
-0.5
```

**Method:** The function calls the C library of this package.

### `zernike_radial_with_derivative`

**In plain words:** Gives the radial part of the Zernike polynomial and its derivative with respect to `rho`.

**Call:** `zernike_radial_with_derivative(n: int, m: int, rho: float)`

`zernike_radial_with_derivative_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The argument `n` of the C function. | See the C API page for the limits. |
| `m` | int | none | The argument `m` of the C function. | See the C API page for the limits. |
| `rho` | float | none | The argument `rho` of the C function. | See the C API page for the limits. |

**Result:** A `tuple`: the radial part of the Zernike polynomial and its derivative with respect to `rho`.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(tuple(round(v, 6) for v in op.zernike_radial_with_derivative(4, 2, 0.5)))
```

Output:

```text
(-0.5, -1.0)
```

**Method:** The function calls the C library of this package.

### `zernike`

**In plain words:** Gives the Zernike polynomial of radial order `n` and azimuthal order `m` at the point (`rho`, `theta`) of the unit disc.

**Call:** `zernike(n: int, m: int, rho: float, theta: float, norm: int)`

`zernike_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The argument `n` of the C function. | See the C API page for the limits. |
| `m` | int | none | The argument `m` of the C function. | See the C API page for the limits. |
| `rho` | float | none | The argument `rho` of the C function. | See the C API page for the limits. |
| `theta` | float | radians | The argument `theta` of the C function. | See the C API page for the limits. |
| `norm` | int | none | The argument `norm` of the C function. | See the C API page for the limits. |

**Result:** A `float`: the Zernike polynomial of radial order `n` and azimuthal order `m` at the point (`rho`, `theta`) of the unit disc.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(round(op.zernike(4, 2, 0.5, 0.3, 0), 6))
```

Output:

```text
-0.412668
```

**Method:** The function calls the C library of this package.

### `zernike_with_gradient`

**In plain words:** Gives the Zernike polynomial and its derivatives with respect to `x` and `y` at a point of the unit disc.

**Call:** `zernike_with_gradient(n: int, m: int, x: float, y: float, norm: int)`

`zernike_with_gradient_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The argument `n` of the C function. | See the C API page for the limits. |
| `m` | int | none | The argument `m` of the C function. | See the C API page for the limits. |
| `x` | float | none | The argument `x` of the C function. | See the C API page for the limits. |
| `y` | float | none | The argument `y` of the C function. | See the C API page for the limits. |
| `norm` | int | none | The argument `norm` of the C function. | See the C API page for the limits. |

**Result:** A `tuple`: the Zernike polynomial and its derivatives with respect to `x` and `y` at a point of the unit disc.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(tuple(round(v, 6) for v in op.zernike_with_gradient(4, 2, 0.3, 0.2, 0)))
```

Output:

```text
(-0.124, -1.368, 1.072)
```

**Method:** The function calls the C library of this package.

### `zernike_wavefront`

**In plain words:** Gives the wavefront of a list of Zernike coefficients at the point (`rho`, `theta`) of the unit disc.

**Call:** `zernike_wavefront(coeffs: Sequence[float], order: int, norm: int, rho: float, theta: float)`

`zernike_wavefront_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | sequence of floats | none | The argument `coeffs` of the C function. | See the C API page for the limits. |
| `order` | int | none | The argument `order` of the C function. | See the C API page for the limits. |
| `norm` | int | none | The argument `norm` of the C function. | See the C API page for the limits. |
| `rho` | float | none | The argument `rho` of the C function. | See the C API page for the limits. |
| `theta` | float | radians | The argument `theta` of the C function. | See the C API page for the limits. |

**Result:** A `float`: the wavefront of a list of Zernike coefficients at the point (`rho`, `theta`) of the unit disc.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(round(op.zernike_wavefront([0.1, 0.2, 0.3, 0.4], 0, 0, 0.5, 0.3), 6))
```

Output:

```text
0.329317
```

**Method:** The function calls the C library of this package.

### `zernike_wavefront_with_gradient`

**In plain words:** Gives the wavefront of a list of Zernike coefficients and its derivatives with respect to `x` and `y`.

**Call:** `zernike_wavefront_with_gradient(coeffs: Sequence[float], order: int, norm: int, x: float, y: float)`

`zernike_wavefront_with_gradient_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | sequence of floats | none | The argument `coeffs` of the C function. | See the C API page for the limits. |
| `order` | int | none | The argument `order` of the C function. | See the C API page for the limits. |
| `norm` | int | none | The argument `norm` of the C function. | See the C API page for the limits. |
| `x` | float | none | The argument `x` of the C function. | See the C API page for the limits. |
| `y` | float | none | The argument `y` of the C function. | See the C API page for the limits. |

**Result:** A `tuple`: the wavefront of a list of Zernike coefficients and its derivatives with respect to `x` and `y`.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(
    tuple(
        round(v, 6)
        for v in op.zernike_wavefront_with_gradient([0.1, 0.2, 0.3, 0.4], 0, 0, 0.3, 0.2)
    )
)
```

Output:

```text
(0.278, 0.46, 0.44)
```

**Method:** The function calls the C library of this package.

### `zernike_rms`

**In plain words:** Gives the root mean square of the wavefront without the piston term.

**Call:** `zernike_rms(coeffs: Sequence[float], order: int, norm: int)`

`zernike_rms_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | sequence of floats | none | The argument `coeffs` of the C function. | See the C API page for the limits. |
| `order` | int | none | The argument `order` of the C function. | See the C API page for the limits. |
| `norm` | int | none | The argument `norm` of the C function. | See the C API page for the limits. |

**Result:** A `float`: the root mean square of the wavefront without the piston term.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(round(op.zernike_rms([0.1, 0.2, 0.3, 0.4], 0, 0), 6))
```

Output:

```text
0.243242
```

**Method:** The function calls the C library of this package.

### `zernike_rms_total`

**In plain words:** Gives the root mean square of the wavefront with the piston term.

**Call:** `zernike_rms_total(coeffs: Sequence[float], order: int, norm: int)`

`zernike_rms_total_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | sequence of floats | none | The argument `coeffs` of the C function. | See the C API page for the limits. |
| `order` | int | none | The argument `order` of the C function. | See the C API page for the limits. |
| `norm` | int | none | The argument `norm` of the C function. | See the C API page for the limits. |

**Result:** A `float`: the root mean square of the wavefront with the piston term.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(round(op.zernike_rms_total([0.1, 0.2, 0.3, 0.4], 0, 0), 6))
```

Output:

```text
0.262996
```

**Method:** The function calls the C library of this package.

### `assoc_legendre_p_all`

**In plain words:** Gives all associated Legendre functions of degree 0 to `lmax` and order 0 up to the degree, at `x` in [-1, 1].

**Call:** `assoc_legendre_p_all(lmax: int, x: float, phase: int)`

`assoc_legendre_p_all_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lmax` | int | none | The argument `lmax` of the C function. | See the C API page for the limits. |
| `x` | float | none | The argument `x` of the C function. | See the C API page for the limits. |
| `phase` | int | none | The argument `phase` of the C function. | See the C API page for the limits. |

**Result:** A `list` of `float`: all associated Legendre functions of degree 0 to `lmax` and order 0 up to the degree, at `x` in [-1, 1].

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print([round(v, 6) for v in op.assoc_legendre_p_all(2, 0.5, 0)])
```

Output:

```text
[1.0, 0.5, -0.866025, -0.125, -1.299038, 2.25]
```

**Method:** The function calls the C library of this package.

### `assoc_legendre_p_orthonormal_all`

**In plain words:** Gives all orthonormal associated Legendre functions of degree 0 to `lmax` and order 0 up to the degree, at `x` in [-1, 1].

**Call:** `assoc_legendre_p_orthonormal_all(lmax: int, x: float, phase: int)`

`assoc_legendre_p_orthonormal_all_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lmax` | int | none | The argument `lmax` of the C function. | See the C API page for the limits. |
| `x` | float | none | The argument `x` of the C function. | See the C API page for the limits. |
| `phase` | int | none | The argument `phase` of the C function. | See the C API page for the limits. |

**Result:** A `list` of `float`: all orthonormal associated Legendre functions of degree 0 to `lmax` and order 0 up to the degree, at `x` in [-1, 1].

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print([round(v, 6) for v in op.assoc_legendre_p_orthonormal_all(2, 0.5, 0)])
```

Output:

```text
[0.282095, 0.244301, -0.299207, -0.078848, -0.334523, 0.289706]
```

**Method:** The function calls the C library of this package.

### `assoc_legendre_p_schmidt_all`

**In plain words:** Gives all Schmidt semi-normalised associated Legendre functions of degree 0 to `lmax` and order 0 up to the degree, at `x` in [-1, 1].

**Call:** `assoc_legendre_p_schmidt_all(lmax: int, x: float, phase: int)`

`assoc_legendre_p_schmidt_all_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lmax` | int | none | The argument `lmax` of the C function. | See the C API page for the limits. |
| `x` | float | none | The argument `x` of the C function. | See the C API page for the limits. |
| `phase` | int | none | The argument `phase` of the C function. | See the C API page for the limits. |

**Result:** A `list` of `float`: all Schmidt semi-normalised associated Legendre functions of degree 0 to `lmax` and order 0 up to the degree, at `x` in [-1, 1].

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print([round(v, 6) for v in op.assoc_legendre_p_schmidt_all(2, 0.5, 0)])
```

Output:

```text
[1.0, 0.5, -0.866025, -0.125, -0.75, 0.649519]
```

**Method:** The function calls the C library of this package.

### `zernike_fit`

**In plain words:** Gives the Zernike coefficients that fit the values at the points (`xs`, `ys`) by least squares.

**Call:** `zernike_fit(order: int, norm: int, xs: Sequence[float], ys: Sequence[float], values: Sequence[float], ncoeffs: int)`

`zernike_fit_f32` takes the same arguments and returns the same kinds of result. It rounds the inputs and the result to f32.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | int | none | The argument `order` of the C function. | See the C API page for the limits. |
| `norm` | int | none | The argument `norm` of the C function. | See the C API page for the limits. |
| `xs` | sequence of floats | none | The argument `xs` of the C function. | See the C API page for the limits. |
| `ys` | sequence of floats | none | The argument `ys` of the C function. | See the C API page for the limits. |
| `values` | sequence of floats | none | The argument `values` of the C function. | See the C API page for the limits. |
| `ncoeffs` | int | none | The argument `ncoeffs` of the C function. | See the C API page for the limits. |

**Result:** A `list` of `float`: the Zernike coefficients that fit the values at the points (`xs`, `ys`) by least squares.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(
    [
        round(v, 6)
        for v in op.zernike_fit(
            0,
            0,
            [0.0, 0.5, -0.5, 0.0, 0.3, -0.3],
            [0.0, 0.0, 0.0, 0.5, 0.3, -0.3],
            [0.1, 0.3, -0.2, 0.2, 0.4, -0.1],
            3,
        )
    ]
)
```

Output:

```text
[0.095683, 0.251799, 0.521583]
```

**Method:** The function calls the C library of this package.

### `zernike_osa_to_nm`

**In plain words:** Gives the radial order and the azimuthal order of the OSA/ANSI index `j`.

**Call:** `zernike_osa_to_nm(j: int)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `j` | int | none | The argument `j` of the C function. | See the C API page for the limits. |

**Result:** A `tuple`: the radial order and the azimuthal order of the OSA/ANSI index `j`.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(tuple(round(v, 6) for v in op.zernike_osa_to_nm(5)))
```

Output:

```text
(2, 2)
```

**Method:** The function calls the C library of this package.

### `zernike_noll_to_nm`

**In plain words:** Gives the radial order and the azimuthal order of the Noll index `j`.

**Call:** `zernike_noll_to_nm(j: int)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `j` | int | none | The argument `j` of the C function. | See the C API page for the limits. |

**Result:** A `tuple`: the radial order and the azimuthal order of the Noll index `j`.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(tuple(round(v, 6) for v in op.zernike_noll_to_nm(5)))
```

Output:

```text
(2, -2)
```

**Method:** The function calls the C library of this package.

### `zernike_nm_to_osa`

**In plain words:** Gives the OSA/ANSI index of the radial order `n` and the azimuthal order `m`.

**Call:** `zernike_nm_to_osa(n: int, m: int)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The argument `n` of the C function. | See the C API page for the limits. |
| `m` | int | none | The argument `m` of the C function. | See the C API page for the limits. |

**Result:** An `int`: the OSA/ANSI index of the radial order `n` and the azimuthal order `m`.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(op.zernike_nm_to_osa(2, 0))
```

Output:

```text
4
```

**Method:** The function calls the C library of this package.

### `zernike_nm_to_noll`

**In plain words:** Gives the Noll index of the radial order `n` and the azimuthal order `m`.

**Call:** `zernike_nm_to_noll(n: int, m: int)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | none | The argument `n` of the C function. | See the C API page for the limits. |
| `m` | int | none | The argument `m` of the C function. | See the C API page for the limits. |

**Result:** An `int`: the Noll index of the radial order `n` and the azimuthal order `m`.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(op.zernike_nm_to_noll(2, 0))
```

Output:

```text
4
```

**Method:** The function calls the C library of this package.

### `zernike_fit_work_len`

**In plain words:** Gives the length of the work space that the fit needs for `ncoeffs` coefficients.

**Call:** `zernike_fit_work_len(ncoeffs: int)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ncoeffs` | int | none | The argument `ncoeffs` of the C function. | See the C API page for the limits. |

**Result:** An `int`: the length of the work space that the fit needs for `ncoeffs` coefficients.

**Errors:**

- `InvalidInputError` (base `OrthopolyError`, then `Exception`): An input is outside its limits, for example `x` outside [-1, 1] or `m` above `l`. Pass inputs in range.
- `TypeError` (built in): An argument has the wrong type. Pass numbers.

**Example:**

```python
import pyrmathorthopoly as op

print(op.zernike_fit_work_len(6))
```

Output:

```text
49
```

**Method:** The function calls the C library of this package.

## Errors

The library errors are subclasses of `OrthopolyError`, which is a subclass of `Exception`. Catch `OrthopolyError` to catch all of them.

- `InvalidInputError`: an input is not finite or not in its range.
- `OrderTooLargeError`: an order, index or length is more than 1,048,576.
- `LengthMismatchError`: paired lengths do not agree.
- `EmptySliceError`: a necessary list is empty or a count is 0.
- `NoConvergenceError`: an iteration or numerical result fails.
- `UnknownFamilyError`: a family code is not known.

These errors are not subclasses of `OrthopolyError`:

- `BatchLengthError` (a `ValueError`): `xs` and `out` have different lengths.
- `ValueError`: a count is negative or too large.
- `TypeError`: an argument has an incorrect type.
- `LibraryNotFoundError` (an `OSError`): a source checkout cannot load its library. A wheel does not raise it.

An `OrthopolyError` has these attributes:

- `status` (int) and `status_name` (str): the kind of error.
- `name` (str): the name of the input that is wrong.
- `reason` (str): why the input is wrong.
- `value` and `limit` (int): the value that you gave and the limit. `found` and `expected` are other names for them.
- `family` (int): the family code, for family calls. Otherwise 0.
- `lane` (int or `None`, compiled module only): the index of the bad point in a batch call.

This program catches the errors and prints the attributes:

```python
import pyrmathorthopoly as op

for call in (
    lambda: op.legendre_p(2, float("nan")),
    lambda: op.legendre_p(2**20 + 1, 0.5),
    lambda: op.stieltjes([1.0, 2.0], [1.0], 1),
    lambda: op.legendre_p(-1, 0.5),
):
    try:
        call()
    except op.OrthopolyError as error:
        print(
            type(error).__name__,
            error.status_name,
            error.name,
            error.value,
            error.limit,
            error.found,
            error.expected,
        )
    except ValueError as error:
        print("ValueError", error)
```

Output:

```text
InvalidInputError invalid_input x 0 0 0 0
OrderTooLargeError order_too_large n 1048577 1048576 1048577 1048576
LengthMismatchError length_mismatch weights 1 2 1 2
ValueError n and length must be nonnegative integers representable as size_t
```

## Number types

Use the same function name for each supported input type. Python `float` inputs
use double precision and give the same bits as before. Python `int` and
`fractions.Fraction` inputs use the ratio form. A float beside an integer or a
fraction uses double precision; every integer must fit exactly in a float.
`2**53 + 1` raises an error instead of losing a bit. `bool` is refused.

When all real inputs are `numpy.float32`, the function uses single precision.
The package does not import numpy. The existing `_f32` names also accept Python
floats and round them to single precision. A finite input above that range raises
`ValueError`. Orders, lengths and enum codes remain integers.

```python
from fractions import Fraction
import pyrmathorthopoly as op

print(op.legendre_p(2, 0.5))
print(op.legendre_p(2, 1))
print(op.legendre_p(2, Fraction(1, 2)))
print(op.legendre_p_f32(2, 0.5))
```

Output:

```text
-0.125
1.0
-0.125
-0.125
```

With numpy already imported, `op.legendre_p(2, numpy.float32(0.5))` also returns
`-0.125`. Rounded forms return Python floats, tuples or lists as before. No exact
result form is currently listed in the shared catalog; an exact result form would
return `fractions.Fraction`. `Fraction(1, 0)` raises `ZeroDivisionError` before a
library call. Ratio components must fit signed 64-bit integers.

Lists and structures keep the float forms that their existing binding can carry.
The table below names the unavailable forms and their reasons. Batch calls need
contiguous one-dimensional buffers, with format `d` for double precision and `f`
for single precision.

Shape parameter limits:

- Laguerre and Jacobi need `alpha > -1`. Jacobi also needs `beta > -1`.
- Gegenbauer needs `lam > -1/2` and `lam != 0`.

<!-- BEGIN NUMBER FORM EXCEPTIONS -->
Forms absent from the catalog or this binding:

| Function | Form | Reason |
| --- | --- | --- |
| `assoc_legendre_p_all` | ratio | Shared catalog marks this form absent. |
| `assoc_legendre_p_all` | integer | Shared catalog marks this form absent. |
| `assoc_legendre_p_orthonormal_all` | ratio | Shared catalog marks this form absent. |
| `assoc_legendre_p_orthonormal_all` | integer | Shared catalog marks this form absent. |
| `assoc_legendre_p_schmidt_all` | ratio | Shared catalog marks this form absent. |
| `assoc_legendre_p_schmidt_all` | integer | Shared catalog marks this form absent. |
| `eval_batch` | f32 | No matching C binding; the compiled backend may provide this operation. |
| `eval_batch` | ratio | Shared catalog marks this form absent. |
| `eval_batch` | integer | Shared catalog marks this form absent. |
| `chebyshev_series_batch` | f32 | No matching C binding; the compiled backend may provide this operation. |
| `chebyshev_series_batch` | ratio | No matching C binding; the compiled backend may provide this operation. |
| `chebyshev_series_batch` | integer | No matching C binding; the compiled backend may provide this operation. |
| `legendre_series_batch` | f32 | No matching C binding; the compiled backend may provide this operation. |
| `legendre_series_batch` | ratio | No matching C binding; the compiled backend may provide this operation. |
| `legendre_series_batch` | integer | No matching C binding; the compiled backend may provide this operation. |
| `batch_kernel` | f32 | Shared catalog marks this form absent. |
| `batch_kernel` | ratio | Shared catalog marks this form absent. |
| `batch_kernel` | integer | Shared catalog marks this form absent. |
| `chebyshev_t_all` | ratio | Shared catalog marks this form absent. |
| `chebyshev_t_all` | integer | Shared catalog marks this form absent. |
| `chebyshev_u_all` | ratio | Shared catalog marks this form absent. |
| `chebyshev_u_all` | integer | Shared catalog marks this form absent. |
| `stieltjes` | ratio | Shared catalog marks this form absent. |
| `stieltjes` | integer | Shared catalog marks this form absent. |
| `lanczos` | ratio | Shared catalog marks this form absent. |
| `lanczos` | integer | Shared catalog marks this form absent. |
| `gauss_chebyshev_t` | ratio | Shared catalog marks this form absent. |
| `gauss_chebyshev_t` | integer | Shared catalog marks this form absent. |
| `gauss_chebyshev_u` | ratio | Shared catalog marks this form absent. |
| `gauss_chebyshev_u` | integer | Shared catalog marks this form absent. |
| `gauss_hermite` | ratio | Shared catalog marks this form absent. |
| `gauss_hermite` | integer | Shared catalog marks this form absent. |
| `gauss_hermite_e` | ratio | Shared catalog marks this form absent. |
| `gauss_hermite_e` | integer | Shared catalog marks this form absent. |
| `gauss_laguerre` | ratio | Shared catalog marks this form absent. |
| `gauss_laguerre` | integer | Shared catalog marks this form absent. |
| `gauss_gen_laguerre` | ratio | Shared catalog marks this form absent. |
| `gauss_gen_laguerre` | integer | Shared catalog marks this form absent. |
| `gauss_gegenbauer` | ratio | Shared catalog marks this form absent. |
| `gauss_gegenbauer` | integer | Shared catalog marks this form absent. |
| `gauss_jacobi` | ratio | Shared catalog marks this form absent. |
| `gauss_jacobi` | integer | Shared catalog marks this form absent. |
| `gauss_legendre` | ratio | Shared catalog marks this form absent. |
| `gauss_legendre` | integer | Shared catalog marks this form absent. |
| `gauss_lobatto_legendre` | ratio | Shared catalog marks this form absent. |
| `gauss_lobatto_legendre` | integer | Shared catalog marks this form absent. |
| `gauss_radau_legendre` | ratio | Shared catalog marks this form absent. |
| `gauss_radau_legendre` | integer | Shared catalog marks this form absent. |
| `gegenbauer_c_all` | ratio | Shared catalog marks this form absent. |
| `gegenbauer_c_all` | integer | Shared catalog marks this form absent. |
| `gauss_from_recurrence` | ratio | Shared catalog marks this form absent. |
| `gauss_from_recurrence` | integer | Shared catalog marks this form absent. |
| `hermite_h_all` | ratio | Shared catalog marks this form absent. |
| `hermite_h_all` | integer | Shared catalog marks this form absent. |
| `hermite_he_all` | ratio | Shared catalog marks this form absent. |
| `hermite_he_all` | integer | Shared catalog marks this form absent. |
| `jacobi_p_all` | ratio | Shared catalog marks this form absent. |
| `jacobi_p_all` | integer | Shared catalog marks this form absent. |
| `laguerre_l_all` | ratio | Shared catalog marks this form absent. |
| `laguerre_l_all` | integer | Shared catalog marks this form absent. |
| `gen_laguerre_l_all` | ratio | Shared catalog marks this form absent. |
| `gen_laguerre_l_all` | integer | Shared catalog marks this form absent. |
| `legendre_p_all` | ratio | Shared catalog marks this form absent. |
| `legendre_p_all` | integer | Shared catalog marks this form absent. |
| `recurrence_coefficients` | ratio | Shared catalog marks this form absent. |
| `recurrence_coefficients` | integer | Shared catalog marks this form absent. |
| `recurrence_table` | ratio | Shared catalog marks this form absent. |
| `recurrence_table` | integer | Shared catalog marks this form absent. |
| `chebyshev_series` | ratio | The C binding has no matching adapter; list or structured inputs need caller conversion storage and the library allocates none. |
| `chebyshev_series` | integer | The C binding has no matching adapter; list or structured inputs need caller conversion storage and the library allocates none. |
| `legendre_series` | ratio | The C binding has no matching adapter; list or structured inputs need caller conversion storage and the library allocates none. |
| `legendre_series` | integer | The C binding has no matching adapter; list or structured inputs need caller conversion storage and the library allocates none. |
| `zernike_osa_to_nm` | f32 | Shared catalog marks this form absent. |
| `zernike_osa_to_nm` | ratio | Shared catalog marks this form absent. |
| `zernike_osa_to_nm` | integer | Shared catalog marks this form absent. |
| `zernike_nm_to_osa` | f32 | Shared catalog marks this form absent. |
| `zernike_nm_to_osa` | ratio | Shared catalog marks this form absent. |
| `zernike_nm_to_osa` | integer | Shared catalog marks this form absent. |
| `zernike_noll_to_nm` | f32 | Shared catalog marks this form absent. |
| `zernike_noll_to_nm` | ratio | Shared catalog marks this form absent. |
| `zernike_noll_to_nm` | integer | Shared catalog marks this form absent. |
| `zernike_nm_to_noll` | f32 | Shared catalog marks this form absent. |
| `zernike_nm_to_noll` | ratio | Shared catalog marks this form absent. |
| `zernike_nm_to_noll` | integer | Shared catalog marks this form absent. |
| `zernike_wavefront` | ratio | The C binding has no matching adapter; list or structured inputs need caller conversion storage and the library allocates none. |
| `zernike_wavefront` | integer | The C binding has no matching adapter; list or structured inputs need caller conversion storage and the library allocates none. |
| `zernike_wavefront_with_gradient` | ratio | The C binding has no matching adapter; list or structured inputs need caller conversion storage and the library allocates none. |
| `zernike_wavefront_with_gradient` | integer | The C binding has no matching adapter; list or structured inputs need caller conversion storage and the library allocates none. |
| `zernike_fit_work_len` | f32 | Shared catalog marks this form absent. |
| `zernike_fit_work_len` | ratio | Shared catalog marks this form absent. |
| `zernike_fit_work_len` | integer | Shared catalog marks this form absent. |
| `zernike_fit` | ratio | Shared catalog marks this form absent. |
| `zernike_fit` | integer | Shared catalog marks this form absent. |
| `zernike_rms` | ratio | The C binding has no matching adapter; list or structured inputs need caller conversion storage and the library allocates none. |
| `zernike_rms` | integer | The C binding has no matching adapter; list or structured inputs need caller conversion storage and the library allocates none. |
| `zernike_rms_total` | ratio | The C binding has no matching adapter; list or structured inputs need caller conversion storage and the library allocates none. |
| `zernike_rms_total` | integer | The C binding has no matching adapter; list or structured inputs need caller conversion storage and the library allocates none. |
<!-- END NUMBER FORM EXCEPTIONS -->

## Accuracy

The Rust core is compared with reference values that were calculated with mpmath at 60 digits, and with scipy or a second formula. The [validation report](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/validation-report.json) lists each routine that has reference rows, for f64 and f32.

Each error in the report is a scaled error: the difference from the reference, divided by a size that the report defines. The largest scaled error is 9831.0 for f64 (routine `gauss_radau_legendre`) and 883.0 for f32 (routine `gauss_radau_legendre`). Do not read these as absolute errors. Measured coverage is not a promise of accuracy for each accepted input.

The Python package calls the same Rust core. The tests compare the results of the package with those of the core bit for bit.

## Rust core

The package calls the Rust crate [`ricemath-orthopoly`](https://crates.io/crates/ricemath-orthopoly). The wheel holds a compiled module.

Not in this language: chebyshev_t_u, chebyshev_t_propagate, chebyshev_t_with_derivative_u, chebyshev_t_with_derivative_propagate, chebyshev_u_with_derivative_u, chebyshev_u_with_derivative_propagate, gegenbauer_c_u, gegenbauer_c_propagate, gegenbauer_c_with_derivative_u, gegenbauer_c_with_derivative_propagate, hermite_h_u, hermite_h_propagate, hermite_h_with_derivative_u, hermite_h_with_derivative_propagate, hermite_he_u, hermite_he_propagate, hermite_he_with_derivative_u, hermite_he_with_derivative_propagate, jacobi_p_u, jacobi_p_propagate, jacobi_p_with_derivative_u, jacobi_p_with_derivative_propagate, laguerre_l_u, laguerre_l_propagate, laguerre_l_with_derivative_u, laguerre_l_with_derivative_propagate, gen_laguerre_l_u, gen_laguerre_l_propagate, gen_laguerre_l_with_derivative_u, gen_laguerre_l_with_derivative_propagate, legendre_p_u, legendre_p_propagate, legendre_p_with_derivative_u, legendre_p_with_derivative_propagate

## Release notes

### Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### Python 0.1.1 (2026-12-13)

- First Python release: the package `pyrmathorthopoly` on PyPI. It calls the Rust core, so it gives the same results as the Rust crate.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-orthopoly/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-orthopoly/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
