# ricemath-orthopoly, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-orthopoly/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orthopoly/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orthopoly/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orthopoly/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orthopoly/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orthopoly/blob/main/cobol/README.md)

This library does two jobs with special families of curves called orthogonal polynomials. First, it gives you the values of those curves at any point. Second, it gives you short lists of points and factors, called Gauss rules, to find the area under a curve. Engineers, scientists and data analysts use it when they must integrate or fit a smooth curve and do not want to compute it at thousands of points. For example, suppose each computation of your curve takes a long time. A Gauss rule with 5 points lets you compute the curve only 5 times, multiply each result by its factor and add them. For a smooth curve, the sum is very close to the true area. The library works on small devices, makes no memory requests and gives the same result on every platform.

In MATLAB and Octave, the functions are in the package `ricemath.orthopoly`. They call the C library through one MEX file (a compiled MATLAB extension). The results are the same as the results of the Rust crate.

## Install

Build the MEX file from this repository. This binding uses the MATLAB or Octave compiler on your computer.

Supported: Octave 8 or newer on Linux (the tests run here), and MATLAB with a C compiler set up for `mex`. The build needs the Rust toolchain (`cargo`) and a C compiler.

Build with Octave, from the root of the checkout:

```sh
cargo build --release --manifest-path capi/Cargo.toml
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
    target/release/libricemath_orthopoly_capi.a -ldl -lpthread -lm \
    -o target/matlab/ricemath_orthopoly_mex.mex
```

Build with MATLAB, from the root of the checkout:

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c ...
    target/release/libricemath_orthopoly_capi.a -output ricemath_orthopoly_mex
```

Put the functions on the path (the import line):

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Or build and install the Octave package:

```octave
addpath('matlab/pkg');
tarball = build_pkg('target/matlab/pkg', 'target/matlab/ricemath_orthopoly_mex.mex');
pkg install(tarball)
pkg load ricemath-orthopoly
```

`build_pkg` writes only below its first argument. The tarball is `ricemath-orthopoly-<version>.tar.gz`.

## Quick start

A complete program that gets results:

```matlab
p = ricemath.orthopoly.legendre_p(3, 0.5);
printf('P_3(0.5) = %.12g\n', p);
rule = ricemath.orthopoly.gauss_legendre(3);
printf('nodes: %s\n', mat2str(rule.nodes, 12));
printf('weights sum = %.12g\n', sum(rule.weights));
```

Printed result:

```text
P_3(0.5) = -0.4375
nodes: [-0.774596669241;0;0.774596669241]
weights sum = 2
```

A complete program that shows an error:

```matlab
try
    ricemath.orthopoly.legendre_p(2, NaN);
catch err
    disp(err.identifier)
    disp(err.message)
end
[~, status] = ricemath_orthopoly_call('legendre_p', false, 2, NaN);
printf('status %d %s\n', status.status, status.kind_name);
```

Printed result:

```text
ricemath:orthopoly:invalid_input
invalid input x: must be finite
status 1 invalid_input
```

## Functions

All functions are in the package `ricemath.orthopoly`. Call them as `ricemath.orthopoly.<name>(...)`. The C export of each function is `rm_orthopoly_<name>`.

- A function with one result field returns a number or an array.
- A function with several result fields returns a `struct` with one field for each result.
- Each input is a real array of class `double`, `single` or another real class. If one input is `single`, the call uses the single-precision export and the result is `single`. Other inputs give a `double` result.
- Scalar orders and sizes (`n`, `len`, `k`, `m`) are real non-negative whole numbers.
- For the polynomial functions, `n` and `x` broadcast like MATLAB arrays: `legendre_p([1; 2], [0, 0.5, 1])` is a 2-by-3 matrix.
- A list result (`_all`, Gauss rules, recurrence coefficients) is a column vector.

| Function | Call | Result |
|---|---|---|
| [`version`](#version) | `version()` | library version |
| [`max_order`](#max_order) | `max_order()` | largest order |
| [`status_name`](#status_name) | `status_name(status)` | name text |
| [`legendre_p`](#legendre_p) | `legendre_p(n, x)` | out |
| [`legendre_p_with_derivative`](#legendre_p_with_derivative) | `legendre_p_with_derivative(n, x)` | value, derivative |
| [`legendre_p_all`](#legendre_p_all) | `legendre_p_all(x, len)` | out |
| [`chebyshev_t`](#chebyshev_t) | `chebyshev_t(n, x)` | out |
| [`chebyshev_t_with_derivative`](#chebyshev_t_with_derivative) | `chebyshev_t_with_derivative(n, x)` | value, derivative |
| [`chebyshev_t_all`](#chebyshev_t_all) | `chebyshev_t_all(x, len)` | out |
| [`chebyshev_u`](#chebyshev_u) | `chebyshev_u(n, x)` | out |
| [`chebyshev_u_with_derivative`](#chebyshev_u_with_derivative) | `chebyshev_u_with_derivative(n, x)` | value, derivative |
| [`chebyshev_u_all`](#chebyshev_u_all) | `chebyshev_u_all(x, len)` | out |
| [`hermite_h`](#hermite_h) | `hermite_h(n, x)` | out |
| [`hermite_h_with_derivative`](#hermite_h_with_derivative) | `hermite_h_with_derivative(n, x)` | value, derivative |
| [`hermite_h_all`](#hermite_h_all) | `hermite_h_all(x, len)` | out |
| [`hermite_he`](#hermite_he) | `hermite_he(n, x)` | out |
| [`hermite_he_with_derivative`](#hermite_he_with_derivative) | `hermite_he_with_derivative(n, x)` | value, derivative |
| [`hermite_he_all`](#hermite_he_all) | `hermite_he_all(x, len)` | out |
| [`laguerre_l`](#laguerre_l) | `laguerre_l(n, x)` | out |
| [`laguerre_l_with_derivative`](#laguerre_l_with_derivative) | `laguerre_l_with_derivative(n, x)` | value, derivative |
| [`laguerre_l_all`](#laguerre_l_all) | `laguerre_l_all(x, len)` | out |
| [`gen_laguerre_l`](#gen_laguerre_l) | `gen_laguerre_l(n, alpha, x)` | out |
| [`gen_laguerre_l_with_derivative`](#gen_laguerre_l_with_derivative) | `gen_laguerre_l_with_derivative(n, alpha, x)` | value, derivative |
| [`gen_laguerre_l_all`](#gen_laguerre_l_all) | `gen_laguerre_l_all(alpha, x, len)` | out |
| [`gegenbauer_c`](#gegenbauer_c) | `gegenbauer_c(n, lambda, x)` | out |
| [`gegenbauer_c_with_derivative`](#gegenbauer_c_with_derivative) | `gegenbauer_c_with_derivative(n, lambda, x)` | value, derivative |
| [`gegenbauer_c_all`](#gegenbauer_c_all) | `gegenbauer_c_all(lambda, x, len)` | out |
| [`jacobi_p`](#jacobi_p) | `jacobi_p(n, alpha, beta, x)` | out |
| [`jacobi_p_with_derivative`](#jacobi_p_with_derivative) | `jacobi_p_with_derivative(n, alpha, beta, x)` | value, derivative |
| [`jacobi_p_all`](#jacobi_p_all) | `jacobi_p_all(alpha, beta, x, len)` | out |
| [`family_check`](#family_check) | `family_check(family, a, b)` | status |
| [`family_support`](#family_support) | `family_support(family, a, b)` | lo, hi |
| [`family_is_symmetric`](#family_is_symmetric) | `family_is_symmetric(family, a, b)` | out |
| [`recurrence_coefficients`](#recurrence_coefficients) | `recurrence_coefficients(family, a, b, k)` | alpha, beta |
| [`recurrence_table`](#recurrence_table) | `recurrence_table(family, a, b, len)` | alpha, beta |
| [`chebyshev_series`](#chebyshev_series) | `chebyshev_series(coeffs, x)` | out |
| [`legendre_series`](#legendre_series) | `legendre_series(coeffs, x)` | out |
| [`gauss_legendre`](#gauss_legendre) | `gauss_legendre(n)` | nodes, weights |
| [`gauss_chebyshev_t`](#gauss_chebyshev_t) | `gauss_chebyshev_t(n)` | nodes, weights |
| [`gauss_chebyshev_u`](#gauss_chebyshev_u) | `gauss_chebyshev_u(n)` | nodes, weights |
| [`gauss_lobatto_legendre`](#gauss_lobatto_legendre) | `gauss_lobatto_legendre(n)` | nodes, weights |
| [`gauss_radau_legendre`](#gauss_radau_legendre) | `gauss_radau_legendre(n)` | nodes, weights |
| [`gauss_hermite`](#gauss_hermite) | `gauss_hermite(n)` | nodes, weights |
| [`gauss_hermite_e`](#gauss_hermite_e) | `gauss_hermite_e(n)` | nodes, weights |
| [`gauss_laguerre`](#gauss_laguerre) | `gauss_laguerre(n)` | nodes, weights |
| [`gauss_gen_laguerre`](#gauss_gen_laguerre) | `gauss_gen_laguerre(alpha, n)` | nodes, weights |
| [`gauss_gegenbauer`](#gauss_gegenbauer) | `gauss_gegenbauer(lambda, n)` | nodes, weights |
| [`gauss_jacobi`](#gauss_jacobi) | `gauss_jacobi(alpha, beta, n)` | nodes, weights |
| [`gauss_from_recurrence`](#gauss_from_recurrence) | `gauss_from_recurrence(alpha, beta)` | nodes, weights |
| [`stieltjes`](#stieltjes) | `stieltjes(nodes, weights, m)` | alpha, beta |
| [`lanczos`](#lanczos) | `lanczos(nodes, weights, m)` | alpha, beta |
| [`assoc_legendre_p`](#assoc_legendre_p) | `assoc_legendre_p(l, m, x, phase)` | result |
| [`assoc_legendre_p_with_dtheta`](#assoc_legendre_p_with_dtheta) | `assoc_legendre_p_with_dtheta(l, m, theta, phase)` | result |
| [`assoc_legendre_p_orthonormal`](#assoc_legendre_p_orthonormal) | `assoc_legendre_p_orthonormal(l, m, x, phase)` | result |
| [`assoc_legendre_p_orthonormal_with_dtheta`](#assoc_legendre_p_orthonormal_with_dtheta) | `assoc_legendre_p_orthonormal_with_dtheta(l, m, theta, phase)` | result |
| [`assoc_legendre_p_schmidt`](#assoc_legendre_p_schmidt) | `assoc_legendre_p_schmidt(l, m, x, phase)` | result |
| [`assoc_legendre_p_schmidt_with_dtheta`](#assoc_legendre_p_schmidt_with_dtheta) | `assoc_legendre_p_schmidt_with_dtheta(l, m, theta, phase)` | result |
| [`complex_spherical_harmonic`](#complex_spherical_harmonic) | `complex_spherical_harmonic(l, m, theta, phi, phase)` | result |
| [`real_spherical_harmonic`](#real_spherical_harmonic) | `real_spherical_harmonic(l, m, theta, phi, phase)` | result |
| [`zernike_radial`](#zernike_radial) | `zernike_radial(n, m, rho)` | result |
| [`zernike_radial_with_derivative`](#zernike_radial_with_derivative) | `zernike_radial_with_derivative(n, m, rho)` | result |
| [`zernike`](#zernike) | `zernike(n, m, rho, theta, norm)` | result |
| [`zernike_with_gradient`](#zernike_with_gradient) | `zernike_with_gradient(n, m, x, y, norm)` | result |

### `version`

- **In plain words:** Tells you the version of the library as text.

- **Call:** `version()`
- **Inputs:** none.
- **Result:** text (char row), unit: none. The version of the library, for example `0.1.2`.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  This function gives no library error for valid arguments.

- **Example:**

  ```matlab
  disp(ricemath.orthopoly.version())
  ```

  Printed result:

  ```text
  0.1.2
  ```

- **Method:** It reads a fixed table in the C library.

### `max_order`

- **In plain words:** Tells you the largest order that the library accepts. It is 1,048,576.

- **Call:** `max_order()`
- **Inputs:** none.
- **Result:** real scalar, unit: none. The largest order.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  This function gives no library error for valid arguments.

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.max_order(), 12))
  ```

  Printed result:

  ```text
  1048576
  ```

