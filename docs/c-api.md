# ricemath-orthopoly, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#vb)

This library does two jobs with special families of curves called orthogonal polynomials. First, it gives you the values of those curves at any point. Second, it gives you short lists of points and factors, called Gauss rules, to find the area under a curve. Engineers, scientists and data analysts use it when they must integrate or fit a smooth curve and do not want to compute it at thousands of points. For example, suppose each computation of your curve takes a long time. A Gauss rule with 5 points lets you compute the curve only 5 times, multiply each result by its factor and add them. For a smooth curve, the sum is very close to the true area. The library works on small devices, makes no memory requests and gives the same result on every platform.

This page covers the C library. It has a C99 header that also works in C++. You call each function as `rm_orthopoly_<name>` for `double` and `rm_orthopoly_<name>_f32` for `float`.

## Words to know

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
- **slice**: A list of numbers that the caller makes and gives to a function.
- **`f32` and `f64`**: Number types with about 7 and 16 digits.
- **`MAX_ORDER`**: The largest order that the library accepts: 1,048,576.
- **NaN**: A value that means 'not a number'.

## Install

The C library is in this repository. It is in no package registry, so you build it from a checkout. You need a C99 compiler and Rust 1.85 or later (the Rust build tool, `cargo`).

Build the static and shared libraries from the repository root:

```sh
cargo build --release -p ricemath-orthopoly-capi
```

Supported platforms: the commands below are for Linux. The gate builds and tests the library on Linux. The project also builds and runs the C smoke test on macOS, Windows and Linux aarch64.

Link the static library (the header file is `capi/include/ricemath_orthopoly.h`):

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_orthopoly_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and set its search path when you run the program:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_orthopoly_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The import line is:

```c
#include "ricemath_orthopoly.h"
```

The header also works in C++ (C++11 or later).

## Quick start

A program that gets a result:

```c
#include <stdio.h>
#include "ricemath_orthopoly.h"

int main(void) {
    double value;
    int32_t status = rm_orthopoly_legendre_p(3, 0.5, &value, NULL);
    if (status != RM_ORTHOPOLY_OK) {
        printf("error: %s\n", rm_orthopoly_status_name(status));
        return 1;
    }
    printf("P_3(0.5) = %.15g\n", value);
    return 0;
}
```

Printed result:

```text
P_3(0.5) = -0.4375
```

A program that shows an error. The detail struct gives the name of the bad argument and the reason:

```c
#include <stdio.h>
#include "ricemath_orthopoly.h"

int main(void) {
    double value;
    rm_orthopoly_error detail;
    int32_t status = rm_orthopoly_gegenbauer_c(3, 0.0, 0.5, &value, &detail);
    printf("status = %d (%s), name = %s, reason = %s\n", (int)status,
           rm_orthopoly_status_name(status), detail.name, detail.reason);
    return 0;
}
```

Printed result:

```text
status = 1 (invalid_input), name = lambda, reason = must be finite, greater than -1/2 and not 0
```

## Functions

The table lists every function. Each name links to its section. For the `float` form, add `_f32` to the name and replace every `double` with `float`.

