# pyrmathorthopoly

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#vb)

This library does two jobs with special families of curves called orthogonal polynomials. First, it gives you the values of those curves at any point. Second, it gives you short lists of points and factors, called Gauss rules, to find the area under a curve. Engineers, scientists and data analysts use it when they must integrate or fit a smooth curve and do not want to compute it at thousands of points. For example, suppose each computation of your curve takes a long time. A Gauss rule with 5 points lets you compute the curve only 5 times, multiply each result by its factor and add them. For a smooth curve, the sum is very close to the true area. The library works on small devices, makes no memory requests and gives the same result on every platform.

Words to know:

- **polynomial**: A sum of powers of a number, such as 1 + 2x + 3x squared.
- **order**: The highest power in a polynomial; also the position of a polynomial in its family.
- **orthogonal polynomials**: A family of polynomials that do not overlap in a special sense, one for each order.
- **family**: A set of polynomials with one rule, for example the Legendre family.
- **weight**: A function that says how much each point counts in an integral; also the factor in a Gauss rule.
- **derivative**: The slope of a curve at a point.
- **recurrence**: A rule that gives each polynomial from the two before it.
- **monic**: A form of a polynomial where the highest power has the factor 1.
- **quadrature**: The calculation of an area under a curve by a sum of a few values.
- **Gauss rule**: A list of nodes and weights that gives a very good area for few points.
- **node**: A point where you compute your function in a Gauss rule.
- **Clenshaw summation**: A fast, stable way to add a series of polynomials.
- **Golub–Welsch method**: A way to find a Gauss rule from the eigenvalues of a small matrix.
- **Stieltjes procedure**: A way to find recurrence coefficients for a list of weighted points.
- **Lanczos method**: A second way to find these coefficients, which keeps more digits.
- **discrete measure**: A finite list of points, each with a mass.
- **NaN**: A value that means 'not a number'.

- **`float`**: a Python decimal number.
- **`NaN`**: A value that means 'not a number'.

## Install

```sh
pip install pyrmathorthopoly
```

You need Python 3.11 or newer.
Wheels are built for these platforms:

- Linux x86_64 (manylinux and musllinux).
- Linux aarch64 (manylinux).
- macOS x86_64 and arm64.
- Windows x64.

A wheel has no runtime dependency, and you do not need Rust.
Use this line to import the package:

```python
import pyrmathorthopoly as op
```

For more, read the [install guide](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/python-install.md) and the [wheel notes](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/python-wheels.md).

## Quick start

This program gets the value and the slope of a Legendre polynomial.
Then it finds the area under `x**2` from -1 to 1 with a 3-node Gauss-Legendre rule.

```python
import pyrmathorthopoly as op

value, slope = op.legendre_p_with_derivative(3, 0.5)
print(f"P_3(0.5) = {value}, slope = {slope:.4f}")

nodes, weights = op.gauss_legendre(3)
integral = sum(w * x * x for x, w in zip(nodes, weights))
print(f"Integral of x^2 = {integral:.12f}")
```

Output:

```text
P_3(0.5) = -0.4375, slope = 0.3750
Integral of x^2 = 0.666666666667
```

This program shows an error. The parameter `lam` of a Gegenbauer polynomial cannot be 0.

```python
import pyrmathorthopoly as op

try:
    op.gegenbauer_c(2, 0.0, 0.5)
except op.InvalidInputError as error:
    print(f"Invalid parameter: {error.name}")
    print(error)
```

Output:

```text
Invalid parameter: lambda
invalid_input: lambda must be finite, greater than -1/2 and not 0
```

## Functions

Each function has an `_f32` form, for example `legendre_p_f32`. It rounds inputs and results to f32.
The sections that follow explain each function.

**Polynomial values:**