- **Method:** It reads a fixed table in the C library.

### `status_name`

- **In plain words:** Gives you the name of a status code, for example `invalid_input` for 1. The error identifiers use these names.

- **Call:** `status_name(status)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `status` | real scalar, whole number | none | A status code of the library. | 0 to 9. |

- **Result:** text (char row), unit: none. The name of the status.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `status` is not a status code of the library (status_name only). | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(ricemath.orthopoly.status_name(1))
  ```

  Printed result:

  ```text
  invalid_input
  ```

- **Method:** It reads a fixed table in the C library.

### `legendre_p`

- **In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

- **Call:** `legendre_p(n, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar or array of whole numbers | none | The order of the polynomial. | 0 to 1,048,576. |
  | `x` | real scalar or array | none | The point where you want the value. | Finite. The usual range is -1 to 1 (see the family). |

- **Result:** value, unit: none (the unit of the curve for a series). The value of the function.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `n` is above `MAX_ORDER` (1,048,576). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.legendre_p(3, 0.5), 12))
  ```

  Printed result:

  ```text
  -0.4375
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `legendre_p_with_derivative`

- **In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `legendre_p_with_derivative(n, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar or array of whole numbers | none | The order of the polynomial. | 0 to 1,048,576. |
  | `x` | real scalar or array | none | The point where you want the value. | Finite. The usual range is -1 to 1 (see the family). |

- **Result:** a `struct` with these fields:

  - `value`: value, unit: none. The value of the polynomial.
  - `derivative`: value, unit: none. The slope of the polynomial at the same point.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `n` is above `MAX_ORDER` (1,048,576). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.legendre_p_with_derivative(3, 0.5);
  disp(mat2str(r.value, 12))
  disp(mat2str(r.derivative, 12))
  ```

  Printed result:

  ```text
  -0.4375
  0.375
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `legendre_p_all`

- **In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `legendre_p_all(x, len)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real scalar | none | The point where you want the values. | Finite. |
  | `len` | real scalar, whole number | none | The number of orders. The result has this many entries. | 1 to 1,048,577. |

- **Result:** column vector of `len` values, unit: none. Entry `k` is the value for order `k-1`.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `len` is 0. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `len` is more than 1,048,577 (the order is above `MAX_ORDER`). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.legendre_p_all(0.5, 4), 12))
  ```

  Printed result:

  ```text
  [1;0.5;-0.125;-0.4375]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_t`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

- **Call:** `chebyshev_t(n, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar or array of whole numbers | none | The order of the polynomial. | 0 to 1,048,576. |
  | `x` | real scalar or array | none | The point where you want the value. | Finite. The usual range is -1 to 1 (see the family). |

- **Result:** value, unit: none (the unit of the curve for a series). The value of the function.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `n` is above `MAX_ORDER` (1,048,576). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.chebyshev_t(4, 0.25), 12))
  ```

  Printed result:

  ```text
  0.53125
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_t_with_derivative`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `chebyshev_t_with_derivative(n, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar or array of whole numbers | none | The order of the polynomial. | 0 to 1,048,576. |
  | `x` | real scalar or array | none | The point where you want the value. | Finite. The usual range is -1 to 1 (see the family). |

- **Result:** a `struct` with these fields:

  - `value`: value, unit: none. The value of the polynomial.
  - `derivative`: value, unit: none. The slope of the polynomial at the same point.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `n` is above `MAX_ORDER` (1,048,576). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.chebyshev_t_with_derivative(4, 0.25);
  disp(mat2str(r.value, 12))
  disp(mat2str(r.derivative, 12))
  ```

  Printed result:

  ```text
  0.53125
  -3.5
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_t_all`

- **In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `chebyshev_t_all(x, len)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real scalar | none | The point where you want the values. | Finite. |
  | `len` | real scalar, whole number | none | The number of orders. The result has this many entries. | 1 to 1,048,577. |

- **Result:** column vector of `len` values, unit: none. Entry `k` is the value for order `k-1`.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `len` is 0. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `len` is more than 1,048,577 (the order is above `MAX_ORDER`). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.chebyshev_t_all(0.5, 4), 12))
  ```

  Printed result:

  ```text
  [1;0.5;-0.5;-1]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_u`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

- **Call:** `chebyshev_u(n, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar or array of whole numbers | none | The order of the polynomial. | 0 to 1,048,576. |
  | `x` | real scalar or array | none | The point where you want the value. | Finite. The usual range is -1 to 1 (see the family). |

- **Result:** value, unit: none (the unit of the curve for a series). The value of the function.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `n` is above `MAX_ORDER` (1,048,576). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.chebyshev_u(3, 0.5), 12))
  ```

  Printed result:

  ```text
  -1
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_u_with_derivative`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `chebyshev_u_with_derivative(n, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar or array of whole numbers | none | The order of the polynomial. | 0 to 1,048,576. |
  | `x` | real scalar or array | none | The point where you want the value. | Finite. The usual range is -1 to 1 (see the family). |

- **Result:** a `struct` with these fields:

  - `value`: value, unit: none. The value of the polynomial.
  - `derivative`: value, unit: none. The slope of the polynomial at the same point.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `n` is above `MAX_ORDER` (1,048,576). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.chebyshev_u_with_derivative(3, 0.5);
  disp(mat2str(r.value, 12))
  disp(mat2str(r.derivative, 12))
  ```

  Printed result:

  ```text
  -1
  2
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_u_all`

- **In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `chebyshev_u_all(x, len)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real scalar | none | The point where you want the values. | Finite. |
  | `len` | real scalar, whole number | none | The number of orders. The result has this many entries. | 1 to 1,048,577. |

- **Result:** column vector of `len` values, unit: none. Entry `k` is the value for order `k-1`.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `len` is 0. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `len` is more than 1,048,577 (the order is above `MAX_ORDER`). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.chebyshev_u_all(0.5, 4), 12))
  ```

  Printed result:

  ```text
  [1;1;0;-1]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_h`

- **In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

- **Call:** `hermite_h(n, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar or array of whole numbers | none | The order of the polynomial. | 0 to 1,048,576. |
  | `x` | real scalar or array | none | The point where you want the value. | Finite. The usual range is -1 to 1 (see the family). |

- **Result:** value, unit: none (the unit of the curve for a series). The value of the function.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `n` is above `MAX_ORDER` (1,048,576). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.hermite_h(3, 1), 12))
  ```

  Printed result:

  ```text
  -4
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_h_with_derivative`

- **In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `hermite_h_with_derivative(n, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar or array of whole numbers | none | The order of the polynomial. | 0 to 1,048,576. |
  | `x` | real scalar or array | none | The point where you want the value. | Finite. The usual range is -1 to 1 (see the family). |

- **Result:** a `struct` with these fields:

  - `value`: value, unit: none. The value of the polynomial.
  - `derivative`: value, unit: none. The slope of the polynomial at the same point.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `n` is above `MAX_ORDER` (1,048,576). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.hermite_h_with_derivative(3, 1);
  disp(mat2str(r.value, 12))
  disp(mat2str(r.derivative, 12))
  ```

  Printed result:

  ```text
  -4
  12
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_h_all`

- **In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `hermite_h_all(x, len)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real scalar | none | The point where you want the values. | Finite. |
  | `len` | real scalar, whole number | none | The number of orders. The result has this many entries. | 1 to 1,048,577. |

- **Result:** column vector of `len` values, unit: none. Entry `k` is the value for order `k-1`.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `len` is 0. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `len` is more than 1,048,577 (the order is above `MAX_ORDER`). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.hermite_h_all(0.5, 4), 12))
  ```

  Printed result:

  ```text
  [1;1;-1;-5]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_he`

- **In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

- **Call:** `hermite_he(n, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar or array of whole numbers | none | The order of the polynomial. | 0 to 1,048,576. |
  | `x` | real scalar or array | none | The point where you want the value. | Finite. The usual range is -1 to 1 (see the family). |

- **Result:** value, unit: none (the unit of the curve for a series). The value of the function.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `n` is above `MAX_ORDER` (1,048,576). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.hermite_he(3, 1), 12))
  ```

  Printed result:

  ```text
  -2
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_he_with_derivative`

- **In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `hermite_he_with_derivative(n, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar or array of whole numbers | none | The order of the polynomial. | 0 to 1,048,576. |
  | `x` | real scalar or array | none | The point where you want the value. | Finite. The usual range is -1 to 1 (see the family). |

- **Result:** a `struct` with these fields:

  - `value`: value, unit: none. The value of the polynomial.
  - `derivative`: value, unit: none. The slope of the polynomial at the same point.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `n` is above `MAX_ORDER` (1,048,576). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.hermite_he_with_derivative(3, 1);
  disp(mat2str(r.value, 12))
  disp(mat2str(r.derivative, 12))
  ```

  Printed result:

  ```text
  -2
  0
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_he_all`

- **In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `hermite_he_all(x, len)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real scalar | none | The point where you want the values. | Finite. |
  | `len` | real scalar, whole number | none | The number of orders. The result has this many entries. | 1 to 1,048,577. |

- **Result:** column vector of `len` values, unit: none. Entry `k` is the value for order `k-1`.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `len` is 0. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `len` is more than 1,048,577 (the order is above `MAX_ORDER`). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.hermite_he_all(0.5, 4), 12))
  ```

  Printed result:

  ```text
  [1;0.5;-0.75;-1.375]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerre_l`

- **In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

- **Call:** `laguerre_l(n, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar or array of whole numbers | none | The order of the polynomial. | 0 to 1,048,576. |
  | `x` | real scalar or array | none | The point where you want the value. | Finite. The usual range is -1 to 1 (see the family). |

- **Result:** value, unit: none (the unit of the curve for a series). The value of the function.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `n` is above `MAX_ORDER` (1,048,576). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.laguerre_l(2, 2), 12))
  ```

  Printed result:

  ```text
  -1
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerre_l_with_derivative`

- **In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `laguerre_l_with_derivative(n, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar or array of whole numbers | none | The order of the polynomial. | 0 to 1,048,576. |
  | `x` | real scalar or array | none | The point where you want the value. | Finite. The usual range is -1 to 1 (see the family). |

- **Result:** a `struct` with these fields:

  - `value`: value, unit: none. The value of the polynomial.
  - `derivative`: value, unit: none. The slope of the polynomial at the same point.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `n` is above `MAX_ORDER` (1,048,576). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.laguerre_l_with_derivative(2, 2);
  disp(mat2str(r.value, 12))
  disp(mat2str(r.derivative, 12))
  ```

  Printed result:

  ```text
  -1
  0
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerre_l_all`

- **In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `laguerre_l_all(x, len)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real scalar | none | The point where you want the values. | Finite. |
  | `len` | real scalar, whole number | none | The number of orders. The result has this many entries. | 1 to 1,048,577. |

- **Result:** column vector of `len` values, unit: none. Entry `k` is the value for order `k-1`.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `len` is 0. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `len` is more than 1,048,577 (the order is above `MAX_ORDER`). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.laguerre_l_all(0.5, 4), 12))
  ```

  Printed result:

  ```text
  [1;0.5;0.125;-0.145833333333]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gen_laguerre_l`

- **In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

- **Call:** `gen_laguerre_l(n, alpha, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar or array of whole numbers | none | The order of the polynomial. | 0 to 1,048,576. |
  | `alpha` | real scalar | none | A shape parameter of the family. | Greater than -1. Finite. |
  | `x` | real scalar or array | none | The point where you want the value. | Finite. The usual range is -1 to 1 (see the family). |

- **Result:** value, unit: none (the unit of the curve for a series). The value of the function.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `n` is above `MAX_ORDER` (1,048,576). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `alpha` is NaN, infinite or outside its allowed range. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.gen_laguerre_l(2, 0.5, 2), 12))
  ```

  Printed result:

  ```text
  -1.125
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gen_laguerre_l_with_derivative`

- **In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `gen_laguerre_l_with_derivative(n, alpha, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar or array of whole numbers | none | The order of the polynomial. | 0 to 1,048,576. |
  | `alpha` | real scalar | none | A shape parameter of the family. | Greater than -1. Finite. |
  | `x` | real scalar or array | none | The point where you want the value. | Finite. The usual range is -1 to 1 (see the family). |

- **Result:** a `struct` with these fields:

  - `value`: value, unit: none. The value of the polynomial.
  - `derivative`: value, unit: none. The slope of the polynomial at the same point.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `n` is above `MAX_ORDER` (1,048,576). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `alpha` is NaN, infinite or outside its allowed range. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.gen_laguerre_l_with_derivative(2, 0.5, 2);
  disp(mat2str(r.value, 12))
  disp(mat2str(r.derivative, 12))
  ```

  Printed result:

  ```text
  -1.125
  -0.5
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gen_laguerre_l_all`

- **In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `gen_laguerre_l_all(alpha, x, len)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | real scalar | none | A shape parameter of the family. | Greater than -1. Finite. |
  | `x` | real scalar | none | The point where you want the values. | Finite. |
  | `len` | real scalar, whole number | none | The number of orders. The result has this many entries. | 1 to 1,048,577. |

- **Result:** column vector of `len` values, unit: none. Entry `k` is the value for order `k-1`.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `len` is 0. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `len` is more than 1,048,577 (the order is above `MAX_ORDER`). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `alpha` is NaN, infinite or outside its allowed range. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.gen_laguerre_l_all(0.5, 0.5, 4), 12))
  ```

  Printed result:

  ```text
  [1;1;0.75;0.416666666667]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauer_c`

- **In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

- **Call:** `gegenbauer_c(n, lambda, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar or array of whole numbers | none | The order of the polynomial. | 0 to 1,048,576. |
  | `lambda` | real scalar | none | The shape parameter of the Gegenbauer family. | Greater than -1/2 and not 0. Finite. |
  | `x` | real scalar or array | none | The point where you want the value. | Finite. The usual range is -1 to 1 (see the family). |

- **Result:** value, unit: none (the unit of the curve for a series). The value of the function.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `n` is above `MAX_ORDER` (1,048,576). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `lambda` is NaN, infinite or outside its allowed range. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.gegenbauer_c(3, 1.5, 0.5), 12))
  ```

  Printed result:

  ```text
  -1.5625
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauer_c_with_derivative`

- **In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `gegenbauer_c_with_derivative(n, lambda, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar or array of whole numbers | none | The order of the polynomial. | 0 to 1,048,576. |
  | `lambda` | real scalar | none | The shape parameter of the Gegenbauer family. | Greater than -1/2 and not 0. Finite. |
  | `x` | real scalar or array | none | The point where you want the value. | Finite. The usual range is -1 to 1 (see the family). |

- **Result:** a `struct` with these fields:

  - `value`: value, unit: none. The value of the polynomial.
  - `derivative`: value, unit: none. The slope of the polynomial at the same point.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `n` is above `MAX_ORDER` (1,048,576). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `lambda` is NaN, infinite or outside its allowed range. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.gegenbauer_c_with_derivative(3, 1.5, 0.5);
  disp(mat2str(r.value, 12))
  disp(mat2str(r.derivative, 12))
  ```

  Printed result:

  ```text
  -1.5625
  5.625
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauer_c_all`

- **In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `gegenbauer_c_all(lambda, x, len)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | real scalar | none | The shape parameter of the Gegenbauer family. | Greater than -1/2 and not 0. Finite. |
  | `x` | real scalar | none | The point where you want the values. | Finite. |
  | `len` | real scalar, whole number | none | The number of orders. The result has this many entries. | 1 to 1,048,577. |

- **Result:** column vector of `len` values, unit: none. Entry `k` is the value for order `k-1`.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `len` is 0. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `len` is more than 1,048,577 (the order is above `MAX_ORDER`). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `lambda` is NaN, infinite or outside its allowed range. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.gegenbauer_c_all(1.5, 0.5, 4), 12))
  ```

  Printed result:

  ```text
  [1;1.5;0.375;-1.5625]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobi_p`

- **In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

- **Call:** `jacobi_p(n, alpha, beta, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar or array of whole numbers | none | The order of the polynomial. | 0 to 1,048,576. |
  | `alpha` | real scalar | none | A shape parameter of the family. | Greater than -1. Finite. |
  | `beta` | real scalar | none | A shape parameter of the family. | Greater than -1. Finite. |
  | `x` | real scalar or array | none | The point where you want the value. | Finite. The usual range is -1 to 1 (see the family). |

- **Result:** value, unit: none (the unit of the curve for a series). The value of the function.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `n` is above `MAX_ORDER` (1,048,576). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `alpha` is NaN, infinite or outside its allowed range. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `beta` is NaN, infinite or outside its allowed range. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.jacobi_p(2, 0.5, 1.5, 0.25), 12))
  ```

  Printed result:

  ```text
  -0.703125
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobi_p_with_derivative`

- **In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `jacobi_p_with_derivative(n, alpha, beta, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar or array of whole numbers | none | The order of the polynomial. | 0 to 1,048,576. |
  | `alpha` | real scalar | none | A shape parameter of the family. | Greater than -1. Finite. |
  | `beta` | real scalar | none | A shape parameter of the family. | Greater than -1. Finite. |
  | `x` | real scalar or array | none | The point where you want the value. | Finite. The usual range is -1 to 1 (see the family). |

- **Result:** a `struct` with these fields:

  - `value`: value, unit: none. The value of the polynomial.
  - `derivative`: value, unit: none. The slope of the polynomial at the same point.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `n` is above `MAX_ORDER` (1,048,576). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `alpha` is NaN, infinite or outside its allowed range. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `beta` is NaN, infinite or outside its allowed range. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.jacobi_p_with_derivative(2, 0.5, 1.5, 0.25);
  disp(mat2str(r.value, 12))
  disp(mat2str(r.derivative, 12))
  ```

  Printed result:

  ```text
  -0.703125
  0.625
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobi_p_all`

- **In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `jacobi_p_all(alpha, beta, x, len)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | real scalar | none | A shape parameter of the family. | Greater than -1. Finite. |
  | `beta` | real scalar | none | A shape parameter of the family. | Greater than -1. Finite. |
  | `x` | real scalar | none | The point where you want the values. | Finite. |
  | `len` | real scalar, whole number | none | The number of orders. The result has this many entries. | 1 to 1,048,577. |

- **Result:** column vector of `len` values, unit: none. Entry `k` is the value for order `k-1`.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `len` is 0. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `len` is more than 1,048,577 (the order is above `MAX_ORDER`). | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `alpha` is NaN, infinite or outside its allowed range. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `beta` is NaN, infinite or outside its allowed range. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.jacobi_p_all(0.5, 1.5, 0.25, 4), 12))
  ```

  Printed result:

  ```text
  [1;0;-0.703125;-0.2734375]
  ```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `family_check`

- **In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

- **Call:** `family_check(family, a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | real scalar, whole number | none | The code of the family: 0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H, 4 Hermite He, 5 generalized Laguerre, 6 Gegenbauer, 7 Jacobi. | 0 to 7. Other codes give the error `unknown_family`. |
  | `a` | real scalar | none | The first shape parameter: alpha for Laguerre and Jacobi, lambda for Gegenbauer. The other families ignore it. Use 0 then. | Finite. The limits of the family hold. |
  | `b` | real scalar | none | The second shape parameter: beta for Jacobi. The other families ignore it. Use 0 then. | Finite. Greater than -1 for Jacobi. |

- **Result:** whole number, unit: none. 0 when the parameters are allowed.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | A shape parameter is NaN, infinite or outside its allowed range. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.family_check(7, 0.5, 1.5), 12))
  ```

  Printed result:

  ```text
  0
  ```

- **Method:** It compares each parameter with its bound.

### `family_support`

- **In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

- **Call:** `family_support(family, a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | real scalar, whole number | none | The code of the family: 0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H, 4 Hermite He, 5 generalized Laguerre, 6 Gegenbauer, 7 Jacobi. | 0 to 7. Other codes give the error `unknown_family`. |
  | `a` | real scalar | none | The first shape parameter: alpha for Laguerre and Jacobi, lambda for Gegenbauer. The other families ignore it. Use 0 then. | Finite. The limits of the family hold. |
  | `b` | real scalar | none | The second shape parameter: beta for Jacobi. The other families ignore it. Use 0 then. | Finite. Greater than -1 for Jacobi. |

- **Result:** a `struct` with these fields:

  - `lo`: value, unit: none. The lower end of the support.
  - `hi`: value, unit: none. The upper end of the support.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | It does not fail. It does not check the parameters. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.family_support(5, 0.5, 0);
  disp(mat2str(r.lo, 12))
  disp(mat2str(r.hi, 12))
  ```

  Printed result:

  ```text
  0
  Inf
  ```

- **Method:** It reads the range from a table of families.

### `family_is_symmetric`

- **In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

- **Call:** `family_is_symmetric(family, a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | real scalar, whole number | none | The code of the family: 0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H, 4 Hermite He, 5 generalized Laguerre, 6 Gegenbauer, 7 Jacobi. | 0 to 7. Other codes give the error `unknown_family`. |
  | `a` | real scalar | none | The first shape parameter: alpha for Laguerre and Jacobi, lambda for Gegenbauer. The other families ignore it. Use 0 then. | Finite. The limits of the family hold. |
  | `b` | real scalar | none | The second shape parameter: beta for Jacobi. The other families ignore it. Use 0 then. | Finite. Greater than -1 for Jacobi. |

- **Result:** value, unit: none (the unit of the curve for a series). The value of the function.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | It does not fail. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.family_is_symmetric(0, 0, 0), 12))
  ```

  Printed result:

  ```text
  1
  ```

- **Method:** It reads the answer from a table of families.

### `recurrence_coefficients`

- **In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

- **Call:** `recurrence_coefficients(family, a, b, k)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | real scalar, whole number | none | The code of the family: 0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H, 4 Hermite He, 5 generalized Laguerre, 6 Gegenbauer, 7 Jacobi. | 0 to 7. Other codes give the error `unknown_family`. |
  | `a` | real scalar | none | The first shape parameter: alpha for Laguerre and Jacobi, lambda for Gegenbauer. The other families ignore it. Use 0 then. | Finite. The limits of the family hold. |
  | `b` | real scalar | none | The second shape parameter: beta for Jacobi. The other families ignore it. Use 0 then. | Finite. Greater than -1 for Jacobi. |
  | `k` | real scalar, whole number | none | The number of coefficient pairs that you want. | 1 to 1,048,576. |

- **Result:** a `struct` with these fields:

  - `alpha`: vector, unit: none. The recurrence coefficients alpha.
  - `beta`: vector, unit: none. The recurrence coefficients beta.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `k` is above `MAX_ORDER`. | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | A shape parameter of `family` is NaN, infinite or outside its allowed range. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.recurrence_coefficients(0, 0, 0, 3);
  disp(mat2str(r.alpha, 12))
  disp(mat2str(r.beta, 12))
  ```

  Printed result:

  ```text
  0
  0.257142857143
  ```

- **Method:** It uses closed formulas for each family.

### `recurrence_coefficients_u`

- **In plain words:** Tells you the two recurrence numbers `alpha_k` and `beta_k` of `recurrence_coefficients` for family parameters with an uncertainty, together with the uncertainty of each result. Use it when a parameter of the family is a measured number.

- **Call:** `recurrence_coefficients(family, a, b, k)`, where `a` or `b` (or both) is a measured scalar `struct` with the fields `value` and `std_dev`. `family` and `k` stay plain numbers. The result is a `struct` with the fields `alpha` and `beta`, each a measured result with `value`, `std_dev`, `gradient` (with respect to `a` and `b`) and `unavailable`. A bad `std_dev` throws `ricemath:orthopoly:bad_std_dev`; an invalid parameter throws `ricemath:orthopoly:invalid_input`.

### `recurrence_coefficients_propagate`

- **In plain words:** Tells you `alpha_k` and `beta_k` with their uncertainty and the full gradient. Use it when the two family parameters are correlated or when you need the partial derivatives.

- **Call:** the same call as `recurrence_coefficients_u`. The MATLAB binding passes the standard deviations with no correlation: `a` and `b` are independent. The gradient field holds the partial derivatives.

### `recurrence_table`

- **In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

- **Call:** `recurrence_table(family, a, b, len)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | real scalar, whole number | none | The code of the family: 0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H, 4 Hermite He, 5 generalized Laguerre, 6 Gegenbauer, 7 Jacobi. | 0 to 7. Other codes give the error `unknown_family`. |
  | `a` | real scalar | none | The first shape parameter: alpha for Laguerre and Jacobi, lambda for Gegenbauer. The other families ignore it. Use 0 then. | Finite. The limits of the family hold. |
  | `b` | real scalar | none | The second shape parameter: beta for Jacobi. The other families ignore it. Use 0 then. | Finite. Greater than -1 for Jacobi. |
  | `len` | real scalar, whole number | none | The number of orders. The result has this many entries. | 1 to 1,048,577. |

- **Result:** a `struct` with these fields:

  - `alpha`: vector, unit: none. The recurrence coefficients alpha.
  - `beta`: vector, unit: none. The recurrence coefficients beta.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `alpha` is empty. | `ricemath:orthopoly:empty_slice` | Give at least one entry. |
  | `alpha` has more than 1,048,577 entries. | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `beta` and `alpha` have different lengths. | `ricemath:orthopoly:length_mismatch` | Give vectors of the same length. |
  | A shape parameter of `family` is NaN, infinite or outside its allowed range. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.recurrence_table(5, 0.5, 0, 3);
  disp(mat2str(r.alpha, 12))
  disp(mat2str(r.beta, 12))
  ```

  Printed result:

  ```text
  [1.5;3.5;5.5]
  [0.886226925453;1.5;5]
  ```

- **Method:** It uses closed formulas for each family.

### `chebyshev_series`

- **In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

- **Call:** `chebyshev_series(coeffs, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | real vector | unit of the curve | The factor of each polynomial. Entry `k` goes with order `k-1` (MATLAB counts from 1). | 1 to 1,048,577 entries. Each entry finite. |
  | `x` | real scalar or array | none | The point. | Finite. The accuracy limits hold for -1 to 1. |

- **Result:** value, unit: none (the unit of the curve for a series). The value of the function.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `coeffs` is empty. | `ricemath:orthopoly:empty_slice` | Give at least one entry. |
  | `coeffs` has more than 1,048,577 entries. | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | An entry of `coeffs` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.chebyshev_series([1 2 3], 0.5), 12))
  ```

  Printed result:

  ```text
  0.5
  ```

- **Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### `legendre_series`

- **In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

- **Call:** `legendre_series(coeffs, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | real vector | unit of the curve | The factor of each polynomial. Entry `k` goes with order `k-1` (MATLAB counts from 1). | 1 to 1,048,577 entries. Each entry finite. |
  | `x` | real scalar or array | none | The point. | Finite. The accuracy limits hold for -1 to 1. |

- **Result:** value, unit: none (the unit of the curve for a series). The value of the function.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `coeffs` is empty. | `ricemath:orthopoly:empty_slice` | Give at least one entry. |
  | `coeffs` has more than 1,048,577 entries. | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | An entry of `coeffs` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | `x` is NaN or infinite. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.legendre_series([1 2 3], 0.5), 12))
  ```

  Printed result:

  ```text
  1.625
  ```

- **Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### `gauss_legendre`

- **In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

- **Call:** `gauss_legendre(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar, whole number | none | The number of nodes of the rule. | 1 to 1,048,576. |

- **Result:** a `struct` with these fields:

  - `nodes`: vector, unit: unit of the variable. The points of the rule.
  - `weights`: vector, unit: none. The factor of each point.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `nodes` is empty. | `ricemath:orthopoly:empty_slice` | Give at least one entry. |
  | `nodes` has more than 1,048,576 entries. | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `weights` has a different length than `nodes`. | `ricemath:orthopoly:length_mismatch` | Give vectors of the same length. |
  | The method does not converge. | `ricemath:orthopoly:no_convergence` | Report this case on the issues page. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.gauss_legendre(3);
  disp(mat2str(r.nodes, 12))
  disp(mat2str(r.weights, 12))
  ```

  Printed result:

  ```text
  [-0.774596669241;0;0.774596669241]
  [0.555555555556;0.888888888889;0.555555555556]
  ```

- **Method:** It refines each node with Newton steps on the Legendre polynomial.

### `gauss_chebyshev_t`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

- **Call:** `gauss_chebyshev_t(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar, whole number | none | The number of nodes of the rule. | 1 to 1,048,576. |

- **Result:** a `struct` with these fields:

  - `nodes`: vector, unit: unit of the variable. The points of the rule.
  - `weights`: vector, unit: none. The factor of each point.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `nodes` is empty. | `ricemath:orthopoly:empty_slice` | Give at least one entry. |
  | `nodes` has more than 1,048,576 entries. | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `weights` has a different length than `nodes`. | `ricemath:orthopoly:length_mismatch` | Give vectors of the same length. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.gauss_chebyshev_t(3);
  disp(mat2str(r.nodes, 12))
  disp(mat2str(r.weights, 12))
  ```

  Printed result:

  ```text
  [-0.866025403784;0;0.866025403784]
  [1.0471975512;1.0471975512;1.0471975512]
  ```

- **Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### `gauss_chebyshev_u`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

- **Call:** `gauss_chebyshev_u(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar, whole number | none | The number of nodes of the rule. | 1 to 1,048,576. |

- **Result:** a `struct` with these fields:

  - `nodes`: vector, unit: unit of the variable. The points of the rule.
  - `weights`: vector, unit: none. The factor of each point.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `nodes` is empty. | `ricemath:orthopoly:empty_slice` | Give at least one entry. |
  | `nodes` has more than 1,048,576 entries. | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `weights` has a different length than `nodes`. | `ricemath:orthopoly:length_mismatch` | Give vectors of the same length. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.gauss_chebyshev_u(3);
  disp(mat2str(r.nodes, 12))
  disp(mat2str(r.weights, 12))
  ```

  Printed result:

  ```text
  [-0.707106781187;0;0.707106781187]
  [0.392699081699;0.785398163397;0.392699081699]
  ```

- **Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### `gauss_lobatto_legendre`

- **In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

- **Call:** `gauss_lobatto_legendre(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar, whole number | none | The number of nodes of the rule. | 1 to 1,048,576. |

- **Result:** a `struct` with these fields:

  - `nodes`: vector, unit: unit of the variable. The points of the rule.
  - `weights`: vector, unit: none. The factor of each point.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `nodes` is empty. | `ricemath:orthopoly:empty_slice` | Give at least one entry. |
  | `nodes` has more than 1,048,576 entries. | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `weights` has a different length than `nodes`. | `ricemath:orthopoly:length_mismatch` | Give vectors of the same length. |
  | `nodes` has exactly 1 entry. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | The Newton steps do not converge in 64 steps. Then the outputs may be partly written. | `ricemath:orthopoly:no_convergence` | Report this case on the issues page. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.gauss_lobatto_legendre(4);
  disp(mat2str(r.nodes, 12))
  disp(mat2str(r.weights, 12))
  ```

  Printed result:

  ```text
  [-1;-0.4472135955;0.4472135955;1]
  [0.166666666667;0.833333333333;0.833333333333;0.166666666667]
  ```

- **Method:** It finds the inner nodes with Newton steps on the slope of a Legendre polynomial.

### `gauss_radau_legendre`

- **In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

- **Call:** `gauss_radau_legendre(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar, whole number | none | The number of nodes of the rule. | 1 to 1,048,576. |

- **Result:** a `struct` with these fields:

  - `nodes`: vector, unit: unit of the variable. The points of the rule.
  - `weights`: vector, unit: none. The factor of each point.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `nodes` is empty. | `ricemath:orthopoly:empty_slice` | Give at least one entry. |
  | `nodes` has more than 1,048,576 entries. | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `weights` has a different length than `nodes`. | `ricemath:orthopoly:length_mismatch` | Give vectors of the same length. |
  | The Newton steps do not converge in 64 steps. Then the outputs may be partly written. | `ricemath:orthopoly:no_convergence` | Report this case on the issues page. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.gauss_radau_legendre(3);
  disp(mat2str(r.nodes, 12))
  disp(mat2str(r.weights, 12))
  ```

  Printed result:

  ```text
  [-1;-0.289897948557;0.689897948557]
  [0.222222222222;1.02497165238;0.752806125401]
  ```

- **Method:** It finds the other nodes with Newton steps on a mix of two Legendre polynomials.

### `gauss_hermite`

- **In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

- **Call:** `gauss_hermite(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar, whole number | none | The number of nodes of the rule. | 1 to 1,048,576. |

- **Result:** a `struct` with these fields:

  - `nodes`: vector, unit: unit of the variable. The points of the rule.
  - `weights`: vector, unit: none. The factor of each point.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `nodes` is empty. | `ricemath:orthopoly:empty_slice` | Give at least one entry. |
  | `nodes` has more than 1,048,576 entries. | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `weights` or `work` has a different length than `nodes`. | `ricemath:orthopoly:length_mismatch` | Give vectors of the same length. |
  | The method does not converge, or a node or weight cannot be stored as a number of the chosen type. | `ricemath:orthopoly:no_convergence` | Report this case on the issues page. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.gauss_hermite(3);
  disp(mat2str(r.nodes, 12))
  disp(mat2str(r.weights, 12))
  ```

  Printed result:

  ```text
  [-1.22474487139;0;1.22474487139]
  [0.295408975151;1.1816359006;0.295408975151]
  ```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_hermite_e`

- **In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

- **Call:** `gauss_hermite_e(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar, whole number | none | The number of nodes of the rule. | 1 to 1,048,576. |

- **Result:** a `struct` with these fields:

  - `nodes`: vector, unit: unit of the variable. The points of the rule.
  - `weights`: vector, unit: none. The factor of each point.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `nodes` is empty. | `ricemath:orthopoly:empty_slice` | Give at least one entry. |
  | `nodes` has more than 1,048,576 entries. | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `weights` or `work` has a different length than `nodes`. | `ricemath:orthopoly:length_mismatch` | Give vectors of the same length. |
  | The method does not converge, or a node or weight cannot be stored as a number of the chosen type. | `ricemath:orthopoly:no_convergence` | Report this case on the issues page. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.gauss_hermite_e(3);
  disp(mat2str(r.nodes, 12))
  disp(mat2str(r.weights, 12))
  ```

  Printed result:

  ```text
  [-1.73205080757;0;1.73205080757]
  [0.417771379105;1.67108551642;0.417771379105]
  ```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_laguerre`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

- **Call:** `gauss_laguerre(n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar, whole number | none | The number of nodes of the rule. | 1 to 1,048,576. |

- **Result:** a `struct` with these fields:

  - `nodes`: vector, unit: unit of the variable. The points of the rule.
  - `weights`: vector, unit: none. The factor of each point.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `nodes` is empty. | `ricemath:orthopoly:empty_slice` | Give at least one entry. |
  | `nodes` has more than 1,048,576 entries. | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `weights` or `work` has a different length than `nodes`. | `ricemath:orthopoly:length_mismatch` | Give vectors of the same length. |
  | The method does not converge, or a node or weight cannot be stored as a number of the chosen type. | `ricemath:orthopoly:no_convergence` | Report this case on the issues page. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.gauss_laguerre(3);
  disp(mat2str(r.nodes, 12))
  disp(mat2str(r.weights, 12))
  ```

  Printed result:

  ```text
  [0.415774556783;2.29428036028;6.28994508294]
  [0.711093009929;0.278517733569;0.0103892565016]
  ```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_gen_laguerre`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

- **Call:** `gauss_gen_laguerre(alpha, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | real scalar | none | The shape parameter of the Laguerre family. | Greater than -1. Finite. |
  | `n` | real scalar, whole number | none | The number of nodes of the rule. | 1 to 1,048,576. |

- **Result:** a `struct` with these fields:

  - `nodes`: vector, unit: unit of the variable. The points of the rule.
  - `weights`: vector, unit: none. The factor of each point.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `nodes` is empty. | `ricemath:orthopoly:empty_slice` | Give at least one entry. |
  | `nodes` has more than 1,048,576 entries. | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `weights` or `work` has a different length than `nodes`. | `ricemath:orthopoly:length_mismatch` | Give vectors of the same length. |
  | `alpha` is NaN, infinite or outside its allowed range. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | The method does not converge, or a node or weight cannot be stored as a number of the chosen type. | `ricemath:orthopoly:no_convergence` | Report this case on the issues page. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.gauss_gen_laguerre(0.5, 3);
  disp(mat2str(r.nodes, 12))
  disp(mat2str(r.weights, 12))
  ```

  Printed result:

  ```text
  [0.666325907702;2.80077505415;7.03289903815]
  [0.56718627784;0.305371768845;0.0136688787679]
  ```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_gegenbauer`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

- **Call:** `gauss_gegenbauer(lambda, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | real scalar | none | The shape parameter of the Gegenbauer family. | Greater than -1/2 and not 0. Finite. |
  | `n` | real scalar, whole number | none | The number of nodes of the rule. | 1 to 1,048,576. |

- **Result:** a `struct` with these fields:

  - `nodes`: vector, unit: unit of the variable. The points of the rule.
  - `weights`: vector, unit: none. The factor of each point.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `nodes` is empty. | `ricemath:orthopoly:empty_slice` | Give at least one entry. |
  | `nodes` has more than 1,048,576 entries. | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `weights` or `work` has a different length than `nodes`. | `ricemath:orthopoly:length_mismatch` | Give vectors of the same length. |
  | `lambda` is NaN, infinite or outside its allowed range. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | The method does not converge, or a node or weight cannot be stored as a number of the chosen type. | `ricemath:orthopoly:no_convergence` | Report this case on the issues page. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.gauss_gegenbauer(1.5, 3);
  disp(mat2str(r.nodes, 12))
  disp(mat2str(r.weights, 12))
  ```

  Printed result:

  ```text
  [-0.654653670708;0;0.654653670708]
  [0.311111111111;0.711111111111;0.311111111111]
  ```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_jacobi`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

- **Call:** `gauss_jacobi(alpha, beta, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | real scalar | none | A shape parameter of the family. | Greater than -1. Finite. |
  | `beta` | real scalar | none | A shape parameter of the family. | Greater than -1. Finite. |
  | `n` | real scalar, whole number | none | The number of nodes of the rule. | 1 to 1,048,576. |

- **Result:** a `struct` with these fields:

  - `nodes`: vector, unit: unit of the variable. The points of the rule.
  - `weights`: vector, unit: none. The factor of each point.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `nodes` is empty. | `ricemath:orthopoly:empty_slice` | Give at least one entry. |
  | `nodes` has more than 1,048,576 entries. | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `weights` or `work` has a different length than `nodes`. | `ricemath:orthopoly:length_mismatch` | Give vectors of the same length. |
  | `alpha` or `beta` is NaN, infinite or outside its allowed range. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | The method does not converge, or a node or weight cannot be stored as a number of the chosen type. | `ricemath:orthopoly:no_convergence` | Report this case on the issues page. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.gauss_jacobi(0.5, 1.5, 3);
  disp(mat2str(r.nodes, 12))
  disp(mat2str(r.weights, 12))
  ```

  Printed result:

  ```text
  [-0.537986204352;0.152828863865;0.760157340487]
  [0.241593923126;0.803073960008;0.526128443661]
  ```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_from_recurrence`

- **In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

- **Call:** `gauss_from_recurrence(alpha, beta)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | real vector | none | The recurrence coefficients alpha. | 1 or more entries. Finite. |
  | `beta` | real vector | none | The recurrence coefficients beta. `beta(1)` is the total mass. | Same length as `alpha`. Finite. Above 0. |

- **Result:** a `struct` with these fields:

  - `nodes`: vector, unit: unit of the variable. The points of the rule.
  - `weights`: vector, unit: none. The factor of each point.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `alpha` (the first list) is empty. | `ricemath:orthopoly:empty_slice` | Give at least one entry. |
  | The length is above 1,048,576. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | The five lists have different lengths. | `ricemath:orthopoly:length_mismatch` | Give vectors of the same length. |
  | An entry of `alpha` is NaN or infinite, or an entry of `beta` is NaN, infinite or not above 0. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | The method uses more than 30 times the length of QL sweeps, a value overflows, or a node or weight cannot be stored. | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.gauss_from_recurrence([0 0 0], [2 0.333333333333 0.266666666667]);
  disp(mat2str(r.nodes, 12))
  disp(mat2str(r.weights, 12))
  ```

  Printed result:

  ```text
  [-0.774596669241;0;0.774596669241]
  [0.555555555555;0.88888888889;0.555555555555]
  ```

- **Method:** It finds the nodes as the eigenvalues of a small matrix that the coefficients make (Golub–Welsch method).

### `stieltjes`

- **In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

- **Call:** `stieltjes(nodes, weights, m)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nodes` | real vector | unit of your variable | The points of the measure. | 1 to 1,048,576 entries. Each finite. |
  | `weights` | real vector | mass | The mass of each point. | Same length as `nodes`. Each finite and greater than 0. |
  | `m` | real scalar, whole number | none | The number of coefficient pairs that you want. | 1 up to the number of nodes. |

- **Result:** a `struct` with these fields:

  - `alpha`: vector, unit: none. The recurrence coefficients alpha.
  - `beta`: vector, unit: none. The recurrence coefficients beta.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `nodes` is empty. | `ricemath:orthopoly:empty_slice` | Give at least one entry. |
  | `nodes` has more than 1,048,576 entries. | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `weights`, `alpha`, `beta` or `work` has a wrong length. | `ricemath:orthopoly:length_mismatch` | Give vectors of the same length. |
  | A node is NaN or infinite, or a weight is NaN, infinite or not above 0. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |
  | A residual norm is not above 0 or is not finite. This happens when there are too few different points. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.stieltjes([-1 0 1 2], [1 2 2 1], 3);
  disp(mat2str(r.alpha, 12))
  disp(mat2str(r.beta, 12))
  ```

  Printed result:

  ```text
  [0.5;0.5;0.5]
  [6;0.916666666667;0.969696969697]
  ```

- **Method:** It builds each polynomial from the two before it and measures its size with the weights (the discrete Stieltjes procedure).

### `lanczos`

- **In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

- **Call:** `lanczos(nodes, weights, m)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nodes` | real vector | unit of your variable | The points of the measure. | 1 to 1,048,576 entries. Each finite. |
  | `weights` | real vector | mass | The mass of each point. | Same length as `nodes`. Each finite and greater than 0. |
  | `m` | real scalar, whole number | none | The number of coefficient pairs that you want. | 1 up to the number of nodes. |

- **Result:** a `struct` with these fields:

  - `alpha`: vector, unit: none. The recurrence coefficients alpha.
  - `beta`: vector, unit: none. The recurrence coefficients beta.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `nodes` is empty. | `ricemath:orthopoly:empty_slice` | Give at least one entry. |
  | `nodes` has more than 1,048,576 entries. | `ricemath:orthopoly:order_too_large` | Use a smaller order or length. |
  | `weights`, `alpha`, `beta` or `work` has a wrong length. | `ricemath:orthopoly:length_mismatch` | Give vectors of the same length. |
  | A node is NaN or infinite, or a weight is NaN, infinite or not above 0. | `ricemath:orthopoly:invalid_input` | Give finite inputs inside the limits. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.lanczos([-1 0 1 2], [1 2 2 1], 3);
  disp(mat2str(r.alpha, 12))
  disp(mat2str(r.beta, 12))
  ```

  Printed result:

  ```text
  [0.5;0.5;0.5]
  [6;0.916666666667;0.969696969697]
  ```

- **Method:** It turns the problem into a matrix and reduces it with plane rotations (the Lanczos method).

### `assoc_legendre_p`

- **In plain words:** Tells you the value of the unnormalised associated Legendre function of degree `l` and order `m` at `x`, where `x` is the cosine of the polar angle. Use it for the angle part of spherical fields.

- **Call:** `assoc_legendre_p(l, m, x, phase)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | real scalar, whole number | none | The degree. | 0 up to 1,048,576. |
  | `m` | real scalar, whole number | none | The order. | 0 up to `l`. |
  | `x` | real scalar | none | The cosine of the polar angle. | -1 to 1. |
  | `phase` | real scalar, whole number | none | 0 keeps the Condon-Shortley sign, 1 leaves it out. | 0 or 1. |

- **Result:** value, unit: none. The value of the function.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `x` is outside -1 to 1, or `m` is above `l`, or `phase` is not 0 or 1. | `ricemath:orthopoly:invalid_input` | Give inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.assoc_legendre_p(2, 1, 0.5, 0), 12))
  ```

  Printed result:

  ```text
  -1.29903810568
  ```

- **Method:** It uses a stable recurrence in the degree.

### `assoc_legendre_p_with_dtheta`

- **In plain words:** Tells you the value of the unnormalised associated Legendre function and its derivative with respect to the polar angle `theta`.

- **Call:** `assoc_legendre_p_with_dtheta(l, m, theta, phase)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | real scalar, whole number | none | The degree. | 0 up to 1,048,576. |
  | `m` | real scalar, whole number | none | The order. | 0 up to `l`. |
  | `theta` | real scalar | radian | The polar angle. | 0 to pi. |
  | `phase` | real scalar, whole number | none | 0 keeps the Condon-Shortley sign, 1 leaves it out. | 0 or 1. |

- **Result:** a `struct` with fields `value` and `dtheta`, unit: none.

  - `value`: the function value.
  - `dtheta`: the derivative with respect to `theta`.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `theta` is outside 0 to pi, or `m` is above `l`, or `phase` is not 0 or 1. | `ricemath:orthopoly:invalid_input` | Give inputs inside the limits. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.assoc_legendre_p_with_dtheta(2, 1, 1.0, 0);
  disp(mat2str([r.value r.dtheta], 12))
  ```

  Printed result:

  ```text
  [-1.36394614024 1.24844050964]
  ```

- **Method:** It uses a stable recurrence in the degree and a closed form for the derivative.

### `assoc_legendre_p_orthonormal`

- **In plain words:** Tells you the value of the orthonormal associated Legendre function of degree `l` and order `m` at `x`, where `x` is the cosine of the polar angle. Use it for the angle part of spherical fields.

- **Call:** `assoc_legendre_p_orthonormal(l, m, x, phase)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | real scalar, whole number | none | The degree. | 0 up to 1,048,576. |
  | `m` | real scalar, whole number | none | The order. | 0 up to `l`. |
  | `x` | real scalar | none | The cosine of the polar angle. | -1 to 1. |
  | `phase` | real scalar, whole number | none | 0 keeps the Condon-Shortley sign, 1 leaves it out. | 0 or 1. |

- **Result:** value, unit: none. The value of the function.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `x` is outside -1 to 1, or `m` is above `l`, or `phase` is not 0 or 1. | `ricemath:orthopoly:invalid_input` | Give inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.assoc_legendre_p_orthonormal(2, 1, 0.5, 0), 12))
  ```

  Printed result:

  ```text
  -0.334523271779
  ```

- **Method:** It uses a stable recurrence in the degree.

### `assoc_legendre_p_orthonormal_with_dtheta`

- **In plain words:** Tells you the value of the orthonormal associated Legendre function and its derivative with respect to the polar angle `theta`.

- **Call:** `assoc_legendre_p_orthonormal_with_dtheta(l, m, theta, phase)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | real scalar, whole number | none | The degree. | 0 up to 1,048,576. |
  | `m` | real scalar, whole number | none | The order. | 0 up to `l`. |
  | `theta` | real scalar | radian | The polar angle. | 0 to pi. |
  | `phase` | real scalar, whole number | none | 0 keeps the Condon-Shortley sign, 1 leaves it out. | 0 or 1. |

- **Result:** a `struct` with fields `value` and `dtheta`, unit: none.

  - `value`: the function value.
  - `dtheta`: the derivative with respect to `theta`.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `theta` is outside 0 to pi, or `m` is above `l`, or `phase` is not 0 or 1. | `ricemath:orthopoly:invalid_input` | Give inputs inside the limits. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.assoc_legendre_p_orthonormal_with_dtheta(2, 1, 1.0, 0);
  disp(mat2str([r.value r.dtheta], 12))
  ```

  Printed result:

  ```text
  [-0.351238137949 0.321493574423]
  ```

- **Method:** It uses a stable recurrence in the degree and a closed form for the derivative.

### `assoc_legendre_p_schmidt`

- **In plain words:** Tells you the value of the Schmidt semi-normalised associated Legendre function of degree `l` and order `m` at `x`, where `x` is the cosine of the polar angle. Use it for the angle part of spherical fields.

- **Call:** `assoc_legendre_p_schmidt(l, m, x, phase)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | real scalar, whole number | none | The degree. | 0 up to 1,048,576. |
  | `m` | real scalar, whole number | none | The order. | 0 up to `l`. |
  | `x` | real scalar | none | The cosine of the polar angle. | -1 to 1. |
  | `phase` | real scalar, whole number | none | 0 keeps the Condon-Shortley sign, 1 leaves it out. | 0 or 1. |

- **Result:** value, unit: none. The value of the function.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `x` is outside -1 to 1, or `m` is above `l`, or `phase` is not 0 or 1. | `ricemath:orthopoly:invalid_input` | Give inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.assoc_legendre_p_schmidt(2, 1, 0.5, 0), 12))
  ```

  Printed result:

  ```text
  -0.75
  ```

- **Method:** It uses a stable recurrence in the degree.

### `assoc_legendre_p_schmidt_with_dtheta`

- **In plain words:** Tells you the value of the Schmidt semi-normalised associated Legendre function and its derivative with respect to the polar angle `theta`.

- **Call:** `assoc_legendre_p_schmidt_with_dtheta(l, m, theta, phase)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | real scalar, whole number | none | The degree. | 0 up to 1,048,576. |
  | `m` | real scalar, whole number | none | The order. | 0 up to `l`. |
  | `theta` | real scalar | radian | The polar angle. | 0 to pi. |
  | `phase` | real scalar, whole number | none | 0 keeps the Condon-Shortley sign, 1 leaves it out. | 0 or 1. |

- **Result:** a `struct` with fields `value` and `dtheta`, unit: none.

  - `value`: the function value.
  - `dtheta`: the derivative with respect to `theta`.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `theta` is outside 0 to pi, or `m` is above `l`, or `phase` is not 0 or 1. | `ricemath:orthopoly:invalid_input` | Give inputs inside the limits. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.assoc_legendre_p_schmidt_with_dtheta(2, 1, 1.0, 0);
  disp(mat2str([r.value r.dtheta], 12))
  ```

  Printed result:

  ```text
  [-0.787474671227 0.720787464309]
  ```

- **Method:** It uses a stable recurrence in the degree and a closed form for the derivative.

### `complex_spherical_harmonic`

- **In plain words:** Tells you the complex spherical harmonic of degree `l` and order `m` at the angles `theta` and `phi`.

- **Call:** `complex_spherical_harmonic(l, m, theta, phi, phase)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | real scalar, whole number | none | The degree. | 0 to 1,048,576. |
  | `m` | real scalar, whole number | none | The order. | -`l` to `l`. |
  | `theta` | real scalar | radian | The polar angle. | 0 to pi. |
  | `phi` | real scalar | radian | The azimuth angle. | Finite. |
  | `phase` | real scalar, whole number | none | 0 keeps the Condon-Shortley sign, 1 leaves it out. | 0 or 1. |

- **Result:** a `struct` with fields `re` and `im`, unit: none.

  - `re`: the real part.
  - `im`: the imaginary part.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `theta` is outside 0 to pi, an angle is NaN or infinite, `|m|` is above `l`, or `phase` is not 0 or 1. | `ricemath:orthopoly:invalid_input` | Give inputs inside the limits. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.complex_spherical_harmonic(2, 1, 1.0, 0.5, 0);
  disp(mat2str([r.re r.im], 12))
  ```

  Printed result:

  ```text
  [-0.308240464935 -0.168392533464]
  ```

- **Method:** It builds the value from the orthonormal associated Legendre function and a complex exponential.

### `real_spherical_harmonic`

- **In plain words:** Tells you the real spherical harmonic of degree `l` and order `m` at the angles `theta` and `phi`.

- **Call:** `real_spherical_harmonic(l, m, theta, phi, phase)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `l` | real scalar, whole number | none | The degree. | 0 to 1,048,576. |
  | `m` | real scalar, whole number | none | The order. | -`l` to `l`. |
  | `theta` | real scalar | radian | The polar angle. | 0 to pi. |
  | `phi` | real scalar | radian | The azimuth angle. | Finite. |
  | `phase` | real scalar, whole number | none | 0 keeps the Condon-Shortley sign, 1 leaves it out. | 0 or 1. |

- **Result:** value, unit: none. The value of the function.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `theta` is outside 0 to pi, an angle is NaN or infinite, `|m|` is above `l`, or `phase` is not 0 or 1. | `ricemath:orthopoly:invalid_input` | Give inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.real_spherical_harmonic(2, 1, 1.0, 0.5, 0), 12))
  ```

  Printed result:

  ```text
  -0.435917845983
  ```

- **Method:** It combines the complex harmonics of `m` and `-m` into a real value.

### `zernike_radial`

- **In plain words:** Tells you the radial part of the Zernike polynomial of degree `n` and frequency `m` at the radius `rho`. Use it for optics on a round pupil.

- **Call:** `zernike_radial(n, m, rho)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar, whole number | none | The radial degree. | 0 to 1,048,576. |
  | `m` | real scalar, whole number | none | The azimuthal frequency. | `|m|` is at most `n`, and `n - |m|` is even. |
  | `rho` | real scalar | none | The radius on the unit disc. | 0 to 1. |

- **Result:** value, unit: none. The value of the function.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `rho` is outside 0 to 1, or `m` does not fit `n`. | `ricemath:orthopoly:invalid_input` | Give inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.zernike_radial(4, 2, 0.5), 12))
  ```

  Printed result:

  ```text
  -0.5
  ```

- **Method:** It uses a finite sum of powers of `rho`.

### `zernike_radial_with_derivative`

- **In plain words:** Tells you the radial Zernike polynomial and its derivative with respect to `rho`.

- **Call:** `zernike_radial_with_derivative(n, m, rho)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar, whole number | none | The radial degree. | 0 to 1,048,576. |
  | `m` | real scalar, whole number | none | The azimuthal frequency. | `|m|` is at most `n`, and `n - |m|` is even. |
  | `rho` | real scalar | none | The radius on the unit disc. | 0 to 1. |

- **Result:** a `struct` with fields `value` and `derivative`, unit: none.

  - `value`: the function value.
  - `derivative`: the derivative with respect to `rho`.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `rho` is outside 0 to 1, or `m` does not fit `n`. | `ricemath:orthopoly:invalid_input` | Give inputs inside the limits. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.zernike_radial_with_derivative(4, 2, 0.5);
  disp(mat2str([r.value r.derivative], 12))
  ```

  Printed result:

  ```text
  [-0.5 -1]
  ```

- **Method:** It uses a finite sum of powers of `rho`.

### `zernike`

- **In plain words:** Tells you the Zernike polynomial of degree `n` and frequency `m` at the polar point (`rho`, `theta`).

- **Call:** `zernike(n, m, rho, theta, norm)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar, whole number | none | The radial degree. | 0 to 1,048,576. |
  | `m` | real scalar, whole number | none | The azimuthal frequency. | `|m|` is at most `n`, and `n - |m|` is even. |
  | `rho` | real scalar | none | The radius on the unit disc. | 0 to 1. |
  | `theta` | real scalar | radian | The angle. | Finite. |
  | `norm` | real scalar, whole number | none | 0 gives the unit form, 1 gives the orthonormal form. | 0 or 1. |

- **Result:** value, unit: none. The value of the function.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | `rho` is outside 0 to 1, `m` does not fit `n`, or `norm` is not 0 or 1. | `ricemath:orthopoly:invalid_input` | Give inputs inside the limits. |

- **Example:**

  ```matlab
  disp(mat2str(ricemath.orthopoly.zernike(4, 2, 0.5, 1.0, 0), 12))
  ```

  Printed result:

  ```text
  0.208073418274
  ```

- **Method:** It multiplies the radial part by the cosine or sine of `m` times `theta`.

### `zernike_with_gradient`

- **In plain words:** Tells you the Zernike polynomial at the point (`x`, `y`) of the unit disc and its gradient.

- **Call:** `zernike_with_gradient(n, m, x, y, norm)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real scalar, whole number | none | The radial degree. | 0 to 1,048,576. |
  | `m` | real scalar, whole number | none | The azimuthal frequency. | `|m|` is at most `n`, and `n - |m|` is even. |
  | `x` | real scalar | none | The first Cartesian coordinate. | `x^2 + y^2` is at most 1. |
  | `y` | real scalar | none | The second Cartesian coordinate. | `x^2 + y^2` is at most 1. |
  | `norm` | real scalar, whole number | none | 0 gives the unit form, 1 gives the orthonormal form. | 0 or 1. |

- **Result:** a `struct` with fields `value`, `dx` and `dy`, unit: none.

  - `value`: the function value.
  - `dx`: the derivative with respect to `x`.
  - `dy`: the derivative with respect to `y`.
  The result is `single` when one input is `single`, and `double` otherwise.
- **Errors:** the function throws an error with the identifier `ricemath:orthopoly:<kind>`.

  | Cause | Identifier | What to correct |
  |---|---|---|
  | The point is outside the unit disc, `m` does not fit `n`, or `norm` is not 0 or 1. | `ricemath:orthopoly:invalid_input` | Give inputs inside the limits. |

- **Example:**

  ```matlab
  r = ricemath.orthopoly.zernike_with_gradient(4, 2, 0.3, 0.4, 0);
  disp(mat2str([r.value r.dx r.dy], 12))
  ```

  Printed result:

  ```text
  [0.14 -1.368 1.376]
  ```

- **Method:** It differentiates the radial part and the angle part, and combines them by the chain rule.

## Errors

A function throws an error when an input breaks a limit. The error identifier is `ricemath:orthopoly:<kind>`. The kind is the name of the status code of the C library:

| Kind | Code | Meaning |
|---|---|---|
| `invalid_input` | 1 | An input is not finite or is outside its limits. |
| `order_too_large` | 2 | An order or a length is above the limit (1,048,576 for an order). |
| `length_mismatch` | 3 | Two vectors that must have the same length do not. |
| `empty_slice` | 4 | A vector has no entry. |
| `no_convergence` | 5 | An iteration did not converge. |
| `null_pointer` | 6 | The gateway gave a null pointer to the library. You do not get this from correct use. |
| `unknown_family` | 9 | The family code is not 0 to 7. |

Catch an error with `try` and `catch`, then read `err.identifier`:

```matlab
try
    ricemath.orthopoly.chebyshev_t(2, Inf);
catch err
    disp(err.identifier)
end
```

To get no error, call the gateway with two outputs: `[result, err] = ricemath_orthopoly_call(name, slice, args...)`. The argument `slice` is `true` for functions that take or give vectors and `false` for scalar functions. This form never throws a library error. On failure, `result` is empty and `err` is a struct with the fields `status`, `kind_name`, `message` and the detail fields of the kind (`name`, `reason`, `value`, `limit`). On success, `err` is empty.

## Number types

- Input of class `double` (or another real class that is not `single`) uses the double-precision export (about 16 digits). The result is `double`.
- If one input is `single`, the call uses the single-precision export (about 7 digits). The result is `single`.
- Whole-number inputs (`n`, `len`, `k`, `m`, `family`) must hold whole values that are not negative. A value such as 2.5 gives the error `invalid_input`.
- NaN and infinite values are not allowed.

## Accuracy

The double results have the same bits as the results of the Rust core. The test `matlab/tests/test_replay.m` replays every row of the test table through the MEX file and compares the bits, the status codes and the detail fields with the Rust results. The largest error of the Rust core against a 60-digit reference is in the [accuracy report](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/validation-report.json). Single results are the single-precision exports of the same code.

Not in this language: chebyshev_t_u, chebyshev_t_propagate, chebyshev_t_with_derivative_u, chebyshev_t_with_derivative_propagate, chebyshev_u_with_derivative_u, chebyshev_u_with_derivative_propagate, gegenbauer_c_u, gegenbauer_c_propagate, gegenbauer_c_with_derivative_u, gegenbauer_c_with_derivative_propagate, hermite_h_u, hermite_h_propagate, hermite_h_with_derivative_u, hermite_h_with_derivative_propagate, hermite_he_u, hermite_he_propagate, hermite_he_with_derivative_u, hermite_he_with_derivative_propagate, jacobi_p_u, jacobi_p_propagate, jacobi_p_with_derivative_u, jacobi_p_with_derivative_propagate, laguerre_l_u, laguerre_l_propagate, laguerre_l_with_derivative_u, laguerre_l_with_derivative_propagate, gen_laguerre_l_u, gen_laguerre_l_propagate, gen_laguerre_l_with_derivative_u, gen_laguerre_l_with_derivative_propagate, legendre_p_u, legendre_p_propagate, legendre_p_with_derivative_u, legendre_p_with_derivative_propagate

## Measured inputs and uncertainty

Each function that takes an order `n` and real inputs, for example `legendre_p`, `hermite_h`, `gegenbauer_c`, `jacobi_p` and their `_with_derivative` forms, also takes a measured input. A measured input is a scalar `struct` with the fields `value` and `std_dev` (the standard deviation of the measurement, in the unit of the input). You can mix measured inputs with plain numbers, in the plain order of the arguments. The order `n` stays a plain number. The plain call is unchanged: with only numbers, you get the same type, the same bits and the same errors as before.

Plain call and measured call side by side:

```matlab
p = ricemath.orthopoly.legendre_p(3, 0.5);
m = ricemath.orthopoly.legendre_p(3, struct('value', 0.5, 'std_dev', 0.1));
printf('%g %g %g %g\n', p, m.value, m.std_dev, m.gradient);
```

Printed result:

```text
-0.4375 -0.4375 0.0375 0.375
```

The measured call returns a `struct` with these fields: `value` (the plain result, with the same bits), `std_dev` (the standard deviation of the result), `gradient` (the partial derivative of the result with respect to each real input, in argument order, `n` excluded) and `unavailable` (empty text, or the reason an output has no standard deviation). A `_with_derivative` function returns a `struct` with the fields `value` and `derivative`, each one of these result structs.

Independence: the library assumes that the inputs are independent. The `std_dev` above is `abs(gradient) * 0.1` for one input; for several inputs it is the square root of the sum of the squares of `gradient(k) * std_dev(k)`. A `std_dev` of 0 means an exact input. When all inputs are exact, `std_dev` is 0.

Correlated inputs: when your inputs are correlated, use the gradient with your own covariance matrix `C` (the variance of the result is `g * C * g'`):

```matlab
a = struct('value', 0.5, 'std_dev', 0.1);
b = struct('value', 0.25, 'std_dev', 0.05);
r = ricemath.orthopoly.gen_laguerre_l(3, b, a);
C = [0.0025, 0.0002; 0.0002, 0.01];
printf('%d\n', sqrt(r.gradient * C * r.gradient') > 0);
```

Printed result:

```text
1
```

Limits and seams: when a value is within two standard deviations of the edge of its allowed range, the function returns the full result and gives the warning `ricemath:orthopoly:near_limit` with the name of the input. When the result jumps in that range, the output has `NaN` and the reason in `unavailable`; if no output is left, the call throws `ricemath:orthopoly:unavailable`. A negative, infinite or NaN `std_dev` throws `ricemath:orthopoly:bad_std_dev`. A struct array throws `ricemath:orthopoly:invalid_input` with the text "scalar struct".

Limitation: a `RiceMath Uncertain` handle that you store as a `double` cannot be recognized. Pass a `struct` with `value` and `std_dev`.

## Packed tables and Zernike wavefronts

The package also exposes the following calls. See [the binding reference](../matlab/README.md)
for table indices, units, precision selection and error behaviour.

| Function | Call arguments | Result |
| --- | --- | --- |
| `assoc_legendre_p_all` | `lmax, x, phase` | Packed column |
| `assoc_legendre_p_orthonormal_all` | `lmax, x, phase` | Orthonormal packed column |
| `assoc_legendre_p_schmidt_all` | `lmax, x, phase` | Schmidt packed column |
| `zernike_nm_to_osa` | `n, m` | Zero-based index |
| `zernike_nm_to_noll` | `n, m` | One-based index |
| `zernike_osa_to_nm` | `j` | Struct `n, m` |
| `zernike_noll_to_nm` | `j` | Struct `n, m` |
| `zernike_wavefront` | `coeffs, order, norm, rho, theta` | Scalar |
| `zernike_wavefront_with_gradient` | `coeffs, order, norm, x, y` | Struct `value, dx, dy` |
| `zernike_rms` | `coeffs, order, norm` | RMS without piston |
| `zernike_rms_total` | `coeffs, order, norm` | RMS with piston |
| `zernike_fit` | `order, norm, xs, ys, values, ncoeffs` | Coefficient column |
| `zernike_fit_work_len` | `ncoeffs` | C workspace length |

Index order is 0 for OSA and 1 for Noll; normalisation is 0 for unit and 1 for
orthonormal. The fit gateway manages its workspace. Tests replay both precisions
against the generated references in `matlab/tests/test_language_gaps.m`.

## Release notes

Newest first. This list shows only what a user of MATLAB and Octave can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-orthopoly/blob/main/CHANGELOG.md).

- Build the MATLAB and Octave binding from this repository as described in Install.
- Rust 0.1.1 (2026-12-08) and 0.1.0 (2026-12-08): the library core that the binding calls. The binding has the same functions as the core, with the same results.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-orthopoly/issues).

## Technical notes

These notes are for people who work on the binding.

- `matlab/generated/+ricemath/+orthopoly/` holds one wrapper for each C export. `tools/matlab/gen_mex.py` writes these files from the C header; do not edit them by hand. `python3 -I tools/matlab/gen_mex.py --check` checks that they match the header.
- The wrappers call one MEX gateway, `matlab/src/mex_core.c`.
- The gate builds the MEX file with `mkoctfile --mex` and runs `matlab/tests/run_tests.m`: the replay of the test table, the document test, the package test, the shape tests and the error tests. The document test runs each example of this page and compares its output with the page.
- `miss_hit` (`mh_style`, `mh_lint`, `mh_metric --ci`) runs on `matlab/`. The gateway C file goes through the C lint of the gate (gcc `-fanalyzer`, clang-tidy, cppcheck).
- The gate does not run `mex` or `checkcode`: they need a MATLAB licence.
- A lint exception is written only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

The script `matlab/examples/example.m`:

```matlab
% Example calls of the ricemath.orthopoly functions.
% Copyright (c) 2026 Kevin J. Rice
fprintf('P_3(0.5) = %.12g\n', ricemath.orthopoly.legendre_p(3, 0.5));
fprintf('T_4(0.25) = %.12g\n', ricemath.orthopoly.chebyshev_t(4, 0.25));
fprintf('H_3(1) = %.12g\n', ricemath.orthopoly.hermite_h(3, 1));
fprintf('L_2(2) = %.12g\n', ricemath.orthopoly.laguerre_l(2, 2));
rule = ricemath.orthopoly.gauss_legendre(3);
fprintf('weights sum = %.12g\n', sum(rule.weights));
[~, err] = ricemath_orthopoly_call('legendre_p', false, 2, NaN);
fprintf('status %d %s: %s\n', err.status, err.kind_name, err.message);
```

<!-- expected output of matlab/examples/example.m -->

```text
P_3(0.5) = -0.4375
T_4(0.25) = 0.53125
H_3(1) = -4
L_2(2) = -1
weights sum = 2
status 1 invalid_input: invalid input x: must be finite
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