| Function | C arguments (double form) |
|---|---|
| [`legendre_p`](#legendre_p) | `size_t n, double x, double *out, rm_orthopoly_error *detail` |
| [`legendre_p_with_derivative`](#legendre_p_with_derivative) | `size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail` |
| [`legendre_p_all`](#legendre_p_all) | `double x, double *out, size_t len, rm_orthopoly_error *detail` |
| [`chebyshev_t`](#chebyshev_t) | `size_t n, double x, double *out, rm_orthopoly_error *detail` |
| [`chebyshev_t_with_derivative`](#chebyshev_t_with_derivative) | `size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail` |
| [`chebyshev_t_all`](#chebyshev_t_all) | `double x, double *out, size_t len, rm_orthopoly_error *detail` |
| [`chebyshev_u`](#chebyshev_u) | `size_t n, double x, double *out, rm_orthopoly_error *detail` |
| [`chebyshev_u_with_derivative`](#chebyshev_u_with_derivative) | `size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail` |
| [`chebyshev_u_all`](#chebyshev_u_all) | `double x, double *out, size_t len, rm_orthopoly_error *detail` |
| [`hermite_h`](#hermite_h) | `size_t n, double x, double *out, rm_orthopoly_error *detail` |
| [`hermite_h_with_derivative`](#hermite_h_with_derivative) | `size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail` |
| [`hermite_h_all`](#hermite_h_all) | `double x, double *out, size_t len, rm_orthopoly_error *detail` |
| [`hermite_he`](#hermite_he) | `size_t n, double x, double *out, rm_orthopoly_error *detail` |
| [`hermite_he_with_derivative`](#hermite_he_with_derivative) | `size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail` |
| [`hermite_he_all`](#hermite_he_all) | `double x, double *out, size_t len, rm_orthopoly_error *detail` |
| [`laguerre_l`](#laguerre_l) | `size_t n, double x, double *out, rm_orthopoly_error *detail` |
| [`laguerre_l_with_derivative`](#laguerre_l_with_derivative) | `size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail` |
| [`laguerre_l_all`](#laguerre_l_all) | `double x, double *out, size_t len, rm_orthopoly_error *detail` |
| [`gen_laguerre_l`](#gen_laguerre_l) | `size_t n, double alpha, double x, double *out, rm_orthopoly_error *detail` |
| [`gen_laguerre_l_with_derivative`](#gen_laguerre_l_with_derivative) | `size_t n, double alpha, double x, double *value, double *derivative, rm_orthopoly_error *detail` |
| [`gen_laguerre_l_all`](#gen_laguerre_l_all) | `double alpha, double x, double *out, size_t len, rm_orthopoly_error *detail` |
| [`gegenbauer_c`](#gegenbauer_c) | `size_t n, double lambda, double x, double *out, rm_orthopoly_error *detail` |
| [`gegenbauer_c_with_derivative`](#gegenbauer_c_with_derivative) | `size_t n, double lambda, double x, double *value, double *derivative, rm_orthopoly_error *detail` |
| [`gegenbauer_c_all`](#gegenbauer_c_all) | `double lambda, double x, double *out, size_t len, rm_orthopoly_error *detail` |
| [`jacobi_p`](#jacobi_p) | `size_t n, double alpha, double beta, double x, double *out, rm_orthopoly_error *detail` |
| [`jacobi_p_with_derivative`](#jacobi_p_with_derivative) | `size_t n, double alpha, double beta, double x, double *value, double *derivative, rm_orthopoly_error *detail` |
| [`jacobi_p_all`](#jacobi_p_all) | `double alpha, double beta, double x, double *out, size_t len, rm_orthopoly_error *detail` |
| [`recurrence_coefficients`](#recurrence_coefficients) | `int32_t family, double a, double b, size_t k, double *alpha, double *beta, rm_orthopoly_error *detail` |
| [`recurrence_table`](#recurrence_table) | `int32_t family, double a, double b, double *alpha, double *beta, size_t len, rm_orthopoly_error *detail` |
| [`gauss_legendre`](#gauss_legendre) | `double *nodes, double *weights, size_t n, rm_orthopoly_error *detail` |
| [`gauss_chebyshev_t`](#gauss_chebyshev_t) | `double *nodes, double *weights, size_t n, rm_orthopoly_error *detail` |
| [`gauss_chebyshev_u`](#gauss_chebyshev_u) | `double *nodes, double *weights, size_t n, rm_orthopoly_error *detail` |
| [`gauss_lobatto_legendre`](#gauss_lobatto_legendre) | `double *nodes, double *weights, size_t n, rm_orthopoly_error *detail` |
| [`gauss_radau_legendre`](#gauss_radau_legendre) | `double *nodes, double *weights, size_t n, rm_orthopoly_error *detail` |
| [`gauss_hermite`](#gauss_hermite) | `double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail` |
| [`gauss_hermite_e`](#gauss_hermite_e) | `double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail` |
| [`gauss_laguerre`](#gauss_laguerre) | `double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail` |
| [`gauss_gen_laguerre`](#gauss_gen_laguerre) | `double alpha, double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail` |
| [`gauss_gegenbauer`](#gauss_gegenbauer) | `double lambda, double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail` |
| [`gauss_jacobi`](#gauss_jacobi) | `double alpha, double beta, double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail` |
| [`gauss_from_recurrence`](#gauss_from_recurrence) | `const double *alpha, const double *beta, double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail` |
| [`chebyshev_series`](#chebyshev_series) | `const double *coeffs, size_t len, double x, double *out, rm_orthopoly_error *detail` |
| [`legendre_series`](#legendre_series) | `const double *coeffs, size_t len, double x, double *out, rm_orthopoly_error *detail` |
| [`stieltjes`](#stieltjes) | `const double *nodes, const double *weights, size_t n, double *alpha, double *beta, size_t m, double *work, rm_orthopoly_error *detail` |
| [`lanczos`](#lanczos) | `const double *nodes, const double *weights, size_t n, double *alpha, double *beta, size_t m, double *work, rm_orthopoly_error *detail` |
| [`family_check`](#family_check) | `int32_t family, double a, double b, rm_orthopoly_error *detail` |
| [`family_support`](#family_support) | `int32_t family, double a, double b, double *lo, double *hi` |
| [`family_is_symmetric`](#family_is_symmetric) | `int32_t family, double a, double b, int32_t *out` |

### Families

Use the `RM_ORTHOPOLY_FAMILY_` prefix with these constants. Only the indicated
parameters are used; ignored arguments may be zero.

| Code | Constant | Family | `a` | `b` |
|---|---|---|---|---|
| 0 | `LEGENDRE` | Legendre | ignored | ignored |
| 1 | `CHEBYSHEV_T` | Chebyshev T | ignored | ignored |
| 2 | `CHEBYSHEV_U` | Chebyshev U | ignored | ignored |
| 3 | `HERMITE_H` | Hermite H | ignored | ignored |
| 4 | `HERMITE_HE` | Hermite He | ignored | ignored |
| 5 | `LAGUERRE` | Generalized Laguerre | alpha | ignored |
| 6 | `GEGENBAUER` | Gegenbauer | lambda | ignored |
| 7 | `JACOBI` | Jacobi | alpha | beta |

An unknown family returns 9 before scalar output pointer checks.

### Lengths of the arrays

`const` arrays are inputs. `work` is scratch storage. Other arrays are outputs. Lengths count items, not bytes. `_all` writes orders 0 through `len - 1`. For `stieltjes` and `lanczos`, the arrays are `nodes[n]`, `weights[n]`, `alpha[m]`, `beta[m]` and `work[2*n]`, with 1 ≤ m ≤ n. For `gauss_from_recurrence`, the arrays are `alpha[n]`, `beta[n]`, `nodes[n]`, `weights[n]` and `work[n]`. Each Gauss function with a `work` argument needs `work[n]`.

### `legendre_p`

- **In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

- **Call:**

  ```c
  int32_t rm_orthopoly_legendre_p(size_t n, double x, double * out, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_legendre_p_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | no unit | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `out` | `double *` | no unit | Receives the value (or the integer answer). | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double out;
      int32_t status = rm_orthopoly_legendre_p(3, 0.5, &out, NULL);
      printf("status = %d, value = %.15g\n", (int)status, out);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, value = -0.4375
  ```

- **Method:** 

### `legendre_p_with_derivative`

- **In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:**

  ```c
  int32_t rm_orthopoly_legendre_p_with_derivative(size_t n, double x, double * value, double * derivative, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_legendre_p_with_derivative_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | no unit | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `value` | `double *` | no unit | Receives the value. | Must not be `NULL`. The caller owns the memory. |
  | `derivative` | `double *` | no unit | Receives the slope. | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double value, derivative;
      int32_t status = rm_orthopoly_legendre_p_with_derivative(3, 0.5, &value, &derivative, NULL);
      printf("status = %d, value = %.15g, derivative = %.15g\n", (int)status, value, derivative);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, value = -0.4375, derivative = 0.375
  ```

- **Method:** 

### `legendre_p_all`

- **In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:**

  ```c
  int32_t rm_orthopoly_legendre_p_all(double x, double * out, size_t len, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_legendre_p_all_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `out` | `double *` | no unit | Receives the value (or the integer answer). | Must not be `NULL`. The caller owns the memory. |
  | `len` | `size_t` | items | The number of items in each output array. The caller sets it. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double out[4];
      int32_t status = rm_orthopoly_legendre_p_all(0.5, out, 4, NULL);
      printf("status = %d\n", (int)status);
      for (int k = 0; k < 4; k++) printf("order %d: %.15g\n", k, out[k]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  order 0: 1
  order 1: 0.5
  order 2: -0.125
  order 3: -0.4375
  ```

- **Method:** 

### `chebyshev_t`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

- **Call:**

  ```c
  int32_t rm_orthopoly_chebyshev_t(size_t n, double x, double * out, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_chebyshev_t_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | no unit | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `out` | `double *` | no unit | Receives the value (or the integer answer). | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double out;
      int32_t status = rm_orthopoly_chebyshev_t(3, 0.5, &out, NULL);
      printf("status = %d, value = %.15g\n", (int)status, out);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, value = -1
  ```

- **Method:** 

### `chebyshev_t_with_derivative`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:**

  ```c
  int32_t rm_orthopoly_chebyshev_t_with_derivative(size_t n, double x, double * value, double * derivative, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_chebyshev_t_with_derivative_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | no unit | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `value` | `double *` | no unit | Receives the value. | Must not be `NULL`. The caller owns the memory. |
  | `derivative` | `double *` | no unit | Receives the slope. | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double value, derivative;
      int32_t status = rm_orthopoly_chebyshev_t_with_derivative(3, 0.5, &value, &derivative, NULL);
      printf("status = %d, value = %.15g, derivative = %.15g\n", (int)status, value, derivative);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, value = -1, derivative = 0
  ```

- **Method:** 

### `chebyshev_t_all`

- **In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:**

  ```c
  int32_t rm_orthopoly_chebyshev_t_all(double x, double * out, size_t len, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_chebyshev_t_all_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `out` | `double *` | no unit | Receives the value (or the integer answer). | Must not be `NULL`. The caller owns the memory. |
  | `len` | `size_t` | items | The number of items in each output array. The caller sets it. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double out[4];
      int32_t status = rm_orthopoly_chebyshev_t_all(0.5, out, 4, NULL);
      printf("status = %d\n", (int)status);
      for (int k = 0; k < 4; k++) printf("order %d: %.15g\n", k, out[k]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  order 0: 1
  order 1: 0.5
  order 2: -0.5
  order 3: -1
  ```

- **Method:** 

### `chebyshev_u`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

- **Call:**

  ```c
  int32_t rm_orthopoly_chebyshev_u(size_t n, double x, double * out, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_chebyshev_u_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | no unit | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `out` | `double *` | no unit | Receives the value (or the integer answer). | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double out;
      int32_t status = rm_orthopoly_chebyshev_u(3, 0.5, &out, NULL);
      printf("status = %d, value = %.15g\n", (int)status, out);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, value = -1
  ```

- **Method:** 

### `chebyshev_u_with_derivative`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:**

  ```c
  int32_t rm_orthopoly_chebyshev_u_with_derivative(size_t n, double x, double * value, double * derivative, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_chebyshev_u_with_derivative_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | no unit | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `value` | `double *` | no unit | Receives the value. | Must not be `NULL`. The caller owns the memory. |
  | `derivative` | `double *` | no unit | Receives the slope. | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double value, derivative;
      int32_t status = rm_orthopoly_chebyshev_u_with_derivative(3, 0.5, &value, &derivative, NULL);
      printf("status = %d, value = %.15g, derivative = %.15g\n", (int)status, value, derivative);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, value = -1, derivative = 2
  ```

- **Method:** 

### `chebyshev_u_all`

- **In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:**

  ```c
  int32_t rm_orthopoly_chebyshev_u_all(double x, double * out, size_t len, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_chebyshev_u_all_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `out` | `double *` | no unit | Receives the value (or the integer answer). | Must not be `NULL`. The caller owns the memory. |
  | `len` | `size_t` | items | The number of items in each output array. The caller sets it. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double out[4];
      int32_t status = rm_orthopoly_chebyshev_u_all(0.5, out, 4, NULL);
      printf("status = %d\n", (int)status);
      for (int k = 0; k < 4; k++) printf("order %d: %.15g\n", k, out[k]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  order 0: 1
  order 1: 1
  order 2: 0
  order 3: -1
  ```

- **Method:** 

### `hermite_h`

- **In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

- **Call:**

  ```c
  int32_t rm_orthopoly_hermite_h(size_t n, double x, double * out, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_hermite_h_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | no unit | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `out` | `double *` | no unit | Receives the value (or the integer answer). | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double out;
      int32_t status = rm_orthopoly_hermite_h(3, 0.5, &out, NULL);
      printf("status = %d, value = %.15g\n", (int)status, out);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, value = -5
  ```

- **Method:** 

### `hermite_h_with_derivative`

- **In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:**

  ```c
  int32_t rm_orthopoly_hermite_h_with_derivative(size_t n, double x, double * value, double * derivative, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_hermite_h_with_derivative_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | no unit | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `value` | `double *` | no unit | Receives the value. | Must not be `NULL`. The caller owns the memory. |
  | `derivative` | `double *` | no unit | Receives the slope. | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double value, derivative;
      int32_t status = rm_orthopoly_hermite_h_with_derivative(3, 0.5, &value, &derivative, NULL);
      printf("status = %d, value = %.15g, derivative = %.15g\n", (int)status, value, derivative);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, value = -5, derivative = -6
  ```

- **Method:** 

### `hermite_h_all`

- **In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:**

  ```c
  int32_t rm_orthopoly_hermite_h_all(double x, double * out, size_t len, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_hermite_h_all_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `out` | `double *` | no unit | Receives the value (or the integer answer). | Must not be `NULL`. The caller owns the memory. |
  | `len` | `size_t` | items | The number of items in each output array. The caller sets it. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double out[4];
      int32_t status = rm_orthopoly_hermite_h_all(0.5, out, 4, NULL);
      printf("status = %d\n", (int)status);
      for (int k = 0; k < 4; k++) printf("order %d: %.15g\n", k, out[k]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  order 0: 1
  order 1: 1
  order 2: -1
  order 3: -5
  ```

- **Method:** 

### `hermite_he`

- **In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

- **Call:**

  ```c
  int32_t rm_orthopoly_hermite_he(size_t n, double x, double * out, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_hermite_he_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | no unit | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `out` | `double *` | no unit | Receives the value (or the integer answer). | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double out;
      int32_t status = rm_orthopoly_hermite_he(3, 0.5, &out, NULL);
      printf("status = %d, value = %.15g\n", (int)status, out);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, value = -1.375
  ```

- **Method:** 

### `hermite_he_with_derivative`

- **In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:**

  ```c
  int32_t rm_orthopoly_hermite_he_with_derivative(size_t n, double x, double * value, double * derivative, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_hermite_he_with_derivative_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | no unit | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `value` | `double *` | no unit | Receives the value. | Must not be `NULL`. The caller owns the memory. |
  | `derivative` | `double *` | no unit | Receives the slope. | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double value, derivative;
      int32_t status = rm_orthopoly_hermite_he_with_derivative(3, 0.5, &value, &derivative, NULL);
      printf("status = %d, value = %.15g, derivative = %.15g\n", (int)status, value, derivative);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, value = -1.375, derivative = -2.25
  ```

- **Method:** 

### `hermite_he_all`

- **In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:**

  ```c
  int32_t rm_orthopoly_hermite_he_all(double x, double * out, size_t len, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_hermite_he_all_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `out` | `double *` | no unit | Receives the value (or the integer answer). | Must not be `NULL`. The caller owns the memory. |
  | `len` | `size_t` | items | The number of items in each output array. The caller sets it. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double out[4];
      int32_t status = rm_orthopoly_hermite_he_all(0.5, out, 4, NULL);
      printf("status = %d\n", (int)status);
      for (int k = 0; k < 4; k++) printf("order %d: %.15g\n", k, out[k]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  order 0: 1
  order 1: 0.5
  order 2: -0.75
  order 3: -1.375
  ```

- **Method:** 

### `laguerre_l`

- **In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

- **Call:**

  ```c
  int32_t rm_orthopoly_laguerre_l(size_t n, double x, double * out, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_laguerre_l_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | no unit | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `out` | `double *` | no unit | Receives the value (or the integer answer). | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double out;
      int32_t status = rm_orthopoly_laguerre_l(3, 0.5, &out, NULL);
      printf("status = %d, value = %.15g\n", (int)status, out);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, value = -0.145833333333333
  ```

- **Method:** 

### `laguerre_l_with_derivative`

- **In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:**

  ```c
  int32_t rm_orthopoly_laguerre_l_with_derivative(size_t n, double x, double * value, double * derivative, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_laguerre_l_with_derivative_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | no unit | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `value` | `double *` | no unit | Receives the value. | Must not be `NULL`. The caller owns the memory. |
  | `derivative` | `double *` | no unit | Receives the slope. | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double value, derivative;
      int32_t status = rm_orthopoly_laguerre_l_with_derivative(3, 0.5, &value, &derivative, NULL);
      printf("status = %d, value = %.15g, derivative = %.15g\n", (int)status, value, derivative);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, value = -0.145833333333333, derivative = -1.625
  ```

- **Method:** 

### `laguerre_l_all`

- **In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:**

  ```c
  int32_t rm_orthopoly_laguerre_l_all(double x, double * out, size_t len, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_laguerre_l_all_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `out` | `double *` | no unit | Receives the value (or the integer answer). | Must not be `NULL`. The caller owns the memory. |
  | `len` | `size_t` | items | The number of items in each output array. The caller sets it. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double out[4];
      int32_t status = rm_orthopoly_laguerre_l_all(0.5, out, 4, NULL);
      printf("status = %d\n", (int)status);
      for (int k = 0; k < 4; k++) printf("order %d: %.15g\n", k, out[k]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  order 0: 1
  order 1: 0.5
  order 2: 0.125
  order 3: -0.145833333333333
  ```

- **Method:** 

### `gen_laguerre_l`

- **In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

- **Call:**

  ```c
  int32_t rm_orthopoly_gen_laguerre_l(size_t n, double alpha, double x, double * out, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_gen_laguerre_l_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | no unit | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `alpha` | `double` | no unit | The `alpha` coefficients. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `out` | `double *` | no unit | Receives the value (or the integer answer). | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double out;
      int32_t status = rm_orthopoly_gen_laguerre_l(3, 0.5, 0.5, &out, NULL);
      printf("status = %d, value = %.15g\n", (int)status, out);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, value = 0.416666666666667
  ```

- **Method:** 

### `gen_laguerre_l_with_derivative`

- **In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:**

  ```c
  int32_t rm_orthopoly_gen_laguerre_l_with_derivative(size_t n, double alpha, double x, double * value, double * derivative, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_gen_laguerre_l_with_derivative_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | no unit | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `alpha` | `double` | no unit | The `alpha` coefficients. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `value` | `double *` | no unit | Receives the value. | Must not be `NULL`. The caller owns the memory. |
  | `derivative` | `double *` | no unit | Receives the slope. | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double value, derivative;
      int32_t status = rm_orthopoly_gen_laguerre_l_with_derivative(3, 0.5, 0.5, &value, &derivative, NULL);
      printf("status = %d, value = %.15g, derivative = %.15g\n", (int)status, value, derivative);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, value = 0.416666666666667, derivative = -2.75
  ```

- **Method:** 

### `gen_laguerre_l_all`

- **In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:**

  ```c
  int32_t rm_orthopoly_gen_laguerre_l_all(double alpha, double x, double * out, size_t len, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_gen_laguerre_l_all_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `double` | no unit | The `alpha` coefficients. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `out` | `double *` | no unit | Receives the value (or the integer answer). | Must not be `NULL`. The caller owns the memory. |
  | `len` | `size_t` | items | The number of items in each output array. The caller sets it. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double out[4];
      int32_t status = rm_orthopoly_gen_laguerre_l_all(0.5, 0.5, out, 4, NULL);
      printf("status = %d\n", (int)status);
      for (int k = 0; k < 4; k++) printf("order %d: %.15g\n", k, out[k]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  order 0: 1
  order 1: 1
  order 2: 0.75
  order 3: 0.416666666666667
  ```

- **Method:** 

### `gegenbauer_c`

- **In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

- **Call:**

  ```c
  int32_t rm_orthopoly_gegenbauer_c(size_t n, double lambda, double x, double * out, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_gegenbauer_c_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | no unit | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `lambda` | `double` | no unit | The Gegenbauer shape parameter. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `out` | `double *` | no unit | Receives the value (or the integer answer). | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double out;
      int32_t status = rm_orthopoly_gegenbauer_c(3, 1.0, 0.5, &out, NULL);
      printf("status = %d, value = %.15g\n", (int)status, out);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, value = -1
  ```

- **Method:** 

### `gegenbauer_c_with_derivative`

- **In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:**

  ```c
  int32_t rm_orthopoly_gegenbauer_c_with_derivative(size_t n, double lambda, double x, double * value, double * derivative, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_gegenbauer_c_with_derivative_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | no unit | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `lambda` | `double` | no unit | The Gegenbauer shape parameter. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `value` | `double *` | no unit | Receives the value. | Must not be `NULL`. The caller owns the memory. |
  | `derivative` | `double *` | no unit | Receives the slope. | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double value, derivative;
      int32_t status = rm_orthopoly_gegenbauer_c_with_derivative(3, 1.0, 0.5, &value, &derivative, NULL);
      printf("status = %d, value = %.15g, derivative = %.15g\n", (int)status, value, derivative);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, value = -1, derivative = 2
  ```

- **Method:** 

### `gegenbauer_c_all`

- **In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:**

  ```c
  int32_t rm_orthopoly_gegenbauer_c_all(double lambda, double x, double * out, size_t len, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_gegenbauer_c_all_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `double` | no unit | The Gegenbauer shape parameter. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `out` | `double *` | no unit | Receives the value (or the integer answer). | Must not be `NULL`. The caller owns the memory. |
  | `len` | `size_t` | items | The number of items in each output array. The caller sets it. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double out[4];
      int32_t status = rm_orthopoly_gegenbauer_c_all(1.0, 0.5, out, 4, NULL);
      printf("status = %d\n", (int)status);
      for (int k = 0; k < 4; k++) printf("order %d: %.15g\n", k, out[k]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  order 0: 1
  order 1: 1
  order 2: 0
  order 3: -1
  ```

- **Method:** 

### `jacobi_p`

- **In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

- **Call:**

  ```c
  int32_t rm_orthopoly_jacobi_p(size_t n, double alpha, double beta, double x, double * out, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_jacobi_p_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | no unit | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `alpha` | `double` | no unit | The `alpha` coefficients. | none beyond the type |
  | `beta` | `double` | no unit | The `beta` coefficients. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `out` | `double *` | no unit | Receives the value (or the integer answer). | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double out;
      int32_t status = rm_orthopoly_jacobi_p(3, 0.5, 1.5, 0.5, &out, NULL);
      printf("status = %d, value = %.15g\n", (int)status, out);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, value = -0.65625
  ```

- **Method:** 

### `jacobi_p_with_derivative`

- **In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:**

  ```c
  int32_t rm_orthopoly_jacobi_p_with_derivative(size_t n, double alpha, double beta, double x, double * value, double * derivative, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_jacobi_p_with_derivative_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | no unit | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `alpha` | `double` | no unit | The `alpha` coefficients. | none beyond the type |
  | `beta` | `double` | no unit | The `beta` coefficients. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `value` | `double *` | no unit | Receives the value. | Must not be `NULL`. The caller owns the memory. |
  | `derivative` | `double *` | no unit | Receives the slope. | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double value, derivative;
      int32_t status = rm_orthopoly_jacobi_p_with_derivative(3, 0.5, 1.5, 0.5, &value, &derivative, NULL);
      printf("status = %d, value = %.15g, derivative = %.15g\n", (int)status, value, derivative);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, value = -0.65625, derivative = 2.22044604925031e-16
  ```

- **Method:** 

### `jacobi_p_all`

- **In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:**

  ```c
  int32_t rm_orthopoly_jacobi_p_all(double alpha, double beta, double x, double * out, size_t len, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_jacobi_p_all_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `double` | no unit | The `alpha` coefficients. | none beyond the type |
  | `beta` | `double` | no unit | The `beta` coefficients. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `out` | `double *` | no unit | Receives the value (or the integer answer). | Must not be `NULL`. The caller owns the memory. |
  | `len` | `size_t` | items | The number of items in each output array. The caller sets it. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double out[4];
      int32_t status = rm_orthopoly_jacobi_p_all(0.5, 1.5, 0.5, out, 4, NULL);
      printf("status = %d\n", (int)status);
      for (int k = 0; k < 4; k++) printf("order %d: %.15g\n", k, out[k]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  order 0: 1
  order 1: 0.5
  order 2: -0.3125
  order 3: -0.65625
  ```

- **Method:** 

### `recurrence_coefficients`

- **In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

- **Call:**

  ```c
  int32_t rm_orthopoly_recurrence_coefficients(int32_t family, double a, double b, size_t k, double * alpha, double * beta, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_recurrence_coefficients_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `int32_t` | no unit | The family code. Use a `RM_ORTHOPOLY_FAMILY_` constant. | none beyond the type |
  | `a` | `double` | no unit | The first shape parameter of the family (`alpha` or `lambda`). It is ignored when the family has none. | none beyond the type |
  | `b` | `double` | no unit | The second shape parameter of the family (`beta` for Jacobi). It is ignored for other families. | none beyond the type |
  | `k` | `size_t` | items | The index of the coefficient pair to compute. | none beyond the type |
  | `alpha` | `double *` | no unit | The `alpha` coefficients. | Must not be `NULL`. The caller owns the memory. |
  | `beta` | `double *` | no unit | The `beta` coefficients. | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double alpha, beta;
      int32_t status = rm_orthopoly_recurrence_coefficients(RM_ORTHOPOLY_FAMILY_JACOBI, 0.5, 1.5, 2, &alpha, &beta, NULL);
      printf("status = %d, alpha_2 = %.15g, beta_2 = %.15g\n", (int)status, alpha, beta);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, alpha_2 = 0.0416666666666667, beta_2 = 0.222222222222222
  ```

- **Method:** 

### `recurrence_table`

- **In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

- **Call:**

  ```c
  int32_t rm_orthopoly_recurrence_table(int32_t family, double a, double b, double * alpha, double * beta, size_t len, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_recurrence_table_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `int32_t` | no unit | The family code. Use a `RM_ORTHOPOLY_FAMILY_` constant. | none beyond the type |
  | `a` | `double` | no unit | The first shape parameter of the family (`alpha` or `lambda`). It is ignored when the family has none. | none beyond the type |
  | `b` | `double` | no unit | The second shape parameter of the family (`beta` for Jacobi). It is ignored for other families. | none beyond the type |
  | `alpha` | `double *` | no unit | The `alpha` coefficients. | Must not be `NULL`. The caller owns the memory. |
  | `beta` | `double *` | no unit | The `beta` coefficients. | Must not be `NULL`. The caller owns the memory. |
  | `len` | `size_t` | items | The number of items in each output array. The caller sets it. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double alpha[3], beta[3];
      int32_t status = rm_orthopoly_recurrence_table(RM_ORTHOPOLY_FAMILY_JACOBI, 0.5, 1.5, alpha, beta, 3, NULL);
      printf("status = %d\n", (int)status);
      for (int k = 0; k < 3; k++) printf("k = %d: alpha = %.15g, beta = %.15g\n", k, alpha[k], beta[k]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  k = 0: alpha = 0.25, beta = 1.5707963267949
  k = 1: alpha = 0.0833333333333333, beta = 0.1875
  k = 2: alpha = 0.0416666666666667, beta = 0.222222222222222
  ```

- **Method:** 

### `gauss_legendre`

- **In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

- **Call:**

  ```c
  int32_t rm_orthopoly_gauss_legendre(double * nodes, double * weights, size_t n, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_gauss_legendre_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nodes` | `double *` | no unit | The nodes of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `weights` | `double *` | no unit | The weights of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `n` | `size_t` | items | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double nodes[3], weights[3];
      int32_t status = rm_orthopoly_gauss_legendre(nodes, weights, 3, NULL);
      printf("status = %d\n", (int)status);
      for (int i = 0; i < 3; i++) printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  node = -0.774596669241483, weight = 0.555555555555555
  node = 0, weight = 0.888888888888889
  node = 0.774596669241483, weight = 0.555555555555555
  ```

- **Method:** 

### `gauss_chebyshev_t`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

- **Call:**

  ```c
  int32_t rm_orthopoly_gauss_chebyshev_t(double * nodes, double * weights, size_t n, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_gauss_chebyshev_t_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nodes` | `double *` | no unit | The nodes of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `weights` | `double *` | no unit | The weights of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `n` | `size_t` | items | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double nodes[3], weights[3];
      int32_t status = rm_orthopoly_gauss_chebyshev_t(nodes, weights, 3, NULL);
      printf("status = %d\n", (int)status);
      for (int i = 0; i < 3; i++) printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  node = -0.866025403784439, weight = 1.0471975511966
  node = 0, weight = 1.0471975511966
  node = 0.866025403784439, weight = 1.0471975511966
  ```

- **Method:** 

### `gauss_chebyshev_u`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

- **Call:**

  ```c
  int32_t rm_orthopoly_gauss_chebyshev_u(double * nodes, double * weights, size_t n, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_gauss_chebyshev_u_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nodes` | `double *` | no unit | The nodes of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `weights` | `double *` | no unit | The weights of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `n` | `size_t` | items | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double nodes[3], weights[3];
      int32_t status = rm_orthopoly_gauss_chebyshev_u(nodes, weights, 3, NULL);
      printf("status = %d\n", (int)status);
      for (int i = 0; i < 3; i++) printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  node = -0.707106781186548, weight = 0.392699081698724
  node = 0, weight = 0.785398163397448
  node = 0.707106781186548, weight = 0.392699081698724
  ```

- **Method:** 

### `gauss_lobatto_legendre`

- **In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

- **Call:**

  ```c
  int32_t rm_orthopoly_gauss_lobatto_legendre(double * nodes, double * weights, size_t n, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_gauss_lobatto_legendre_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nodes` | `double *` | no unit | The nodes of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `weights` | `double *` | no unit | The weights of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `n` | `size_t` | items | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double nodes[3], weights[3];
      int32_t status = rm_orthopoly_gauss_lobatto_legendre(nodes, weights, 3, NULL);
      printf("status = %d\n", (int)status);
      for (int i = 0; i < 3; i++) printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  node = -1, weight = 0.333333333333333
  node = -0, weight = 1.33333333333333
  node = 1, weight = 0.333333333333333
  ```

- **Method:** 

### `gauss_radau_legendre`

- **In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

- **Call:**

  ```c
  int32_t rm_orthopoly_gauss_radau_legendre(double * nodes, double * weights, size_t n, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_gauss_radau_legendre_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nodes` | `double *` | no unit | The nodes of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `weights` | `double *` | no unit | The weights of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `n` | `size_t` | items | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double nodes[3], weights[3];
      int32_t status = rm_orthopoly_gauss_radau_legendre(nodes, weights, 3, NULL);
      printf("status = %d\n", (int)status);
      for (int i = 0; i < 3; i++) printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  node = -1, weight = 0.222222222222222
  node = -0.289897948556636, weight = 1.02497165237684
  node = 0.689897948556636, weight = 0.752806125400936
  ```

- **Method:** 

### `gauss_hermite`

- **In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

- **Call:**

  ```c
  int32_t rm_orthopoly_gauss_hermite(double * nodes, double * weights, double * work, size_t n, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_gauss_hermite_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nodes` | `double *` | no unit | The nodes of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `weights` | `double *` | no unit | The weights of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `work` | `double *` | no unit | Scratch storage that the caller owns. The library writes to it. | Must not be `NULL`. The caller owns the memory. |
  | `n` | `size_t` | items | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double nodes[3], weights[3];
      double work[3];
      int32_t status = rm_orthopoly_gauss_hermite(nodes, weights, work, 3, NULL);
      printf("status = %d\n", (int)status);
      for (int i = 0; i < 3; i++) printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  node = -1.22474487139159, weight = 0.295408975150919
  node = 0, weight = 1.18163590060368
  node = 1.22474487139159, weight = 0.295408975150919
  ```

- **Method:** 

### `gauss_hermite_e`

- **In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

- **Call:**

  ```c
  int32_t rm_orthopoly_gauss_hermite_e(double * nodes, double * weights, double * work, size_t n, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_gauss_hermite_e_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nodes` | `double *` | no unit | The nodes of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `weights` | `double *` | no unit | The weights of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `work` | `double *` | no unit | Scratch storage that the caller owns. The library writes to it. | Must not be `NULL`. The caller owns the memory. |
  | `n` | `size_t` | items | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double nodes[3], weights[3];
      double work[3];
      int32_t status = rm_orthopoly_gauss_hermite_e(nodes, weights, work, 3, NULL);
      printf("status = %d\n", (int)status);
      for (int i = 0; i < 3; i++) printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  node = -1.73205080756888, weight = 0.417771379105167
  node = 0, weight = 1.67108551642067
  node = 1.73205080756888, weight = 0.417771379105167
  ```

- **Method:** 

### `gauss_laguerre`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

- **Call:**

  ```c
  int32_t rm_orthopoly_gauss_laguerre(double * nodes, double * weights, double * work, size_t n, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_gauss_laguerre_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nodes` | `double *` | no unit | The nodes of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `weights` | `double *` | no unit | The weights of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `work` | `double *` | no unit | Scratch storage that the caller owns. The library writes to it. | Must not be `NULL`. The caller owns the memory. |
  | `n` | `size_t` | items | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double nodes[3], weights[3];
      double work[3];
      int32_t status = rm_orthopoly_gauss_laguerre(nodes, weights, work, 3, NULL);
      printf("status = %d\n", (int)status);
      for (int i = 0; i < 3; i++) printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  node = 0.415774556783479, weight = 0.711093009929173
  node = 2.29428036027904, weight = 0.278517733569241
  node = 6.28994508293748, weight = 0.0103892565015861
  ```

- **Method:** 

### `gauss_gen_laguerre`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

- **Call:**

  ```c
  int32_t rm_orthopoly_gauss_gen_laguerre(double alpha, double * nodes, double * weights, double * work, size_t n, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_gauss_gen_laguerre_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `double` | no unit | The `alpha` coefficients. | none beyond the type |
  | `nodes` | `double *` | no unit | The nodes of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `weights` | `double *` | no unit | The weights of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `work` | `double *` | no unit | Scratch storage that the caller owns. The library writes to it. | Must not be `NULL`. The caller owns the memory. |
  | `n` | `size_t` | items | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double nodes[3], weights[3];
      double work[3];
      int32_t status = rm_orthopoly_gauss_gen_laguerre(0.5, nodes, weights, work, 3, NULL);
      printf("status = %d\n", (int)status);
      for (int i = 0; i < 3; i++) printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  node = 0.666325907702371, weight = 0.567186277840311
  node = 2.80077505415026, weight = 0.305371768844547
  node = 7.03289903814737, weight = 0.0136688787679001
  ```

- **Method:** 

### `gauss_gegenbauer`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

- **Call:**

  ```c
  int32_t rm_orthopoly_gauss_gegenbauer(double lambda, double * nodes, double * weights, double * work, size_t n, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_gauss_gegenbauer_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lambda` | `double` | no unit | The Gegenbauer shape parameter. | none beyond the type |
  | `nodes` | `double *` | no unit | The nodes of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `weights` | `double *` | no unit | The weights of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `work` | `double *` | no unit | Scratch storage that the caller owns. The library writes to it. | Must not be `NULL`. The caller owns the memory. |
  | `n` | `size_t` | items | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double nodes[3], weights[3];
      double work[3];
      int32_t status = rm_orthopoly_gauss_gegenbauer(1.0, nodes, weights, work, 3, NULL);
      printf("status = %d\n", (int)status);
      for (int i = 0; i < 3; i++) printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  node = -0.707106781186547, weight = 0.392699081698724
  node = 0, weight = 0.785398163397448
  node = 0.707106781186547, weight = 0.392699081698724
  ```

- **Method:** 

### `gauss_jacobi`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

- **Call:**

  ```c
  int32_t rm_orthopoly_gauss_jacobi(double alpha, double beta, double * nodes, double * weights, double * work, size_t n, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_gauss_jacobi_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `double` | no unit | The `alpha` coefficients. | none beyond the type |
  | `beta` | `double` | no unit | The `beta` coefficients. | none beyond the type |
  | `nodes` | `double *` | no unit | The nodes of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `weights` | `double *` | no unit | The weights of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `work` | `double *` | no unit | Scratch storage that the caller owns. The library writes to it. | Must not be `NULL`. The caller owns the memory. |
  | `n` | `size_t` | items | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double nodes[3], weights[3];
      double work[3];
      int32_t status = rm_orthopoly_gauss_jacobi(0.5, 1.5, nodes, weights, work, 3, NULL);
      printf("status = %d\n", (int)status);
      for (int i = 0; i < 3; i++) printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  node = -0.537986204352048, weight = 0.241593923125581
  node = 0.15282886386478, weight = 0.803073960008211
  node = 0.760157340487268, weight = 0.526128443661105
  ```

- **Method:** 

### `gauss_from_recurrence`

- **In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

- **Call:**

  ```c
  int32_t rm_orthopoly_gauss_from_recurrence(const double * alpha, const double * beta, double * nodes, double * weights, double * work, size_t n, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_gauss_from_recurrence_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `const double *` | no unit | The `alpha` coefficients. | Must not be `NULL` when the length is above 0. |
  | `beta` | `const double *` | no unit | The `beta` coefficients. | Must not be `NULL` when the length is above 0. |
  | `nodes` | `double *` | no unit | The nodes of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `weights` | `double *` | no unit | The weights of the rule. | Must not be `NULL`. The caller owns the memory. |
  | `work` | `double *` | no unit | Scratch storage that the caller owns. The library writes to it. | Must not be `NULL`. The caller owns the memory. |
  | `n` | `size_t` | items | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double alpha[3], beta[3], nodes[3], weights[3], work[3];
      rm_orthopoly_recurrence_table(RM_ORTHOPOLY_FAMILY_LEGENDRE, 0.0, 0.0, alpha, beta, 3, NULL);
      int32_t status = rm_orthopoly_gauss_from_recurrence(alpha, beta, nodes, weights, work, 3, NULL);
      printf("status = %d\n", (int)status);
      for (int i = 0; i < 3; i++) printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  node = -0.774596669241483, weight = 0.555555555555556
  node = 0, weight = 0.888888888888889
  node = 0.774596669241483, weight = 0.555555555555556
  ```

- **Method:** 

### `chebyshev_series`

- **In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

- **Call:**

  ```c
  int32_t rm_orthopoly_chebyshev_series(const double * coeffs, size_t len, double x, double * out, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_chebyshev_series_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `const double *` | no unit | The coefficients, from order 0 up. | Must not be `NULL` when the length is above 0. |
  | `len` | `size_t` | items | The number of items in each output array. The caller sets it. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `out` | `double *` | no unit | Receives the value (or the integer answer). | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      const double coeffs[3] = {1.0, 2.0, 3.0};
      double out;
      int32_t status = rm_orthopoly_chebyshev_series(coeffs, 3, 0.5, &out, NULL);
      printf("status = %d, sum = %.15g\n", (int)status, out);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, sum = 0.5
  ```

- **Method:** 

### `legendre_series`

- **In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

- **Call:**

  ```c
  int32_t rm_orthopoly_legendre_series(const double * coeffs, size_t len, double x, double * out, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_legendre_series_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coeffs` | `const double *` | no unit | The coefficients, from order 0 up. | Must not be `NULL` when the length is above 0. |
  | `len` | `size_t` | items | The number of items in each output array. The caller sets it. | none beyond the type |
  | `x` | `double` | no unit | The point where the function is computed. It is a number with no unit. | none beyond the type |
  | `out` | `double *` | no unit | Receives the value (or the integer answer). | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      const double coeffs[3] = {1.0, 2.0, 3.0};
      double out;
      int32_t status = rm_orthopoly_legendre_series(coeffs, 3, 0.5, &out, NULL);
      printf("status = %d, sum = %.15g\n", (int)status, out);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, sum = 1.625
  ```

- **Method:** 

### `stieltjes`

- **In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

- **Call:**

  ```c
  int32_t rm_orthopoly_stieltjes(const double * nodes, const double * weights, size_t n, double * alpha, double * beta, size_t m, double * work, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_stieltjes_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nodes` | `const double *` | no unit | The nodes of the rule. | Must not be `NULL` when the length is above 0. |
  | `weights` | `const double *` | no unit | The weights of the rule. | Must not be `NULL` when the length is above 0. |
  | `n` | `size_t` | items | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `alpha` | `double *` | no unit | The `alpha` coefficients. | Must not be `NULL`. The caller owns the memory. |
  | `beta` | `double *` | no unit | The `beta` coefficients. | Must not be `NULL`. The caller owns the memory. |
  | `m` | `size_t` | items | The number of coefficients to compute. | none beyond the type |
  | `work` | `double *` | no unit | Scratch storage that the caller owns. The library writes to it. | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double nodes[3], weights[3], alpha[3], beta[3], work[6];
      rm_orthopoly_gauss_legendre(nodes, weights, 3, NULL);
      int32_t status = rm_orthopoly_stieltjes(nodes, weights, 3, alpha, beta, 3, work, NULL);
      printf("status = %d\n", (int)status);
      for (int k = 0; k < 3; k++) printf("k = %d: alpha = %.15g, beta = %.15g\n", k, alpha[k], beta[k]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  k = 0: alpha = 0, beta = 2
  k = 1: alpha = 0, beta = 0.333333333333333
  k = 2: alpha = 0, beta = 0.266666666666667
  ```

- **Method:** 

### `lanczos`

- **In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

- **Call:**

  ```c
  int32_t rm_orthopoly_lanczos(const double * nodes, const double * weights, size_t n, double * alpha, double * beta, size_t m, double * work, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_lanczos_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nodes` | `const double *` | no unit | The nodes of the rule. | Must not be `NULL` when the length is above 0. |
  | `weights` | `const double *` | no unit | The weights of the rule. | Must not be `NULL` when the length is above 0. |
  | `n` | `size_t` | items | The number of nodes. Each array of the call has this length. | none beyond the type |
  | `alpha` | `double *` | no unit | The `alpha` coefficients. | Must not be `NULL`. The caller owns the memory. |
  | `beta` | `double *` | no unit | The `beta` coefficients. | Must not be `NULL`. The caller owns the memory. |
  | `m` | `size_t` | items | The number of coefficients to compute. | none beyond the type |
  | `work` | `double *` | no unit | Scratch storage that the caller owns. The library writes to it. | Must not be `NULL`. The caller owns the memory. |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double nodes[3], weights[3], alpha[3], beta[3], work[6];
      rm_orthopoly_gauss_legendre(nodes, weights, 3, NULL);
      int32_t status = rm_orthopoly_lanczos(nodes, weights, 3, alpha, beta, 3, work, NULL);
      printf("status = %d\n", (int)status);
      for (int k = 0; k < 3; k++) printf("k = %d: alpha = %.15g, beta = %.15g\n", k, alpha[k], beta[k]);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  k = 0: alpha = -5.55111512312578e-17, beta = 2
  k = 1: alpha = -3.33066907387547e-16, beta = 0.333333333333333
  k = 2: alpha = 1.11022302462516e-16, beta = 0.266666666666667
  ```

- **Method:** 

### `family_check`

- **In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

- **Call:**

  ```c
  int32_t rm_orthopoly_family_check(int32_t family, double a, double b, rm_orthopoly_error * detail);
  ```

  The `float` form is `rm_orthopoly_family_check_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `int32_t` | no unit |  | none beyond the type |
  | `a` | `double` | no unit | The first shape parameter of the family (`alpha` or `lambda`). It is ignored when the family has none. | none beyond the type |
  | `b` | `double` | no unit | The second shape parameter of the family (`beta` for Jacobi). It is ignored for other families. | none beyond the type |
  | `detail` | `rm_orthopoly_error *` | none | Optional error detail. It receives the status and the cause of a failure. | May be `NULL`. When not null, it points to one `rm_orthopoly_error`. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | A required pointer is null. | Give a valid pointer. |
  | 9 (`RM_ORTHOPOLY_UNKNOWN_FAMILY`) | The family code is unknown. | Use a `RM_ORTHOPOLY_FAMILY_` constant. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      rm_orthopoly_error detail;
      int32_t status = rm_orthopoly_family_check(RM_ORTHOPOLY_FAMILY_JACOBI, 0.5, 1.5, &detail);
      printf("status = %d\n", (int)status);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0
  ```

- **Method:** 

### `family_support`

- **In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

- **Call:**

  ```c
  int32_t rm_orthopoly_family_support(int32_t family, double a, double b, double * lo, double * hi);
  ```

  The `float` form is `rm_orthopoly_family_support_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `int32_t` | no unit |  | none beyond the type |
  | `a` | `double` | no unit | The first shape parameter of the family (`alpha` or `lambda`). It is ignored when the family has none. | none beyond the type |
  | `b` | `double` | no unit | The second shape parameter of the family (`beta` for Jacobi). It is ignored for other families. | none beyond the type |
  | `lo` | `double *` | no unit | Receives the low end of the range. | Must not be `NULL`. The caller owns the memory. |
  | `hi` | `double *` | no unit | Receives the high end of the range. | Must not be `NULL`. The caller owns the memory. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 9 (`RM_ORTHOPOLY_UNKNOWN_FAMILY`) | The family code is unknown. | Use a `RM_ORTHOPOLY_FAMILY_` constant. |
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | An output pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      double lo, hi;
      int32_t status = rm_orthopoly_family_support(RM_ORTHOPOLY_FAMILY_LAGUERRE, 0.5, 0.0, &lo, &hi);
      printf("status = %d, low = %.15g, high = %.15g\n", (int)status, lo, hi);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, low = 0, high = inf
  ```

- **Method:** 

### `family_is_symmetric`

- **In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

- **Call:**

  ```c
  int32_t rm_orthopoly_family_is_symmetric(int32_t family, double a, double b, int32_t * out);
  ```

  The `float` form is `rm_orthopoly_family_is_symmetric_f32`, with `float` in place of `double`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `family` | `int32_t` | no unit |  | none beyond the type |
  | `a` | `double` | no unit | The first shape parameter of the family (`alpha` or `lambda`). It is ignored when the family has none. | none beyond the type |
  | `b` | `double` | no unit | The second shape parameter of the family (`beta` for Jacobi). It is ignored for other families. | none beyond the type |
  | `out` | `int32_t *` | no unit | Receives the value (or the integer answer). | Must not be `NULL`. The caller owns the memory. |

- **Result:** The function returns an `int32_t` status. 0 means success, and only then are the outputs written. 
- **Errors:**

  | Status | Cause | What to correct |
  |---|---|---|
  | 9 (`RM_ORTHOPOLY_UNKNOWN_FAMILY`) | The family code is unknown. | Use a `RM_ORTHOPOLY_FAMILY_` constant. |
  | 6 (`RM_ORTHOPOLY_NULL_POINTER`) | An output pointer is null. | Give a valid pointer. |

- **Example:**

  ```c
  #include <stdio.h>
  #include "ricemath_orthopoly.h"

  int main(void) {
      int32_t symmetric;
      int32_t status = rm_orthopoly_family_is_symmetric(RM_ORTHOPOLY_FAMILY_HERMITE_H, 0.0, 0.0, &symmetric);
      printf("status = %d, symmetric = %d\n", (int)status, (int)symmetric);
      return 0;
  }
  ```

  Printed result:

  ```text
  status = 0, symmetric = 1
  ```

- **Method:** 

## Errors

Every function returns an `int32_t` status. Check it before you use an output. Status constants have the prefix `RM_ORTHOPOLY_`.

| Code | Constant | Meaning |
|---|---|---|
| 0 | `OK` | Success |
| 1 | `INVALID_INPUT` | Invalid input |
| 2 | `ORDER_TOO_LARGE` | Order exceeds the limit |
| 3 | `LENGTH_MISMATCH` | Slice lengths disagree |
| 4 | `EMPTY_SLICE` | Empty slice |
| 5 | `NO_CONVERGENCE` | Iteration did not converge |
| 6 | `NULL_POINTER` | Required pointer is null |
| 7 | `PANIC` | Caught Rust panic |
| 8 | `UNKNOWN_ERROR` | Unrecognized core error |
| 9 | `UNKNOWN_FAMILY` | Unrecognized family code |

`rm_orthopoly_status_name(status)` returns the name of a status as text (`"unknown"` for other codes). Do not free it.

A function with a `detail` argument can fill an error struct. The header declares:

```c
typedef struct rm_orthopoly_error {
    uint64_t value;
    uint64_t limit;
    int32_t status;
    char name[20];
    char reason[64];
} rm_orthopoly_error;
```

`detail` may be `NULL`. Otherwise the function fills it once before it returns, also on success. At first `value`, `limit`, `name` and `reason` are zero, and `status` is the returned status. Then it copies these fields:

| Status | Fields filled beyond `status` |
|---|---|
| 1 | Argument `name` and `reason` |
| 2 | `name`, offending order into `value`, maximum into `limit` |
| 3 | `name`, found length into `value`, expected length into `limit` |
| 4 | `name` |
| 5 | `reason` |
| 0, 6, 7, 8, 9 | None |

Text is truncated to 19 bytes for `name` and 63 bytes for `reason`, then zero bytes follow. `family_support` and `family_is_symmetric` have no `detail` argument. An unknown family returns 9 before the check of the scalar output pointers.

## Number types

- `double` is a 64-bit float. The `_f32` functions use `float`, a 32-bit float.
- `size_t` holds an order or a length. The largest order is `rm_orthopoly_max_order()` (1,048,576).
- `int32_t` holds a status or a family code.
- `rm_orthopoly_version()` returns the version of the core as text. Do not free it.

### Pointers, memory and threads

The caller owns every array; the library allocates nothing. Supply the lengths
listed above, including scratch storage. Non-null pointers must be aligned and
valid for the stated number of items; writable regions must be exclusive and must
not overlap other arguments. Null checks do not validate other pointer properties.

A zero array length reads no array pointer, so that pointer may be `NULL`; an empty
input normally returns 4. A null array with positive length returns 6, as does a
required null scalar output. For discrete measures, `m = 0` with `n > 0` returns 3;
overflow of `2*n` returns 2 before any array access. Other input checks can also
reject an empty call; consult the header's per-routine status lists.

Status 0 writes outputs. Other statuses leave scalar outputs unchanged and output
array contents undefined. Work arrays are scratch storage. Check status before
using outputs. There is no global state: calls on separate data may run at the same
time. The caller must keep each call's writable storage separate.

## Accuracy

The library was compared with values computed at 60 digits of precision, and with a second independent source in `double` precision. The same checks ran for `double` and for `float`. The C functions give the same bits as the Rust core for the same inputs, and the gate compares them. The [validation report](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/validation-report.json) lists the largest error found for each of the 45 functions and each number type.

## Release notes

Newest first. These are the changes that a C user can see.

- **Unreleased:** nothing yet.
- **0.1.1 (2026-12-08, Rust crate):** the version number of the core is 0.1.1. The functions do not change.
- **0.1.0 (2026-12-08, Rust crate):** first release of the core. The C library is in this repository with all 45 numerical functions, in `double` and `float` forms, and a C99 header. It is in no package registry.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-orthopoly/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-orthopoly/issues).

## Technical notes

- The C library is a thin layer over the Rust crate. It has no algorithm of its own. The wrappers are in `capi/src/lib.rs`.
- Core calls run inside `catch_unwind(AssertUnwindSafe(...))`. A caught unwinding panic returns status 7 and does not unwind across the C boundary. An aborting panic cannot be caught.
- The C library uses the Rust standard library for panic handling. A `no_std` build for microcontrollers is not made yet.
- The gate checks that the header is valid C99 and valid C++11, builds the example below with the static and the shared library, and compares its output with the block below. The test `capi/tests/page_examples.rs` also compiles and runs each example of this page and compares its output with the block after it.

### Example program

[`capi/examples/example.c`](../capi/examples/example.c) evaluates Legendre and Jacobi
polynomials, prints a three-point Gauss-Legendre rule, integrates `x^4 exp(-x^2)`
over the real line by summing `w_i x_i^4` with a five-point Gauss-Hermite rule,
reads Laguerre recurrence coefficients, and reports an invalid Gegenbauer parameter.
Build it with the commands above, replacing `prog.c` with `capi/examples/example.c`.
The gate builds it with both libraries and compares both outputs with this block.

<!-- expected output of capi/examples/example.c -->
```text
P_3(0.5) = -0.4375
Jacobi f32: value = -0.193288, derivative = -2.22106
Legendre: node = -0.774596669241483, weight = 0.555555555555555
Legendre: node = 0, weight = 0.888888888888889
Legendre: node = 0.774596669241483, weight = 0.555555555555555
Integral x^4 exp(-x^2) = 1.32934038817914
Laguerre: alpha_2 = 5.5, beta_2 = 5
Gegenbauer: status = 1 (invalid_input), name = lambda, reason = must be finite, greater than -1/2 and not 0
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