- [`legendre_p`](#legendre_p): Tells you the value of the Legendre polynomial of order `n` at the point `x`.
- [`legendre_p_with_derivative`](#legendre_p_with_derivative): Tells you the value of the Legendre polynomial and its slope at the point `x`.
- [`legendre_p_all`](#legendre_p_all): Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one.
- [`chebyshev_t`](#chebyshev_t): Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`.
- [`chebyshev_t_with_derivative`](#chebyshev_t_with_derivative): Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`.
- [`chebyshev_t_all`](#chebyshev_t_all): Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one.
- [`chebyshev_u`](#chebyshev_u): Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`.
- [`chebyshev_u_with_derivative`](#chebyshev_u_with_derivative): Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`.
- [`chebyshev_u_all`](#chebyshev_u_all): Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one.
- [`hermite_h`](#hermite_h): Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`.
- [`hermite_h_with_derivative`](#hermite_h_with_derivative): Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`.
- [`hermite_h_all`](#hermite_h_all): Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one.
- [`hermite_he`](#hermite_he): Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`.
- [`hermite_he_with_derivative`](#hermite_he_with_derivative): Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`.
- [`hermite_he_all`](#hermite_he_all): Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one.
- [`laguerre_l`](#laguerre_l): Tells you the value of the Laguerre polynomial of order `n` at the point `x`.
- [`laguerre_l_with_derivative`](#laguerre_l_with_derivative): Tells you the value of the Laguerre polynomial and its slope at the point `x`.
- [`laguerre_l_all`](#laguerre_l_all): Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one.
- [`gen_laguerre_l`](#gen_laguerre_l): Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`.
- [`gen_laguerre_l_with_derivative`](#gen_laguerre_l_with_derivative): Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`.
- [`gen_laguerre_l_all`](#gen_laguerre_l_all): Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one.
- [`gegenbauer_c`](#gegenbauer_c): Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`.
- [`gegenbauer_c_with_derivative`](#gegenbauer_c_with_derivative): Tells you the value of the Gegenbauer polynomial and its slope at the point `x`.
- [`gegenbauer_c_all`](#gegenbauer_c_all): Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one.
- [`jacobi_p`](#jacobi_p): Tells you the value of the Jacobi polynomial of order `n` at the point `x`.
- [`jacobi_p_with_derivative`](#jacobi_p_with_derivative): Tells you the value of the Jacobi polynomial and its slope at the point `x`.
- [`jacobi_p_all`](#jacobi_p_all): Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one.

**Recurrence coefficients and families:**

- [`recurrence_coefficients`](#recurrence_coefficients): Tells you the two numbers that link order `k` of a family to the next order, in the monic form.
- [`recurrence_table`](#recurrence_table): Fills two lists with the recurrence coefficients of a family for many steps at once.
- [`stieltjes`](#stieltjes): Finds the recurrence coefficients of a list of weighted points.
- [`lanczos`](#lanczos): Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits.
- [`family_check`](#family_check): Tells you if the shape parameters of a family are allowed.
- [`family_support`](#family_support): Tells you the range where the weight of the family lives.
- [`family_is_symmetric`](#family_is_symmetric): Tells you if the polynomials of the family are mirror images about zero.

**Gauss rules:**

- [`gauss_legendre`](#gauss_legendre): Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1.
- [`gauss_chebyshev_t`](#gauss_chebyshev_t): Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends.
- [`gauss_chebyshev_u`](#gauss_chebyshev_u): Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends.
- [`gauss_lobatto_legendre`](#gauss_lobatto_legendre): Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes.
- [`gauss_radau_legendre`](#gauss_radau_legendre): Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node.
- [`gauss_hermite`](#gauss_hermite): Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form).
- [`gauss_hermite_e`](#gauss_hermite_e): Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form).
- [`gauss_laguerre`](#gauss_laguerre): Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast.
- [`gauss_gen_laguerre`](#gauss_gen_laguerre): Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`.
- [`gauss_gegenbauer`](#gauss_gegenbauer): Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`.
- [`gauss_jacobi`](#gauss_jacobi): Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`.
- [`gauss_from_recurrence`](#gauss_from_recurrence): Gives you a Gauss rule for your own weight, when you know its recurrence coefficients.

**Series sums:**

- [`chebyshev_series`](#chebyshev_series): Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one.
- [`legendre_series`](#legendre_series): Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one.

**Limits:**

- [`max_order`](#max_order): Tells you the largest order that the library accepts.

### `legendre_p`

- **In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

- **Call:** `def legendre_p(n: int, x: float) -> float`. The form `legendre_p_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
  | `x` | `float` | none | The point where you want the value. | Finite (not NaN, not infinite). Most uses take `x` from -1 to 1. |

- **Result:** `float`. No unit. The value of the polynomial or of the sum.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  print(f"{op.legendre_p(3, 0.5):.6f}")
  ```

  Output:

  ```text
  -0.437500
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `legendre_p_with_derivative`

- **In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `def legendre_p_with_derivative(n: int, x: float) -> tuple[float, float]`. The form `legendre_p_with_derivative_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
  | `x` | `float` | none | The point where you want the value. | Finite (not NaN, not infinite). Most uses take `x` from -1 to 1. |

- **Result:** `tuple[float, float]`. The value and the slope, in this order.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  value, slope = op.legendre_p_with_derivative(3, 0.5)
  print(f"value = {value:.6f}, slope = {slope:.6f}")
  ```

  Output:

  ```text
  value = -0.437500, slope = 0.375000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `legendre_p_all`

- **In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `def legendre_p_all(x: float, length: int) -> list[float]`. The form `legendre_p_all_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point where you want the values. | Finite (not NaN, not infinite). Most uses take `x` from -1 to 1. |
  | `length` | `int` | none | The number of orders. The list holds orders 0 to `length - 1`. | 1 to 1,048,577. |

- **Result:** `list[float]`. Entry `k` is the value for order `k`. The list has `length` entries.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `length` is 0. Pass `length` of 1 or more.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `length` is above 1,048,577 (1,048,576 for a table). Pass a smaller `length`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  values = op.legendre_p_all(0.5, 4)
  print([round(v, 6) for v in values])
  ```

  Output:

  ```text
  [1.0, 0.5, -0.125, -0.4375]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_t`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

- **Call:** `def chebyshev_t(n: int, x: float) -> float`. The form `chebyshev_t_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
  | `x` | `float` | none | The point where you want the value. | Finite (not NaN, not infinite). Most uses take `x` from -1 to 1. |

- **Result:** `float`. No unit. The value of the polynomial or of the sum.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  print(f"{op.chebyshev_t(4, 0.5):.6f}")
  ```

  Output:

  ```text
  -0.500000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_t_with_derivative`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `def chebyshev_t_with_derivative(n: int, x: float) -> tuple[float, float]`. The form `chebyshev_t_with_derivative_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
  | `x` | `float` | none | The point where you want the value. | Finite (not NaN, not infinite). Most uses take `x` from -1 to 1. |

- **Result:** `tuple[float, float]`. The value and the slope, in this order.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  value, slope = op.chebyshev_t_with_derivative(4, 0.5)
  print(f"value = {value:.6f}, slope = {slope:.6f}")
  ```

  Output:

  ```text
  value = -0.500000, slope = -4.000000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_t_all`

- **In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `def chebyshev_t_all(x: float, length: int) -> list[float]`. The form `chebyshev_t_all_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point where you want the values. | Finite (not NaN, not infinite). Most uses take `x` from -1 to 1. |
  | `length` | `int` | none | The number of orders. The list holds orders 0 to `length - 1`. | 1 to 1,048,577. |

- **Result:** `list[float]`. Entry `k` is the value for order `k`. The list has `length` entries.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `length` is 0. Pass `length` of 1 or more.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `length` is above 1,048,577 (1,048,576 for a table). Pass a smaller `length`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  values = op.chebyshev_t_all(0.5, 4)
  print([round(v, 6) for v in values])
  ```

  Output:

  ```text
  [1.0, 0.5, -0.5, -1.0]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_u`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

- **Call:** `def chebyshev_u(n: int, x: float) -> float`. The form `chebyshev_u_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
  | `x` | `float` | none | The point where you want the value. | Finite (not NaN, not infinite). Most uses take `x` from -1 to 1. |

- **Result:** `float`. No unit. The value of the polynomial or of the sum.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  print(f"{op.chebyshev_u(4, 0.5):.6f}")
  ```

  Output:

  ```text
  -1.000000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_u_with_derivative`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `def chebyshev_u_with_derivative(n: int, x: float) -> tuple[float, float]`. The form `chebyshev_u_with_derivative_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
  | `x` | `float` | none | The point where you want the value. | Finite (not NaN, not infinite). Most uses take `x` from -1 to 1. |

- **Result:** `tuple[float, float]`. The value and the slope, in this order.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  value, slope = op.chebyshev_u_with_derivative(4, 0.5)
  print(f"value = {value:.6f}, slope = {slope:.6f}")
  ```

  Output:

  ```text
  value = -1.000000, slope = -4.000000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_u_all`

- **In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `def chebyshev_u_all(x: float, length: int) -> list[float]`. The form `chebyshev_u_all_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point where you want the values. | Finite (not NaN, not infinite). Most uses take `x` from -1 to 1. |
  | `length` | `int` | none | The number of orders. The list holds orders 0 to `length - 1`. | 1 to 1,048,577. |

- **Result:** `list[float]`. Entry `k` is the value for order `k`. The list has `length` entries.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `length` is 0. Pass `length` of 1 or more.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `length` is above 1,048,577 (1,048,576 for a table). Pass a smaller `length`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  values = op.chebyshev_u_all(0.5, 4)
  print([round(v, 6) for v in values])
  ```

  Output:

  ```text
  [1.0, 1.0, 0.0, -1.0]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_h`

- **In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

- **Call:** `def hermite_h(n: int, x: float) -> float`. The form `hermite_h_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
  | `x` | `float` | none | The point where you want the value. | Finite (not NaN, not infinite). Any finite number is allowed. |

- **Result:** `float`. No unit. The value of the polynomial or of the sum.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  print(f"{op.hermite_h(3, 0.5):.6f}")
  ```

  Output:

  ```text
  -5.000000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_h_with_derivative`

- **In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `def hermite_h_with_derivative(n: int, x: float) -> tuple[float, float]`. The form `hermite_h_with_derivative_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
  | `x` | `float` | none | The point where you want the value. | Finite (not NaN, not infinite). Any finite number is allowed. |

- **Result:** `tuple[float, float]`. The value and the slope, in this order.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  value, slope = op.hermite_h_with_derivative(3, 0.5)
  print(f"value = {value:.6f}, slope = {slope:.6f}")
  ```

  Output:

  ```text
  value = -5.000000, slope = -6.000000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_h_all`

- **In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `def hermite_h_all(x: float, length: int) -> list[float]`. The form `hermite_h_all_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point where you want the values. | Finite (not NaN, not infinite). Any finite number is allowed. |
  | `length` | `int` | none | The number of orders. The list holds orders 0 to `length - 1`. | 1 to 1,048,577. |

- **Result:** `list[float]`. Entry `k` is the value for order `k`. The list has `length` entries.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `length` is 0. Pass `length` of 1 or more.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `length` is above 1,048,577 (1,048,576 for a table). Pass a smaller `length`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  values = op.hermite_h_all(0.5, 4)
  print([round(v, 6) for v in values])
  ```

  Output:

  ```text
  [1.0, 1.0, -1.0, -5.0]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_he`

- **In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

- **Call:** `def hermite_he(n: int, x: float) -> float`. The form `hermite_he_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
  | `x` | `float` | none | The point where you want the value. | Finite (not NaN, not infinite). Any finite number is allowed. |

- **Result:** `float`. No unit. The value of the polynomial or of the sum.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  print(f"{op.hermite_he(3, 0.5):.6f}")
  ```

  Output:

  ```text
  -1.375000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_he_with_derivative`

- **In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `def hermite_he_with_derivative(n: int, x: float) -> tuple[float, float]`. The form `hermite_he_with_derivative_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
  | `x` | `float` | none | The point where you want the value. | Finite (not NaN, not infinite). Any finite number is allowed. |

- **Result:** `tuple[float, float]`. The value and the slope, in this order.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  value, slope = op.hermite_he_with_derivative(3, 0.5)
  print(f"value = {value:.6f}, slope = {slope:.6f}")
  ```

  Output:

  ```text
  value = -1.375000, slope = -2.250000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_he_all`

- **In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `def hermite_he_all(x: float, length: int) -> list[float]`. The form `hermite_he_all_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point where you want the values. | Finite (not NaN, not infinite). Any finite number is allowed. |
  | `length` | `int` | none | The number of orders. The list holds orders 0 to `length - 1`. | 1 to 1,048,577. |

- **Result:** `list[float]`. Entry `k` is the value for order `k`. The list has `length` entries.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `length` is 0. Pass `length` of 1 or more.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `length` is above 1,048,577 (1,048,576 for a table). Pass a smaller `length`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  values = op.hermite_he_all(0.5, 4)
  print([round(v, 6) for v in values])
  ```

  Output:

  ```text
  [1.0, 0.5, -0.75, -1.375]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerre_l`

- **In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

- **Call:** `def laguerre_l(n: int, x: float) -> float`. The form `laguerre_l_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
  | `x` | `float` | none | The point where you want the value. | Finite (not NaN, not infinite). Most uses take `x` of 0 or more. |

- **Result:** `float`. No unit. The value of the polynomial or of the sum.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  print(f"{op.laguerre_l(3, 1.0):.6f}")
  ```

  Output:

  ```text
  -0.666667
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerre_l_with_derivative`

- **In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `def laguerre_l_with_derivative(n: int, x: float) -> tuple[float, float]`. The form `laguerre_l_with_derivative_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
  | `x` | `float` | none | The point where you want the value. | Finite (not NaN, not infinite). Most uses take `x` of 0 or more. |

- **Result:** `tuple[float, float]`. The value and the slope, in this order.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  value, slope = op.laguerre_l_with_derivative(3, 1.0)
  print(f"value = {value:.6f}, slope = {slope:.6f}")
  ```

  Output:

  ```text
  value = -0.666667, slope = -0.500000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerre_l_all`

- **In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `def laguerre_l_all(x: float, length: int) -> list[float]`. The form `laguerre_l_all_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point where you want the values. | Finite (not NaN, not infinite). Most uses take `x` of 0 or more. |
  | `length` | `int` | none | The number of orders. The list holds orders 0 to `length - 1`. | 1 to 1,048,577. |

- **Result:** `list[float]`. Entry `k` is the value for order `k`. The list has `length` entries.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `length` is 0. Pass `length` of 1 or more.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `length` is above 1,048,577 (1,048,576 for a table). Pass a smaller `length`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  values = op.laguerre_l_all(1.0, 4)
  print([round(v, 6) for v in values])
  ```

  Output:

  ```text
  [1.0, 0.0, -0.5, -0.666667]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gen_laguerre_l`

- **In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

- **Call:** `def gen_laguerre_l(n: int, alpha: float, x: float) -> float`. The form `gen_laguerre_l_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
  | `alpha` | `float` | none | The shape parameter. The value 0 gives the plain Laguerre polynomial. | Finite and greater than -1. |
  | `x` | `float` | none | The point where you want the value. | Finite (not NaN, not infinite). Most uses take `x` of 0 or more. |

- **Result:** `float`. No unit. The value of the polynomial or of the sum.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): a shape parameter is NaN, infinite or outside its range (the exception `reason` names it). Use a value in the range of the family: Laguerre and Jacobi need `alpha > -1`, Jacobi needs `beta > -1`, Gegenbauer needs `lam > -1/2` and not 0.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  print(f"{op.gen_laguerre_l(3, 0.5, 1.0):.6f}")
  ```

  Output:

  ```text
  -0.604167
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gen_laguerre_l_with_derivative`

- **In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `def gen_laguerre_l_with_derivative(n: int, alpha: float, x: float) -> tuple[float, float]`. The form `gen_laguerre_l_with_derivative_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
  | `alpha` | `float` | none | The shape parameter. The value 0 gives the plain Laguerre polynomial. | Finite and greater than -1. |
  | `x` | `float` | none | The point where you want the value. | Finite (not NaN, not infinite). Most uses take `x` of 0 or more. |

- **Result:** `tuple[float, float]`. The value and the slope, in this order.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): a shape parameter is NaN, infinite or outside its range (the exception `reason` names it). Use a value in the range of the family: Laguerre and Jacobi need `alpha > -1`, Jacobi needs `beta > -1`, Gegenbauer needs `lam > -1/2` and not 0.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  value, slope = op.gen_laguerre_l_with_derivative(3, 0.5, 1.0)
  print(f"value = {value:.6f}, slope = {slope:.6f}")
  ```

  Output:

  ```text
  value = -0.604167, slope = -1.375000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gen_laguerre_l_all`

- **In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `def gen_laguerre_l_all(alpha: float, x: float, length: int) -> list[float]`. The form `gen_laguerre_l_all_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `alpha` | `float` | none | The shape parameter. The value 0 gives the plain Laguerre polynomial. | Finite and greater than -1. |
  | `x` | `float` | none | The point where you want the values. | Finite (not NaN, not infinite). Most uses take `x` of 0 or more. |
  | `length` | `int` | none | The number of orders. The list holds orders 0 to `length - 1`. | 1 to 1,048,577. |

- **Result:** `list[float]`. Entry `k` is the value for order `k`. The list has `length` entries.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): a shape parameter is NaN, infinite or outside its range (the exception `reason` names it). Use a value in the range of the family: Laguerre and Jacobi need `alpha > -1`, Jacobi needs `beta > -1`, Gegenbauer needs `lam > -1/2` and not 0.
  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `length` is 0. Pass `length` of 1 or more.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `length` is above 1,048,577 (1,048,576 for a table). Pass a smaller `length`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  values = op.gen_laguerre_l_all(0.5, 1.0, 4)
  print([round(v, 6) for v in values])
  ```

  Output:

  ```text
  [1.0, 0.5, -0.125, -0.604167]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauer_c`

- **In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

- **Call:** `def gegenbauer_c(n: int, lam: float, x: float) -> float`. The form `gegenbauer_c_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
  | `lam` | `float` | none | The shape parameter. | Finite, greater than -1/2 and not 0. |
  | `x` | `float` | none | The point where you want the value. | Finite (not NaN, not infinite). Most uses take `x` from -1 to 1. |

- **Result:** `float`. No unit. The value of the polynomial or of the sum.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): a shape parameter is NaN, infinite or outside its range (the exception `reason` names it). Use a value in the range of the family: Laguerre and Jacobi need `alpha > -1`, Jacobi needs `beta > -1`, Gegenbauer needs `lam > -1/2` and not 0.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  print(f"{op.gegenbauer_c(3, 1.5, 0.5):.6f}")
  ```

  Output:

  ```text
  -1.562500
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauer_c_with_derivative`

- **In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `def gegenbauer_c_with_derivative(n: int, lam: float, x: float) -> tuple[float, float]`. The form `gegenbauer_c_with_derivative_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
  | `lam` | `float` | none | The shape parameter. | Finite, greater than -1/2 and not 0. |
  | `x` | `float` | none | The point where you want the value. | Finite (not NaN, not infinite). Most uses take `x` from -1 to 1. |

- **Result:** `tuple[float, float]`. The value and the slope, in this order.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): a shape parameter is NaN, infinite or outside its range (the exception `reason` names it). Use a value in the range of the family: Laguerre and Jacobi need `alpha > -1`, Jacobi needs `beta > -1`, Gegenbauer needs `lam > -1/2` and not 0.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  value, slope = op.gegenbauer_c_with_derivative(3, 1.5, 0.5)
  print(f"value = {value:.6f}, slope = {slope:.6f}")
  ```

  Output:

  ```text
  value = -1.562500, slope = 5.625000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauer_c_all`

- **In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `def gegenbauer_c_all(lam: float, x: float, length: int) -> list[float]`. The form `gegenbauer_c_all_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `lam` | `float` | none | The shape parameter. | Finite, greater than -1/2 and not 0. |
  | `x` | `float` | none | The point where you want the values. | Finite (not NaN, not infinite). Most uses take `x` from -1 to 1. |
  | `length` | `int` | none | The number of orders. The list holds orders 0 to `length - 1`. | 1 to 1,048,577. |

- **Result:** `list[float]`. Entry `k` is the value for order `k`. The list has `length` entries.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): a shape parameter is NaN, infinite or outside its range (the exception `reason` names it). Use a value in the range of the family: Laguerre and Jacobi need `alpha > -1`, Jacobi needs `beta > -1`, Gegenbauer needs `lam > -1/2` and not 0.
  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `length` is 0. Pass `length` of 1 or more.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `length` is above 1,048,577 (1,048,576 for a table). Pass a smaller `length`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  values = op.gegenbauer_c_all(1.5, 0.5, 4)
  print([round(v, 6) for v in values])
  ```

  Output:

  ```text
  [1.0, 1.5, 0.375, -1.5625]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobi_p`

- **In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

- **Call:** `def jacobi_p(n: int, alpha: float, beta: float, x: float) -> float`. The form `jacobi_p_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
  | `alpha` | `float` | none | The first shape parameter (the only one for Laguerre). | Finite and greater than -1. |
  | `beta` | `float` | none | The second shape parameter. | Finite and greater than -1. |
  | `x` | `float` | none | The point where you want the value. | Finite (not NaN, not infinite). Most uses take `x` from -1 to 1. |

- **Result:** `float`. No unit. The value of the polynomial or of the sum.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): a shape parameter is NaN, infinite or outside its range (the exception `reason` names it). Use a value in the range of the family: Laguerre and Jacobi need `alpha > -1`, Jacobi needs `beta > -1`, Gegenbauer needs `lam > -1/2` and not 0.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  print(f"{op.jacobi_p(3, 0.5, 1.5, 0.25):.6f}")
  ```

  Output:

  ```text
  -0.273438
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobi_p_with_derivative`

- **In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `def jacobi_p_with_derivative(n: int, alpha: float, beta: float, x: float) -> tuple[float, float]`. The form `jacobi_p_with_derivative_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The order of the polynomial. | 0 to 1,048,576 (`max_order()`). |
  | `alpha` | `float` | none | The first shape parameter (the only one for Laguerre). | Finite and greater than -1. |
  | `beta` | `float` | none | The second shape parameter. | Finite and greater than -1. |
  | `x` | `float` | none | The point where you want the value. | Finite (not NaN, not infinite). Most uses take `x` from -1 to 1. |

- **Result:** `tuple[float, float]`. The value and the slope, in this order.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): a shape parameter is NaN, infinite or outside its range (the exception `reason` names it). Use a value in the range of the family: Laguerre and Jacobi need `alpha > -1`, Jacobi needs `beta > -1`, Gegenbauer needs `lam > -1/2` and not 0.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  value, slope = op.jacobi_p_with_derivative(3, 0.5, 1.5, 0.25)
  print(f"value = {value:.6f}, slope = {slope:.6f}")
  ```

  Output:

  ```text
  value = -0.273438, slope = -2.625000
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobi_p_all`

- **In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `def jacobi_p_all(alpha: float, beta: float, x: float, length: int) -> list[float]`. The form `jacobi_p_all_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `alpha` | `float` | none | The first shape parameter (the only one for Laguerre). | Finite and greater than -1. |
  | `beta` | `float` | none | The second shape parameter. | Finite and greater than -1. |
  | `x` | `float` | none | The point where you want the values. | Finite (not NaN, not infinite). Most uses take `x` from -1 to 1. |
  | `length` | `int` | none | The number of orders. The list holds orders 0 to `length - 1`. | 1 to 1,048,577. |

- **Result:** `list[float]`. Entry `k` is the value for order `k`. The list has `length` entries.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): a shape parameter is NaN, infinite or outside its range (the exception `reason` names it). Use a value in the range of the family: Laguerre and Jacobi need `alpha > -1`, Jacobi needs `beta > -1`, Gegenbauer needs `lam > -1/2` and not 0.
  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `length` is 0. Pass `length` of 1 or more.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `length` is above 1,048,577 (1,048,576 for a table). Pass a smaller `length`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  values = op.jacobi_p_all(0.5, 1.5, 0.25, 4)
  print([round(v, 6) for v in values])
  ```

  Output:

  ```text
  [1.0, 0.0, -0.703125, -0.273438]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `recurrence_coefficients`

- **In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

- **Call:** `def recurrence_coefficients(family: Family | int, k: int, a: float = 0.0, b: float = 0.0) -> tuple[float, float]`. The form `recurrence_coefficients_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `family` | `Family | int` | none | The family: a `Family` member or its integer code (0 to 7). | A known family. |
  | `k` | `int` | none | The step: you get the coefficient pair of step `k`. | 0 to 1,048,576. |
  | `a` | `float` | none | The first shape parameter: `alpha` for Laguerre and Jacobi, `lam` for Gegenbauer. Other families ignore it. | Finite, in the range of the family (see `family_check`). |
  | `b` | `float` | none | The second shape parameter: `beta` for Jacobi. Other families ignore it. | Finite and greater than -1 for Jacobi. |

- **Result:** `tuple[float, float]`. The pair `(alpha, beta)` of step `k` (monic form).

- **Errors:**

  - `UnknownFamilyError` (subclass of `OrthopolyError`, built-in base `Exception`): `family` is not a known family code. Pass a `Family` member or a code from 0 to 7.
  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): a shape parameter is NaN, infinite or outside its range (the exception `reason` names it). Use a value in the range of the family: Laguerre and Jacobi need `alpha > -1`, Jacobi needs `beta > -1`, Gegenbauer needs `lam > -1/2` and not 0.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `k` is above 1,048,576. Pass a smaller `k`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  alpha, beta = op.recurrence_coefficients(op.Family.LEGENDRE, 2)
  print(f"alpha = {alpha:.6f}, beta = {beta:.6f}")
  ```

  Output:

  ```text
  alpha = 0.000000, beta = 0.266667
  ```

- **Method:** It uses closed formulas for each family.

### `recurrence_table`

- **In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

- **Call:** `def recurrence_table(family: Family | int, length: int, a: float = 0.0, b: float = 0.0) -> tuple[list[float], list[float]]`. The form `recurrence_table_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `family` | `Family | int` | none | The family: a `Family` member or its integer code (0 to 7). | A known family. |
  | `length` | `int` | none | The number of steps in the table. | 1 to 1,048,576. |
  | `a` | `float` | none | The first shape parameter: `alpha` for Laguerre and Jacobi, `lam` for Gegenbauer. Other families ignore it. | Finite, in the range of the family (see `family_check`). |
  | `b` | `float` | none | The second shape parameter: `beta` for Jacobi. Other families ignore it. | Finite and greater than -1 for Jacobi. |

- **Result:** `tuple[list[float], list[float]]`. The lists `alpha` and `beta`, with `length` entries each. `beta[0]` is the total mass.

- **Errors:**

  - `UnknownFamilyError` (subclass of `OrthopolyError`, built-in base `Exception`): `family` is not a known family code. Pass a `Family` member or a code from 0 to 7.
  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): a shape parameter is NaN, infinite or outside its range (the exception `reason` names it). Use a value in the range of the family: Laguerre and Jacobi need `alpha > -1`, Jacobi needs `beta > -1`, Gegenbauer needs `lam > -1/2` and not 0.
  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `length` is 0. Pass `length` of 1 or more.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `length` is above 1,048,577 (1,048,576 for a table). Pass a smaller `length`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  alpha, beta = op.recurrence_table(op.Family.LEGENDRE, 3)
  print([round(v, 6) for v in alpha])
  print([round(v, 6) for v in beta])
  ```

  Output:

  ```text
  [0.0, 0.0, 0.0]
  [2.0, 0.333333, 0.266667]
  ```

- **Method:** It uses closed formulas for each family.

### `stieltjes`

- **In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

- **Call:** `def stieltjes(nodes: Sequence[float], weights: Sequence[float], m: int) -> tuple[list[float], list[float]]`. The form `stieltjes_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nodes` | `Sequence[float]` | unit of your variable | The points of the measure. | 1 or more entries; each finite. |
  | `weights` | `Sequence[float]` | mass | The mass of each point. | Same length as `nodes`; each finite and greater than 0. |
  | `m` | `int` | none | The number of coefficient pairs you want. | 1 up to the number of nodes. |

- **Result:** `tuple[list[float], list[float]]`. The lists `alpha` and `beta`, with `m` entries each. `beta[0]` is the total mass.

- **Errors:**

  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `nodes` or `weights` is empty. Pass at least 1 point.
  - `LengthMismatchError` (subclass of `OrthopolyError`, built-in base `Exception`): `nodes` and `weights` differ in length, or `m` is 0 or more than the number of nodes. Pass equal lengths and `m` from 1 to the number of nodes.
  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): a node is NaN or infinite, or a weight is not finite and above 0. Pass finite nodes and positive weights.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  alpha, beta = op.stieltjes([-1.0, 0.0, 1.0], [1.0, 1.0, 1.0], 3)
  print([round(v, 6) for v in alpha])
  print([round(v, 6) for v in beta])
  ```

  Output:

  ```text
  [0.0, 0.0, 0.0]
  [3.0, 0.666667, 0.333333]
  ```

- **Method:** It builds each polynomial from the two before it and measures its size with the weights (the discrete Stieltjes procedure).

### `lanczos`

- **In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

- **Call:** `def lanczos(nodes: Sequence[float], weights: Sequence[float], m: int) -> tuple[list[float], list[float]]`. The form `lanczos_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nodes` | `Sequence[float]` | unit of your variable | The points of the measure. | 1 or more entries; each finite. |
  | `weights` | `Sequence[float]` | mass | The mass of each point. | Same length as `nodes`; each finite and greater than 0. |
  | `m` | `int` | none | The number of coefficient pairs you want. | 1 up to the number of nodes. |

- **Result:** `tuple[list[float], list[float]]`. The lists `alpha` and `beta`, with `m` entries each. `beta[0]` is the total mass.

- **Errors:**

  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `nodes` or `weights` is empty. Pass at least 1 point.
  - `LengthMismatchError` (subclass of `OrthopolyError`, built-in base `Exception`): `nodes` and `weights` differ in length, or `m` is 0 or more than the number of nodes. Pass equal lengths and `m` from 1 to the number of nodes.
  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): a node is NaN or infinite, or a weight is not finite and above 0. Pass finite nodes and positive weights.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  alpha, beta = op.lanczos([-1.0, 0.0, 1.0], [1.0, 1.0, 1.0], 3)
  print([round(v, 6) for v in alpha])
  print([round(v, 6) for v in beta])
  ```

  Output:

  ```text
  [0.0, 0.0, 0.0]
  [3.0, 0.666667, 0.333333]
  ```

- **Method:** It turns the problem into a matrix and reduces it with plane rotations (the Lanczos method).

### `family_check`

- **In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

- **Call:** `def family_check(family: Family | int, a: float = 0.0, b: float = 0.0) -> None`. The form `family_check_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `family` | `Family | int` | none | The family: a `Family` member or its integer code (0 to 7). | A known family. |
  | `a` | `float` | none | The first shape parameter: `alpha` for Laguerre and Jacobi, `lam` for Gegenbauer. Other families ignore it. | Finite, in the range of the family (see `family_check`). |
  | `b` | `float` | none | The second shape parameter: `beta` for Jacobi. Other families ignore it. | Finite and greater than -1 for Jacobi. |

- **Result:** `None`. The call returns nothing when the parameters are allowed.

- **Errors:**

  - `UnknownFamilyError` (subclass of `OrthopolyError`, built-in base `Exception`): `family` is not a known family code. Pass a `Family` member or a code from 0 to 7.
  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): a shape parameter is NaN, infinite or outside its range (the exception `reason` names it). Use a value in the range of the family: Laguerre and Jacobi need `alpha > -1`, Jacobi needs `beta > -1`, Gegenbauer needs `lam > -1/2` and not 0.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  print(op.family_check(op.Family.JACOBI, 0.5, 1.5))
  ```

  Output:

  ```text
  None
  ```

- **Method:** It compares each parameter with its bound.

### `family_support`

- **In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

- **Call:** `def family_support(family: Family | int, a: float = 0.0, b: float = 0.0) -> tuple[float, float]`. The form `family_support_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `family` | `Family | int` | none | The family: a `Family` member or its integer code (0 to 7). | A known family. |
  | `a` | `float` | none | The first shape parameter: `alpha` for Laguerre and Jacobi, `lam` for Gegenbauer. Other families ignore it. | Finite, in the range of the family (see `family_check`). |
  | `b` | `float` | none | The second shape parameter: `beta` for Jacobi. Other families ignore it. | Finite and greater than -1 for Jacobi. |

- **Result:** `tuple[float, float]`. The low end and the high end of the range. An end can be `inf`.

- **Errors:**

  - `UnknownFamilyError` (subclass of `OrthopolyError`, built-in base `Exception`): `family` is not a known family code. Pass a `Family` member or a code from 0 to 7.
  - `TypeError` (built-in): `family` is not a number. Pass a `Family` member or an integer.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  print(op.family_support(op.Family.LAGUERRE, 0.5))
  ```

  Output:

  ```text
  (0.0, inf)
  ```

- **Method:** It reads the range from a table of families.

### `family_is_symmetric`

- **In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

- **Call:** `def family_is_symmetric(family: Family | int, a: float = 0.0, b: float = 0.0) -> bool`. The form `family_is_symmetric_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `family` | `Family | int` | none | The family: a `Family` member or its integer code (0 to 7). | A known family. |
  | `a` | `float` | none | The first shape parameter: `alpha` for Laguerre and Jacobi, `lam` for Gegenbauer. Other families ignore it. | Finite, in the range of the family (see `family_check`). |
  | `b` | `float` | none | The second shape parameter: `beta` for Jacobi. Other families ignore it. | Finite and greater than -1 for Jacobi. |

- **Result:** `bool`. `True` when the polynomials are mirror images about zero, `False` when not.

- **Errors:**

  - `UnknownFamilyError` (subclass of `OrthopolyError`, built-in base `Exception`): `family` is not a known family code. Pass a `Family` member or a code from 0 to 7.
  - `TypeError` (built-in): `family` is not a number. Pass a `Family` member or an integer.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  print(op.family_is_symmetric(op.Family.HERMITE_H))
  ```

  Output:

  ```text
  True
  ```

- **Method:** It reads the answer from a table of families.

### `gauss_legendre`

- **In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

- **Call:** `def gauss_legendre(n: int) -> tuple[list[float], list[float]]`. The form `gauss_legendre_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The number of nodes. | 1 to 1,048,576. |

- **Result:** `tuple[list[float], list[float]]`. The lists `nodes` and `weights`. The nodes are in increasing order. Both lists have the same length.

- **Errors:**

  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is 0. Pass `n` of 1 or more.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `NoConvergenceError` (subclass of `OrthopolyError`, built-in base `Exception`): the method does not converge, or a value overflows. Use a smaller size or other parameters.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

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

- **Method:** It refines each node with Newton steps on the Legendre polynomial.

### `gauss_chebyshev_t`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

- **Call:** `def gauss_chebyshev_t(n: int) -> tuple[list[float], list[float]]`. The form `gauss_chebyshev_t_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The number of nodes. | 1 to 1,048,576. |

- **Result:** `tuple[list[float], list[float]]`. The lists `nodes` and `weights`. The nodes are in increasing order. Both lists have the same length.

- **Errors:**

  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is 0. Pass `n` of 1 or more.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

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

- **Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### `gauss_chebyshev_u`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

- **Call:** `def gauss_chebyshev_u(n: int) -> tuple[list[float], list[float]]`. The form `gauss_chebyshev_u_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The number of nodes. | 1 to 1,048,576. |

- **Result:** `tuple[list[float], list[float]]`. The lists `nodes` and `weights`. The nodes are in increasing order. Both lists have the same length.

- **Errors:**

  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is 0. Pass `n` of 1 or more.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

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

- **Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### `gauss_lobatto_legendre`

- **In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

- **Call:** `def gauss_lobatto_legendre(n: int) -> tuple[list[float], list[float]]`. The form `gauss_lobatto_legendre_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The number of nodes. | 2 to 1,048,576. |

- **Result:** `tuple[list[float], list[float]]`. The lists `nodes` and `weights`. The nodes are in increasing order. Both lists have the same length.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is less than 2. Pass `n` of 2 or more.
  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is 0. Pass `n` of 1 or more.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `NoConvergenceError` (subclass of `OrthopolyError`, built-in base `Exception`): the method does not converge, or a value overflows. Use a smaller size or other parameters.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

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

- **Method:** It finds the inner nodes with Newton steps on the slope of a Legendre polynomial.

### `gauss_radau_legendre`

- **In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

- **Call:** `def gauss_radau_legendre(n: int) -> tuple[list[float], list[float]]`. The form `gauss_radau_legendre_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The number of nodes. | 1 to 1,048,576. |

- **Result:** `tuple[list[float], list[float]]`. The lists `nodes` and `weights`. The nodes are in increasing order. Both lists have the same length.

- **Errors:**

  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is 0. Pass `n` of 1 or more.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `NoConvergenceError` (subclass of `OrthopolyError`, built-in base `Exception`): the method does not converge, or a value overflows. Use a smaller size or other parameters.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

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

- **Method:** It finds the other nodes with Newton steps on a mix of two Legendre polynomials.

### `gauss_hermite`

- **In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

- **Call:** `def gauss_hermite(n: int) -> tuple[list[float], list[float]]`. The form `gauss_hermite_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The number of nodes. | 1 to 1,048,576. |

- **Result:** `tuple[list[float], list[float]]`. The lists `nodes` and `weights`. The nodes are in increasing order. Both lists have the same length.

- **Errors:**

  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is 0. Pass `n` of 1 or more.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `NoConvergenceError` (subclass of `OrthopolyError`, built-in base `Exception`): the method does not converge, or a value overflows. Use a smaller size or other parameters.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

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

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_hermite_e`

- **In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

- **Call:** `def gauss_hermite_e(n: int) -> tuple[list[float], list[float]]`. The form `gauss_hermite_e_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The number of nodes. | 1 to 1,048,576. |

- **Result:** `tuple[list[float], list[float]]`. The lists `nodes` and `weights`. The nodes are in increasing order. Both lists have the same length.

- **Errors:**

  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is 0. Pass `n` of 1 or more.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `NoConvergenceError` (subclass of `OrthopolyError`, built-in base `Exception`): the method does not converge, or a value overflows. Use a smaller size or other parameters.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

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

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_laguerre`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

- **Call:** `def gauss_laguerre(n: int) -> tuple[list[float], list[float]]`. The form `gauss_laguerre_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The number of nodes. | 1 to 1,048,576. |

- **Result:** `tuple[list[float], list[float]]`. The lists `nodes` and `weights`. The nodes are in increasing order. Both lists have the same length.

- **Errors:**

  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is 0. Pass `n` of 1 or more.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `NoConvergenceError` (subclass of `OrthopolyError`, built-in base `Exception`): the method does not converge, or a value overflows. Use a smaller size or other parameters.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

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

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_gen_laguerre`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

- **Call:** `def gauss_gen_laguerre(alpha: float, n: int) -> tuple[list[float], list[float]]`. The form `gauss_gen_laguerre_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `alpha` | `float` | none | The shape parameter. The value 0 gives the plain Laguerre polynomial. | Finite and greater than -1. |
  | `n` | `int` | none | The number of nodes. | 1 to 1,048,576. |

- **Result:** `tuple[list[float], list[float]]`. The lists `nodes` and `weights`. The nodes are in increasing order. Both lists have the same length.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): a shape parameter is NaN, infinite or outside its range (the exception `reason` names it). Use a value in the range of the family: Laguerre and Jacobi need `alpha > -1`, Jacobi needs `beta > -1`, Gegenbauer needs `lam > -1/2` and not 0.
  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is 0. Pass `n` of 1 or more.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `NoConvergenceError` (subclass of `OrthopolyError`, built-in base `Exception`): the method does not converge, or a value overflows. Use a smaller size or other parameters.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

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

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_gegenbauer`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

- **Call:** `def gauss_gegenbauer(lam: float, n: int) -> tuple[list[float], list[float]]`. The form `gauss_gegenbauer_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `lam` | `float` | none | The shape parameter. | Finite, greater than -1/2 and not 0. |
  | `n` | `int` | none | The number of nodes. | 1 to 1,048,576. |

- **Result:** `tuple[list[float], list[float]]`. The lists `nodes` and `weights`. The nodes are in increasing order. Both lists have the same length.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): a shape parameter is NaN, infinite or outside its range (the exception `reason` names it). Use a value in the range of the family: Laguerre and Jacobi need `alpha > -1`, Jacobi needs `beta > -1`, Gegenbauer needs `lam > -1/2` and not 0.
  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is 0. Pass `n` of 1 or more.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `NoConvergenceError` (subclass of `OrthopolyError`, built-in base `Exception`): the method does not converge, or a value overflows. Use a smaller size or other parameters.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  nodes, weights = op.gauss_gegenbauer(1.5, 3)
  print([round(v, 6) for v in nodes])
  print([round(v, 6) for v in weights])
  ```

  Output:

  ```text
  [-0.654654, 0.0, 0.654654]
  [0.311111, 0.711111, 0.311111]
  ```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_jacobi`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

- **Call:** `def gauss_jacobi(alpha: float, beta: float, n: int) -> tuple[list[float], list[float]]`. The form `gauss_jacobi_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `alpha` | `float` | none | The first shape parameter (the only one for Laguerre). | Finite and greater than -1. |
  | `beta` | `float` | none | The second shape parameter. | Finite and greater than -1. |
  | `n` | `int` | none | The number of nodes. | 1 to 1,048,576. |

- **Result:** `tuple[list[float], list[float]]`. The lists `nodes` and `weights`. The nodes are in increasing order. Both lists have the same length.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): a shape parameter is NaN, infinite or outside its range (the exception `reason` names it). Use a value in the range of the family: Laguerre and Jacobi need `alpha > -1`, Jacobi needs `beta > -1`, Gegenbauer needs `lam > -1/2` and not 0.
  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is 0. Pass `n` of 1 or more.
  - `OrderTooLargeError` (subclass of `OrthopolyError`, built-in base `Exception`): `n` is above 1,048,576. Pass a smaller `n`.
  - `NoConvergenceError` (subclass of `OrthopolyError`, built-in base `Exception`): the method does not converge, or a value overflows. Use a smaller size or other parameters.
  - `ValueError` (built-in): a count is negative or not a whole number. Pass a whole number of 0 or more.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  nodes, weights = op.gauss_jacobi(0.5, 1.5, 3)
  print([round(v, 6) for v in nodes])
  print([round(v, 6) for v in weights])
  ```

  Output:

  ```text
  [-0.537986, 0.152829, 0.760157]
  [0.241594, 0.803074, 0.526128]
  ```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_from_recurrence`

- **In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

- **Call:** `def gauss_from_recurrence(alpha: Sequence[float], beta: Sequence[float]) -> tuple[list[float], list[float]]`. The form `gauss_from_recurrence_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `alpha` | `Sequence[float]` | none | The first shape parameter (the only one for Laguerre). | Finite and greater than -1. |
  | `beta` | `Sequence[float]` | none | The second shape parameter. | Finite and greater than -1. |

- **Result:** `tuple[list[float], list[float]]`. The lists `nodes` and `weights`. The nodes are in increasing order. Both lists have the same length.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): a shape parameter is NaN, infinite or outside its range (the exception `reason` names it). Use a value in the range of the family: Laguerre and Jacobi need `alpha > -1`, Jacobi needs `beta > -1`, Gegenbauer needs `lam > -1/2` and not 0.
  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `alpha` is empty. Pass at least 1 entry.
  - `LengthMismatchError` (subclass of `OrthopolyError`, built-in base `Exception`): `alpha` and `beta` have different lengths. Pass two lists of the same length.
  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): an entry is NaN or infinite, or an entry of `beta` is 0 or less. Pass finite `alpha` and positive `beta`.
  - `NoConvergenceError` (subclass of `OrthopolyError`, built-in base `Exception`): the method does not converge, or a value overflows. Use a smaller size or other parameters.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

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

- **Method:** It finds the nodes as the eigenvalues of a small matrix that the coefficients make (Golub–Welsch method).

### `chebyshev_series`

- **In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

- **Call:** `def chebyshev_series(coeffs: Sequence[float], x: float) -> float`. The form `chebyshev_series_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `coeffs` | `Sequence[float]` | unit of the curve | The factor of each polynomial. Entry `k` goes with order `k`. | 1 or more entries; each finite. |
  | `x` | `float` | none | The point where you want the sum. | Finite (not NaN, not infinite). |

- **Result:** `float`. The value of the sum, in the unit of the curve.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `coeffs` has no entry. Pass at least 1 coefficient.
  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): a coefficient is NaN or infinite. Pass finite coefficients.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  print(f"{op.chebyshev_series([1.0, 2.0, 3.0], 0.5):.6f}")
  ```

  Output:

  ```text
  0.500000
  ```

- **Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### `legendre_series`

- **In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

- **Call:** `def legendre_series(coeffs: Sequence[float], x: float) -> float`. The form `legendre_series_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `coeffs` | `Sequence[float]` | unit of the curve | The factor of each polynomial. Entry `k` goes with order `k`. | 1 or more entries; each finite. |
  | `x` | `float` | none | The point where you want the sum. | Finite (not NaN, not infinite). |

- **Result:** `float`. The value of the sum, in the unit of the curve.

- **Errors:**

  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): `x` is NaN or infinite. Pass a finite `x`.
  - `EmptySliceError` (subclass of `OrthopolyError`, built-in base `Exception`): `coeffs` has no entry. Pass at least 1 coefficient.
  - `InvalidInputError` (subclass of `OrthopolyError`, built-in base `Exception`): a coefficient is NaN or infinite. Pass finite coefficients.
  - `TypeError` (built-in): an argument has an incorrect type, for example a string. Pass numbers, or lists of numbers.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  print(f"{op.legendre_series([1.0, 2.0, 3.0], 0.5):.6f}")
  ```

  Output:

  ```text
  1.625000
  ```

- **Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### `max_order`

- **In plain words:** Tells you the largest order, index or length that the library accepts: 1,048,576. Use it to check your input before a call.

- **Call:** `def max_order() -> int`. The form `max_order_f32` has the same arguments. It rounds the inputs and the result to f32.

- **Inputs:** None.

- **Result:** `tuple[list[float], list[float]]`. The lists `nodes` and `weights`. The nodes are in increasing order. Both lists have the same length.

- **Errors:**

  - None. This function does not fail.

- **Example:**

  ```python
  import pyrmathorthopoly as op

  print(op.max_order())
  ```

  Output:

  ```text
  1048576
  ```

- **Method:** It returns the constant 2^20.

## Errors

The library errors are subclasses of `OrthopolyError`, which is a subclass of the built-in `Exception`.
An `OrthopolyError` has these attributes: `status`, `status_name`, `name` (the argument at fault), `reason`, `value`, `limit`, `found`, `expected` and `family`.

```python
import pyrmathorthopoly as op

try:
    op.legendre_p(2**21, 0.5)
except op.OrthopolyError as error:
    print(type(error).__name__, error.status_name)
    print(error.name, error.value, error.limit)
```

Output:

```text
OrderTooLargeError order_too_large
n 2097152 1048576
```

- `InvalidInputError`: an input is not finite or not in its range.
- `OrderTooLargeError`: an order, index or length is more than 1,048,576.
- `LengthMismatchError`: paired lengths do not agree.
- `EmptySliceError`: a necessary list is empty.
- `NoConvergenceError`: an iteration or numerical result fails.
- `UnknownFamilyError`: a family code is not known.

These errors are not subclasses of `OrthopolyError`:

- `ValueError` (built-in): a count is negative or not a whole number.
- `TypeError` (built-in): an argument has an incorrect type.
- `LibraryNotFoundError` (a built-in `OSError`): the C library of a source checkout does not load.

How the package finds its library is in the [Python guide](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/python.md).

## Number types

- Pass Python numbers, and lists or sequences of numbers.
- Pass a `Family` member or its integer code (0 to 7) as a family.
- A function without a suffix calculates in f64 (about 16 digits).
- A function with `_f32` rounds inputs and results to f32 (about 7 digits).
- Both forms return Python `float` values, `tuple` values and `list` values. No function returns a class with fields.
- `Family` is an `enum.IntEnum`: `LEGENDRE` 0, `CHEBYSHEV_T` 1, `CHEBYSHEV_U` 2, `HERMITE_H` 3, `HERMITE_HE` 4, `LAGUERRE` 5, `GEGENBAUER` 6, `JACOBI` 7.

## Accuracy

The results are compared with reference values that were found in two other ways: by high-precision numbers (60 digits) and by a second formula.
The [validation report](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/validation-report.json) records 45 routines for each of f64 and f32.
Its largest errors are scaled errors, so do not compare them as absolute errors.
A measured error is not a promise for each accepted input.

## Release notes

Newest first. The [full changelog](https://github.com/ricemath/ricemath-orthopoly/blob/main/CHANGELOG.md) lists all changes.

**Python 0.1.1 (2026-12-13)**

- First Python release: the package `pyrmathorthopoly` on PyPI.
- It calls the Rust core, so it gives the same results as the Rust crate.
- It has the 45 functions of this page, each with an `_f32` form.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-orthopoly/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
