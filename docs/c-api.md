# ricemath-orthopoly, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-orthopoly/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orthopoly/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orthopoly/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orthopoly/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orthopoly/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orthopoly/blob/main/cobol/README.md)

This library does two jobs with special families of curves called orthogonal polynomials. First, it gives you the values of those curves at any point. Second, it gives you short lists of points and factors, called Gauss rules, to find the area under a curve. Engineers, scientists and data analysts use it when they must integrate or fit a smooth curve and do not want to compute it at thousands of points. For example, suppose each computation of your curve takes a long time. A Gauss rule with 5 points lets you compute the curve only 5 times, multiply each result by its factor and add them. For a smooth curve, the sum is very close to the true area. The library works on small devices, makes no memory requests and gives the same result on every platform.

This page is for C programmers. The library is a C99 header and a static or shared library. The header also works in C++ (it has `extern "C"` guards), so you can include it in a C++ program too.

## Install

Build the C library from this repository with Rust 1.85 or newer. The checks run on Linux. Use a C99 compiler.

```sh
cargo build --release -p ricemath-orthopoly-capi
```

This makes `target/release/libricemath_orthopoly_capi.a` (static) and `target/release/libricemath_orthopoly_capi.so` (shared).

- **Import line:** `#include "ricemath_orthopoly.h"`. The header is `capi/include/ricemath_orthopoly.h`. Give its folder to the compiler with `-I capi/include`.
- **Link the static library:**

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_orthopoly_capi.a -ldl -lpthread -lm -o prog
./prog
```

- **Link the shared library**, and set its search path when you run the program:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_orthopoly_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The shared library records only its own name (`libricemath_orthopoly_capi.so` on Linux, `@rpath/libricemath_orthopoly_capi.dylib` on macOS), so a program finds it through the search path or the install folder, not through the build folder.

The library uses the Rust standard library for panic handling. A `no_std` build for microcontrollers does not exist yet.

## Quick start

A program that gets a result. It computes the Legendre polynomial of order 3 at 0.5:

```c
#include "ricemath_orthopoly.h"
#include <stdio.h>

int main(void) {
    double out;
    rm_orthopoly_error detail;

    if (rm_orthopoly_legendre_p(3, 0.5, &out, &detail) != RM_ORTHOPOLY_OK) {
        return 1;
    }
    printf("P_3(0.5) = %.15g\n", out);
    return 0;
}
```

Printed result:

```text
P_3(0.5) = -0.4375
```

A program that shows an error. Order 2,000,000 is above the largest order (1,048,576). The call returns status 2, and `detail` says which argument failed:

```c
#include "ricemath_orthopoly.h"
#include <stdio.h>

int main(void) {
    double out;
    rm_orthopoly_error detail;
    int32_t status = rm_orthopoly_chebyshev_t(2000000, 0.5, &out, &detail);

    if (status != RM_ORTHOPOLY_OK) {
        printf("status = %d (%s), name = %s, value = %llu, limit = %llu\n", (int)status,
               rm_orthopoly_status_name(status), detail.name,
               (unsigned long long)detail.value, (unsigned long long)detail.limit);
        return 1;
    }
    printf("%.15g\n", out);
    return 0;
}
```

Printed result:

```text
status = 2 (order_too_large), name = n, value = 2000000, limit = 1048576
```

A longer program, [`capi/examples/example.c`](https://github.com/ricemath/ricemath-orthopoly/blob/main/capi/examples/example.c), evaluates Legendre and Jacobi
polynomials, prints a three-point Gauss-Legendre rule, integrates `x^4 exp(-x^2)`
over the real line by summing `w_i x_i^4` with a five-point Gauss-Hermite rule,
reads Laguerre recurrence coefficients, and reports an invalid Gegenbauer parameter.
Build it with the commands above, replacing `prog.c` with `capi/examples/example.c`.
It is built with both libraries, and both outputs are the same as this block.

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

## Prebuilt archives

You can get prebuilt archives instead of building the library. They are on the [releases page](https://github.com/ricemath/ricemath-orthopoly/releases): https://github.com/ricemath/ricemath-orthopoly/releases

Each archive has the C99 header, the shared library, the static library and the license files.

- **Name:** `ricemath-orthopoly-capi-<version>-<target>.tar.gz`. On Windows the name ends in `.zip`.
- **Targets:** `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`.
- **Levels:** Linux and Windows on x86-64 also have archives for a fixed processor level. They are named `ricemath-orthopoly-capi-<version>-<target>-<level>`.

| Archive | Level | Use |
| --- | --- | --- |
| normal: `ricemath-orthopoly-capi-<version>-<target>` | baseline | Recommended. Runs on every processor of the target. |
| `ricemath-orthopoly-capi-<version>-<target>-x86-64-v3` | x86-64-v3 | Processors with AVX2, BMI2, F16C, FMA, LZCNT and MOVBE. |
| `ricemath-orthopoly-capi-<version>-<target>-x86-64-v4` | x86-64-v4 | Processors that also have AVX-512 F, BW, CD, DQ and VL. |

The level builds do not use fused multiply-add, so the results are bit-equal to the normal archive. The release workflow replays the baseline results on each level archive. If the build runner has no AVX-512, the v4 archive is built and not run; the release text says so.

- **Your level:** on Linux, run `/lib64/ld-linux-x86-64.so.2 --help` and read the line `x86-64-v3 (supported, searched)` or `x86-64-v4 (supported, searched)` under the list of subdirectories.
- **Below the level:** a program that uses a level archive stops with an illegal instruction on a processor below that level. Use the normal archive there.
- **Check:** download `SHA256SUMS.txt` from the same release. Then run this command in the folder with the archives.

```sh
sha256sum -c SHA256SUMS.txt
```

## Functions

Each routine has a `double` form `rm_orthopoly_<name>` and a `float` form `rm_orthopoly_<name>_f32`. Every routine returns an `int32_t` status. 0 means success. Each polynomial family has three forms: one value, one value with its slope (`_with_derivative`), and a list of orders (`_all`).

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
- **slice**: A list of numbers that the caller makes and gives to a function.
- **`f32` and `f64`**: Number types with about 7 and 16 digits.
- **`MAX_ORDER`**: The largest order that the library accepts: 1,048,576.
- **NaN**: A value that means 'not a number'.

The table is the index. Each name links to its section.

| Function | Plain words |
|---|---|
| [`rm_orthopoly_legendre_p`](#legendre_p) | Tells you the value of the Legendre polynomial of order `n` at the point `x`. |
| [`rm_orthopoly_legendre_p_with_derivative`](#legendre_p_with_derivative) | Tells you the value of the Legendre polynomial and its slope at the point `x`. |
| [`rm_orthopoly_legendre_p_all`](#legendre_p_all) | Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. |
| [`rm_orthopoly_chebyshev_t`](#chebyshev_t) | Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. |
| [`rm_orthopoly_chebyshev_t_with_derivative`](#chebyshev_t_with_derivative) | Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. |
| [`rm_orthopoly_chebyshev_t_all`](#chebyshev_t_all) | Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. |
| [`rm_orthopoly_chebyshev_u`](#chebyshev_u) | Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. |
| [`rm_orthopoly_chebyshev_u_with_derivative`](#chebyshev_u_with_derivative) | Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. |
| [`rm_orthopoly_chebyshev_u_all`](#chebyshev_u_all) | Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. |
| [`rm_orthopoly_hermite_h`](#hermite_h) | Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. |
| [`rm_orthopoly_hermite_h_with_derivative`](#hermite_h_with_derivative) | Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. |
| [`rm_orthopoly_hermite_h_all`](#hermite_h_all) | Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. |
| [`rm_orthopoly_hermite_he`](#hermite_he) | Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. |
| [`rm_orthopoly_hermite_he_with_derivative`](#hermite_he_with_derivative) | Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. |
| [`rm_orthopoly_hermite_he_all`](#hermite_he_all) | Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. |
| [`rm_orthopoly_laguerre_l`](#laguerre_l) | Tells you the value of the Laguerre polynomial of order `n` at the point `x`. |
| [`rm_orthopoly_laguerre_l_with_derivative`](#laguerre_l_with_derivative) | Tells you the value of the Laguerre polynomial and its slope at the point `x`. |
| [`rm_orthopoly_laguerre_l_all`](#laguerre_l_all) | Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. |
| [`rm_orthopoly_gen_laguerre_l`](#gen_laguerre_l) | Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. |
| [`rm_orthopoly_gen_laguerre_l_with_derivative`](#gen_laguerre_l_with_derivative) | Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. |
| [`rm_orthopoly_gen_laguerre_l_all`](#gen_laguerre_l_all) | Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. |
| [`rm_orthopoly_gegenbauer_c`](#gegenbauer_c) | Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. |
| [`rm_orthopoly_gegenbauer_c_with_derivative`](#gegenbauer_c_with_derivative) | Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. |
| [`rm_orthopoly_gegenbauer_c_all`](#gegenbauer_c_all) | Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. |
| [`rm_orthopoly_jacobi_p`](#jacobi_p) | Tells you the value of the Jacobi polynomial of order `n` at the point `x`. |
| [`rm_orthopoly_jacobi_p_with_derivative`](#jacobi_p_with_derivative) | Tells you the value of the Jacobi polynomial and its slope at the point `x`. |
| [`rm_orthopoly_jacobi_p_all`](#jacobi_p_all) | Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. |
| [`rm_orthopoly_recurrence_coefficients`](#recurrence_coefficients) | Tells you the two numbers that link order `k` of a family to the next order, in the monic form. |
| [`rm_orthopoly_recurrence_table`](#recurrence_table) | Fills two lists with the recurrence coefficients of a family for many steps at once. |
| [`rm_orthopoly_gauss_legendre`](#gauss_legendre) | Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. |
| [`rm_orthopoly_gauss_chebyshev_t`](#gauss_chebyshev_t) | Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. |
| [`rm_orthopoly_gauss_chebyshev_u`](#gauss_chebyshev_u) | Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. |
| [`rm_orthopoly_gauss_lobatto_legendre`](#gauss_lobatto_legendre) | Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. |
| [`rm_orthopoly_gauss_radau_legendre`](#gauss_radau_legendre) | Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. |
| [`rm_orthopoly_gauss_hermite`](#gauss_hermite) | Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). |
| [`rm_orthopoly_gauss_hermite_e`](#gauss_hermite_e) | Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). |
| [`rm_orthopoly_gauss_laguerre`](#gauss_laguerre) | Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. |
| [`rm_orthopoly_gauss_gen_laguerre`](#gauss_gen_laguerre) | Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. |
| [`rm_orthopoly_gauss_gegenbauer`](#gauss_gegenbauer) | Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. |
| [`rm_orthopoly_gauss_jacobi`](#gauss_jacobi) | Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. |
| [`rm_orthopoly_gauss_from_recurrence`](#gauss_from_recurrence) | Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. |
| [`rm_orthopoly_chebyshev_series`](#chebyshev_series) | Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. |
| [`rm_orthopoly_legendre_series`](#legendre_series) | Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. |
| [`rm_orthopoly_stieltjes`](#stieltjes) | Finds the recurrence coefficients of a list of weighted points. |
| [`rm_orthopoly_lanczos`](#lanczos) | Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. |
| [`rm_orthopoly_family_check`](#family_check) | Tells you if the shape parameters of a family are allowed. |
| [`rm_orthopoly_family_support`](#family_support) | Tells you the range where the weight of the family lives. |
| [`rm_orthopoly_family_is_symmetric`](#family_is_symmetric) | Tells you if the polynomials of the family are mirror images about zero. |

### `legendre_p`

- **In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

- **Call:** `int32_t rm_orthopoly_legendre_p(size_t n, double x, double *out, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_legendre_p_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the order of the polynomial. | It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576). |
| `x` | `double` (`float` in `_f32`) | none | the point where you want the value. | It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |
| `out` | `double *` (`float` in `_f32`) | none | the output value. One item. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. The value, as a number of the same type as `x` (`f32` or `f64`). On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `n` is above `MAX_ORDER` (1,048,576). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double out;
if (rm_orthopoly_legendre_p(3, 0.5, &out, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
```

Printed result:

```text
-0.4375
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `legendre_p_with_derivative`

- **In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `int32_t rm_orthopoly_legendre_p_with_derivative(size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_legendre_p_with_derivative_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the order of the polynomial. | It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576). |
| `x` | `double` (`float` in `_f32`) | none | the point where you want the value. | It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |
| `value` | `double *` (`float` in `_f32`) | none | the output value. One item. | Not null. |
| `derivative` | `double *` (`float` in `_f32`) | none | the output slope. One item. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. A pair: the value and the slope, both of the same type as `x`. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `n` is above `MAX_ORDER` (1,048,576). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double value, derivative;
if (rm_orthopoly_legendre_p_with_derivative(3, 0.5, &value, &derivative, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("value = %.15g, derivative = %.15g\n", value, derivative);
```

Printed result:

```text
value = -0.4375, derivative = 0.375
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `legendre_p_all`

- **In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `int32_t rm_orthopoly_legendre_p_all(double x, double *out, size_t len, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_legendre_p_all_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | the point where you want the values. | It is a number with no unit. It must be finite (not NaN and not infinite). |
| `out` | `double *` (`float` in `_f32`) | none | the list (slice) that receives the values. | The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577. |
| `len` | `size_t` | none | the number of items in the output list. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `out` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double out[4];
size_t i;
if (rm_orthopoly_legendre_p_all(0.5, out, 4, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 4; ++i) {
    printf("order %u: %.15g\n", (unsigned)i, out[i]);
}
```

Printed result:

```text
order 0: 1
order 1: 0.5
order 2: -0.125
order 3: -0.4375
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_t`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

- **Call:** `int32_t rm_orthopoly_chebyshev_t(size_t n, double x, double *out, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_chebyshev_t_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the order of the polynomial. | It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576). |
| `x` | `double` (`float` in `_f32`) | none | the point where you want the value. | It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |
| `out` | `double *` (`float` in `_f32`) | none | the output value. One item. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. The value, as a number of the same type as `x` (`f32` or `f64`). On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `n` is above `MAX_ORDER` (1,048,576). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double out;
if (rm_orthopoly_chebyshev_t(3, 0.5, &out, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
```

Printed result:

```text
-1
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_t_with_derivative`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `int32_t rm_orthopoly_chebyshev_t_with_derivative(size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_chebyshev_t_with_derivative_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the order of the polynomial. | It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576). |
| `x` | `double` (`float` in `_f32`) | none | the point where you want the value. | It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |
| `value` | `double *` (`float` in `_f32`) | none | the output value. One item. | Not null. |
| `derivative` | `double *` (`float` in `_f32`) | none | the output slope. One item. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. A pair: the value and the slope, both of the same type as `x`. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `n` is above `MAX_ORDER` (1,048,576). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double value, derivative;
if (rm_orthopoly_chebyshev_t_with_derivative(3, 0.5, &value, &derivative, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("value = %.15g, derivative = %.15g\n", value, derivative);
```

Printed result:

```text
value = -1, derivative = 0
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_t_all`

- **In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `int32_t rm_orthopoly_chebyshev_t_all(double x, double *out, size_t len, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_chebyshev_t_all_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | the point where you want the values. | It is a number with no unit. It must be finite (not NaN and not infinite). |
| `out` | `double *` (`float` in `_f32`) | none | the list (slice) that receives the values. | The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577. |
| `len` | `size_t` | none | the number of items in the output list. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `out` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double out[4];
size_t i;
if (rm_orthopoly_chebyshev_t_all(0.5, out, 4, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 4; ++i) {
    printf("order %u: %.15g\n", (unsigned)i, out[i]);
}
```

Printed result:

```text
order 0: 1
order 1: 0.5
order 2: -0.5
order 3: -1
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_u`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

- **Call:** `int32_t rm_orthopoly_chebyshev_u(size_t n, double x, double *out, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_chebyshev_u_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the order of the polynomial. | It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576). |
| `x` | `double` (`float` in `_f32`) | none | the point where you want the value. | It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |
| `out` | `double *` (`float` in `_f32`) | none | the output value. One item. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. The value, as a number of the same type as `x` (`f32` or `f64`). On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `n` is above `MAX_ORDER` (1,048,576). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double out;
if (rm_orthopoly_chebyshev_u(3, 0.5, &out, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
```

Printed result:

```text
-1
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_u_with_derivative`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `int32_t rm_orthopoly_chebyshev_u_with_derivative(size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_chebyshev_u_with_derivative_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the order of the polynomial. | It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576). |
| `x` | `double` (`float` in `_f32`) | none | the point where you want the value. | It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |
| `value` | `double *` (`float` in `_f32`) | none | the output value. One item. | Not null. |
| `derivative` | `double *` (`float` in `_f32`) | none | the output slope. One item. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. A pair: the value and the slope, both of the same type as `x`. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `n` is above `MAX_ORDER` (1,048,576). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double value, derivative;
if (rm_orthopoly_chebyshev_u_with_derivative(3, 0.5, &value, &derivative, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("value = %.15g, derivative = %.15g\n", value, derivative);
```

Printed result:

```text
value = -1, derivative = 2
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_u_all`

- **In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `int32_t rm_orthopoly_chebyshev_u_all(double x, double *out, size_t len, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_chebyshev_u_all_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | the point where you want the values. | It is a number with no unit. It must be finite (not NaN and not infinite). |
| `out` | `double *` (`float` in `_f32`) | none | the list (slice) that receives the values. | The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577. |
| `len` | `size_t` | none | the number of items in the output list. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `out` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double out[4];
size_t i;
if (rm_orthopoly_chebyshev_u_all(0.5, out, 4, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 4; ++i) {
    printf("order %u: %.15g\n", (unsigned)i, out[i]);
}
```

Printed result:

```text
order 0: 1
order 1: 1
order 2: 0
order 3: -1
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_h`

- **In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

- **Call:** `int32_t rm_orthopoly_hermite_h(size_t n, double x, double *out, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_hermite_h_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the order of the polynomial. | It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576). |
| `x` | `double` (`float` in `_f32`) | none | the point where you want the value. | It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed. |
| `out` | `double *` (`float` in `_f32`) | none | the output value. One item. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. The value, as a number of the same type as `x` (`f32` or `f64`). On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `n` is above `MAX_ORDER` (1,048,576). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double out;
if (rm_orthopoly_hermite_h(3, 0.5, &out, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
```

Printed result:

```text
-5
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_h_with_derivative`

- **In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `int32_t rm_orthopoly_hermite_h_with_derivative(size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_hermite_h_with_derivative_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the order of the polynomial. | It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576). |
| `x` | `double` (`float` in `_f32`) | none | the point where you want the value. | It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed. |
| `value` | `double *` (`float` in `_f32`) | none | the output value. One item. | Not null. |
| `derivative` | `double *` (`float` in `_f32`) | none | the output slope. One item. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. A pair: the value and the slope, both of the same type as `x`. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `n` is above `MAX_ORDER` (1,048,576). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double value, derivative;
if (rm_orthopoly_hermite_h_with_derivative(3, 0.5, &value, &derivative, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("value = %.15g, derivative = %.15g\n", value, derivative);
```

Printed result:

```text
value = -5, derivative = -6
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_h_all`

- **In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `int32_t rm_orthopoly_hermite_h_all(double x, double *out, size_t len, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_hermite_h_all_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | the point where you want the values. | It is a number with no unit. It must be finite (not NaN and not infinite). |
| `out` | `double *` (`float` in `_f32`) | none | the list (slice) that receives the values. | The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577. |
| `len` | `size_t` | none | the number of items in the output list. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `out` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double out[4];
size_t i;
if (rm_orthopoly_hermite_h_all(0.5, out, 4, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 4; ++i) {
    printf("order %u: %.15g\n", (unsigned)i, out[i]);
}
```

Printed result:

```text
order 0: 1
order 1: 1
order 2: -1
order 3: -5
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_he`

- **In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

- **Call:** `int32_t rm_orthopoly_hermite_he(size_t n, double x, double *out, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_hermite_he_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the order of the polynomial. | It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576). |
| `x` | `double` (`float` in `_f32`) | none | the point where you want the value. | It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed. |
| `out` | `double *` (`float` in `_f32`) | none | the output value. One item. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. The value, as a number of the same type as `x` (`f32` or `f64`). On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `n` is above `MAX_ORDER` (1,048,576). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double out;
if (rm_orthopoly_hermite_he(3, 0.5, &out, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
```

Printed result:

```text
-1.375
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_he_with_derivative`

- **In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `int32_t rm_orthopoly_hermite_he_with_derivative(size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_hermite_he_with_derivative_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the order of the polynomial. | It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576). |
| `x` | `double` (`float` in `_f32`) | none | the point where you want the value. | It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed. |
| `value` | `double *` (`float` in `_f32`) | none | the output value. One item. | Not null. |
| `derivative` | `double *` (`float` in `_f32`) | none | the output slope. One item. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. A pair: the value and the slope, both of the same type as `x`. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `n` is above `MAX_ORDER` (1,048,576). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double value, derivative;
if (rm_orthopoly_hermite_he_with_derivative(3, 0.5, &value, &derivative, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("value = %.15g, derivative = %.15g\n", value, derivative);
```

Printed result:

```text
value = -1.375, derivative = -2.25
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_he_all`

- **In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `int32_t rm_orthopoly_hermite_he_all(double x, double *out, size_t len, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_hermite_he_all_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | the point where you want the values. | It is a number with no unit. It must be finite (not NaN and not infinite). |
| `out` | `double *` (`float` in `_f32`) | none | the list (slice) that receives the values. | The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577. |
| `len` | `size_t` | none | the number of items in the output list. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `out` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double out[4];
size_t i;
if (rm_orthopoly_hermite_he_all(0.5, out, 4, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 4; ++i) {
    printf("order %u: %.15g\n", (unsigned)i, out[i]);
}
```

Printed result:

```text
order 0: 1
order 1: 0.5
order 2: -0.75
order 3: -1.375
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerre_l`

- **In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

- **Call:** `int32_t rm_orthopoly_laguerre_l(size_t n, double x, double *out, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_laguerre_l_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the order of the polynomial. | It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576). |
| `x` | `double` (`float` in `_f32`) | none | the point where you want the value. | It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family. |
| `out` | `double *` (`float` in `_f32`) | none | the output value. One item. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. The value, as a number of the same type as `x` (`f32` or `f64`). On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `n` is above `MAX_ORDER` (1,048,576). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double out;
if (rm_orthopoly_laguerre_l(3, 0.5, &out, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
```

Printed result:

```text
-0.145833333333333
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerre_l_with_derivative`

- **In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `int32_t rm_orthopoly_laguerre_l_with_derivative(size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_laguerre_l_with_derivative_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the order of the polynomial. | It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576). |
| `x` | `double` (`float` in `_f32`) | none | the point where you want the value. | It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family. |
| `value` | `double *` (`float` in `_f32`) | none | the output value. One item. | Not null. |
| `derivative` | `double *` (`float` in `_f32`) | none | the output slope. One item. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. A pair: the value and the slope, both of the same type as `x`. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `n` is above `MAX_ORDER` (1,048,576). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double value, derivative;
if (rm_orthopoly_laguerre_l_with_derivative(3, 0.5, &value, &derivative, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("value = %.15g, derivative = %.15g\n", value, derivative);
```

Printed result:

```text
value = -0.145833333333333, derivative = -1.625
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerre_l_all`

- **In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `int32_t rm_orthopoly_laguerre_l_all(double x, double *out, size_t len, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_laguerre_l_all_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | the point where you want the values. | It is a number with no unit. It must be finite (not NaN and not infinite). |
| `out` | `double *` (`float` in `_f32`) | none | the list (slice) that receives the values. | The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577. |
| `len` | `size_t` | none | the number of items in the output list. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `out` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double out[4];
size_t i;
if (rm_orthopoly_laguerre_l_all(0.5, out, 4, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 4; ++i) {
    printf("order %u: %.15g\n", (unsigned)i, out[i]);
}
```

Printed result:

```text
order 0: 1
order 1: 0.5
order 2: 0.125
order 3: -0.145833333333333
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gen_laguerre_l`

- **In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

- **Call:** `int32_t rm_orthopoly_gen_laguerre_l(size_t n, double alpha, double x, double *out, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_gen_laguerre_l_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the order of the polynomial. | It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576). |
| `alpha` | `double` (`float` in `_f32`) | none | the shape parameter. | It is a number with no unit. It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial. |
| `x` | `double` (`float` in `_f32`) | none | the point where you want the value. | It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family. |
| `out` | `double *` (`float` in `_f32`) | none | the output value. One item. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. The value, as a number of the same type as `x` (`f32` or `f64`). On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `n` is above `MAX_ORDER` (1,048,576). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `alpha` is NaN, infinite or outside its allowed range. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double out;
if (rm_orthopoly_gen_laguerre_l(3, 1.5, 0.5, &out, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
```

Printed result:

```text
3.16666666666667
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gen_laguerre_l_with_derivative`

- **In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `int32_t rm_orthopoly_gen_laguerre_l_with_derivative(size_t n, double alpha, double x, double *value, double *derivative, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_gen_laguerre_l_with_derivative_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the order of the polynomial. | It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576). |
| `alpha` | `double` (`float` in `_f32`) | none | the shape parameter. | It is a number with no unit. It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial. |
| `x` | `double` (`float` in `_f32`) | none | the point where you want the value. | It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family. |
| `value` | `double *` (`float` in `_f32`) | none | the output value. One item. | Not null. |
| `derivative` | `double *` (`float` in `_f32`) | none | the output slope. One item. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. A pair: the value and the slope, both of the same type as `x`. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `n` is above `MAX_ORDER` (1,048,576). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `alpha` is NaN, infinite or outside its allowed range. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double value, derivative;
if (rm_orthopoly_gen_laguerre_l_with_derivative(3, 1.5, 0.5, &value, &derivative, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("value = %.15g, derivative = %.15g\n", value, derivative);
```

Printed result:

```text
value = 3.16666666666667, derivative = -5.75
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gen_laguerre_l_all`

- **In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `int32_t rm_orthopoly_gen_laguerre_l_all(double alpha, double x, double *out, size_t len, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_gen_laguerre_l_all_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `double` (`float` in `_f32`) | none | the shape parameter. | It is a number with no unit. It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial. |
| `x` | `double` (`float` in `_f32`) | none | the point where you want the values. | It is a number with no unit. It must be finite (not NaN and not infinite). |
| `out` | `double *` (`float` in `_f32`) | none | the list (slice) that receives the values. | The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577. |
| `len` | `size_t` | none | the number of items in the output list. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `out` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `alpha` is NaN, infinite or outside its allowed range. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double out[4];
size_t i;
if (rm_orthopoly_gen_laguerre_l_all(1.5, 0.5, out, 4, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 4; ++i) {
    printf("order %u: %.15g\n", (unsigned)i, out[i]);
}
```

Printed result:

```text
order 0: 1
order 1: 2
order 2: 2.75
order 3: 3.16666666666667
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauer_c`

- **In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

- **Call:** `int32_t rm_orthopoly_gegenbauer_c(size_t n, double lambda, double x, double *out, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_gegenbauer_c_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the order of the polynomial. | It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576). |
| `lambda` | `double` (`float` in `_f32`) | none | the shape parameter. | It is a number with no unit. It must be finite, greater than -1/2 and not 0. |
| `x` | `double` (`float` in `_f32`) | none | the point where you want the value. | It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |
| `out` | `double *` (`float` in `_f32`) | none | the output value. One item. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. The value, as a number of the same type as `x` (`f32` or `f64`). On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `n` is above `MAX_ORDER` (1,048,576). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `lambda` is NaN, infinite or outside its allowed range. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double out;
if (rm_orthopoly_gegenbauer_c(3, 1.5, 0.5, &out, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
```

Printed result:

```text
-1.5625
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauer_c_with_derivative`

- **In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `int32_t rm_orthopoly_gegenbauer_c_with_derivative(size_t n, double lambda, double x, double *value, double *derivative, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_gegenbauer_c_with_derivative_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the order of the polynomial. | It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576). |
| `lambda` | `double` (`float` in `_f32`) | none | the shape parameter. | It is a number with no unit. It must be finite, greater than -1/2 and not 0. |
| `x` | `double` (`float` in `_f32`) | none | the point where you want the value. | It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |
| `value` | `double *` (`float` in `_f32`) | none | the output value. One item. | Not null. |
| `derivative` | `double *` (`float` in `_f32`) | none | the output slope. One item. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. A pair: the value and the slope, both of the same type as `x`. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `n` is above `MAX_ORDER` (1,048,576). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `lambda` is NaN, infinite or outside its allowed range. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double value, derivative;
if (rm_orthopoly_gegenbauer_c_with_derivative(3, 1.5, 0.5, &value, &derivative, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("value = %.15g, derivative = %.15g\n", value, derivative);
```

Printed result:

```text
value = -1.5625, derivative = 5.625
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauer_c_all`

- **In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `int32_t rm_orthopoly_gegenbauer_c_all(double lambda, double x, double *out, size_t len, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_gegenbauer_c_all_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | `double` (`float` in `_f32`) | none | the shape parameter. | It is a number with no unit. It must be finite, greater than -1/2 and not 0. |
| `x` | `double` (`float` in `_f32`) | none | the point where you want the values. | It is a number with no unit. It must be finite (not NaN and not infinite). |
| `out` | `double *` (`float` in `_f32`) | none | the list (slice) that receives the values. | The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577. |
| `len` | `size_t` | none | the number of items in the output list. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `out` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `lambda` is NaN, infinite or outside its allowed range. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double out[4];
size_t i;
if (rm_orthopoly_gegenbauer_c_all(1.5, 0.5, out, 4, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 4; ++i) {
    printf("order %u: %.15g\n", (unsigned)i, out[i]);
}
```

Printed result:

```text
order 0: 1
order 1: 1.5
order 2: 0.375
order 3: -1.5625
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobi_p`

- **In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

- **Call:** `int32_t rm_orthopoly_jacobi_p(size_t n, double alpha, double beta, double x, double *out, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_jacobi_p_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the order of the polynomial. | It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576). |
| `alpha` | `double` (`float` in `_f32`) | none | the first shape parameter. | It is a number with no unit. It must be finite and greater than -1. |
| `beta` | `double` (`float` in `_f32`) | none | the second shape parameter. | It is a number with no unit. It must be finite and greater than -1. |
| `x` | `double` (`float` in `_f32`) | none | the point where you want the value. | It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |
| `out` | `double *` (`float` in `_f32`) | none | the output value. One item. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. The value, as a number of the same type as `x` (`f32` or `f64`). On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `n` is above `MAX_ORDER` (1,048,576). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `alpha` is NaN, infinite or outside its allowed range. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `beta` is NaN, infinite or outside its allowed range. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double out;
if (rm_orthopoly_jacobi_p(3, 0.5, 1.5, 0.5, &out, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
```

Printed result:

```text
-0.65625
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobi_p_with_derivative`

- **In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `int32_t rm_orthopoly_jacobi_p_with_derivative(size_t n, double alpha, double beta, double x, double *value, double *derivative, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_jacobi_p_with_derivative_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the order of the polynomial. | It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576). |
| `alpha` | `double` (`float` in `_f32`) | none | the first shape parameter. | It is a number with no unit. It must be finite and greater than -1. |
| `beta` | `double` (`float` in `_f32`) | none | the second shape parameter. | It is a number with no unit. It must be finite and greater than -1. |
| `x` | `double` (`float` in `_f32`) | none | the point where you want the value. | It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |
| `value` | `double *` (`float` in `_f32`) | none | the output value. One item. | Not null. |
| `derivative` | `double *` (`float` in `_f32`) | none | the output slope. One item. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. A pair: the value and the slope, both of the same type as `x`. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `n` is above `MAX_ORDER` (1,048,576). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `alpha` is NaN, infinite or outside its allowed range. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `beta` is NaN, infinite or outside its allowed range. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double value, derivative;
if (rm_orthopoly_jacobi_p_with_derivative(3, 0.5, 1.5, 0.5, &value, &derivative, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("value = %.15g, derivative = %.15g\n", value, derivative);
```

Printed result:

```text
value = -0.65625, derivative = 2.22044604925031e-16
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobi_p_all`

- **In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `int32_t rm_orthopoly_jacobi_p_all(double alpha, double beta, double x, double *out, size_t len, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_jacobi_p_all_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `double` (`float` in `_f32`) | none | the first shape parameter. | It is a number with no unit. It must be finite and greater than -1. |
| `beta` | `double` (`float` in `_f32`) | none | the second shape parameter. | It is a number with no unit. It must be finite and greater than -1. |
| `x` | `double` (`float` in `_f32`) | none | the point where you want the values. | It is a number with no unit. It must be finite (not NaN and not infinite). |
| `out` | `double *` (`float` in `_f32`) | none | the list (slice) that receives the values. | The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577. |
| `len` | `size_t` | none | the number of items in the output list. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `out` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`). Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `alpha` is NaN, infinite or outside its allowed range. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `beta` is NaN, infinite or outside its allowed range. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double out[4];
size_t i;
if (rm_orthopoly_jacobi_p_all(0.5, 1.5, 0.5, out, 4, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 4; ++i) {
    printf("order %u: %.15g\n", (unsigned)i, out[i]);
}
```

Printed result:

```text
order 0: 1
order 1: 0.5
order 2: -0.3125
order 3: -0.65625
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `recurrence_coefficients`

- **In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

- **Call:** `int32_t rm_orthopoly_recurrence_coefficients(int32_t family, double a, double b, size_t k, double *alpha, double *beta, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_recurrence_coefficients_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | `int32_t` | none | the family, as a `Family` value (for example `Family::Legendre` or `Family::Jacobi { alpha, beta }`). | Its shape parameters have no unit. Laguerre and Jacobi need `alpha` and Jacobi needs `beta`, each finite and greater than -1. Gegenbauer needs `lambda`, finite, greater than -1/2 and not 0. |
| `a` | `double` (`float` in `_f32`) | none | the first shape parameter of the family (`alpha` or `lambda`). | Not used by families without a shape parameter; then use 0. |
| `b` | `double` (`float` in `_f32`) | none | the second shape parameter of the family (`beta`). | Used by Jacobi only; otherwise use 0. |
| `k` | `size_t` | none | the step. | It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576). |
| `alpha` | `double *` (`float` in `_f32`) | none | a list of numbers that the caller makes. | Length as in the table of arrays in the technical notes. |
| `beta` | `double *` (`float` in `_f32`) | none | a list of numbers that the caller makes. | Length as in the table of arrays in the technical notes. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. A pair `(alpha, beta)` of numbers of the same type as the shape parameters of `family`. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `k` is above `MAX_ORDER`. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): A shape parameter of `family` is NaN, infinite or outside its allowed range. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double alpha, beta;
if (rm_orthopoly_recurrence_coefficients(RM_ORTHOPOLY_FAMILY_LAGUERRE, 0.5, 0.0, 2, &alpha, &beta, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("alpha = %.15g, beta = %.15g\n", alpha, beta);
```

Printed result:

```text
alpha = 5.5, beta = 5
```

- **Method:** It uses closed formulas for each family.

### `recurrence_table`

- **In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

- **Call:** `int32_t rm_orthopoly_recurrence_table(int32_t family, double a, double b, double *alpha, double *beta, size_t len, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_recurrence_table_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | `int32_t` | none | the family, as a `Family` value (for example `Family::Legendre` or `Family::Jacobi { alpha, beta }`). | Its shape parameters have no unit. Laguerre and Jacobi need `alpha` and Jacobi needs `beta`, each finite and greater than -1. Gegenbauer needs `lambda`, finite, greater than -1/2 and not 0. |
| `a` | `double` (`float` in `_f32`) | none | the first shape parameter of the family (`alpha` or `lambda`). | Not used by families without a shape parameter; then use 0. |
| `b` | `double` (`float` in `_f32`) | none | the second shape parameter of the family (`beta`). | Used by Jacobi only; otherwise use 0. |
| `alpha` | `double *` (`float` in `_f32`) | none | the list that receives the first number of each pair. | It must have 1 or more entries, and at most 1,048,577. |
| `beta` | `double *` (`float` in `_f32`) | none | the list that receives the second number of each pair. | It must have the same length as `alpha`. |
| `len` | `size_t` | none | the number of items in the output list. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `alpha[k]` and `beta[k]` hold the pair for step `k`. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `alpha` is empty. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `alpha` has more than 1,048,577 entries. Correct the input.
  - Status 3 (`RM_ORTHOPOLY_LENGTH_MISMATCH`): `beta` and `alpha` have different lengths. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): A shape parameter of `family` is NaN, infinite or outside its allowed range. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double alpha[3], beta[3];
size_t i;
if (rm_orthopoly_recurrence_table(RM_ORTHOPOLY_FAMILY_JACOBI, 0.5, 1.5, alpha, beta, 3, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 3; ++i) {
    printf("alpha = %.15g, beta = %.15g\n", alpha[i], beta[i]);
}
```

Printed result:

```text
alpha = 0.25, beta = 1.5707963267949
alpha = 0.0833333333333333, beta = 0.1875
alpha = 0.0416666666666667, beta = 0.222222222222222
```

- **Method:** It uses closed formulas for each family.

### `gauss_legendre`

- **In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

- **Call:** `int32_t rm_orthopoly_gauss_legendre(double *nodes, double *weights, size_t n, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_gauss_legendre_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `double *` (`float` in `_f32`) | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. |
| `weights` | `double *` (`float` in `_f32`) | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `n` | `size_t` | none | the number of nodes or items. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `nodes` and `weights` hold the rule. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `nodes` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `nodes` has more than 1,048,576 entries. Correct the input.
  - Status 3 (`RM_ORTHOPOLY_LENGTH_MISMATCH`): `weights` has a different length than `nodes`. Correct the input.
  - Status 5 (`RM_ORTHOPOLY_NO_CONVERGENCE`): The method does not converge. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double nodes[3], weights[3];
size_t i;
if (rm_orthopoly_gauss_legendre(nodes, weights, 3, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 3; ++i) {
    printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
}
```

Printed result:

```text
node = -0.774596669241483, weight = 0.555555555555555
node = 0, weight = 0.888888888888889
node = 0.774596669241483, weight = 0.555555555555555
```

- **Method:** It refines each node with Newton steps on the Legendre polynomial.

### `gauss_chebyshev_t`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

- **Call:** `int32_t rm_orthopoly_gauss_chebyshev_t(double *nodes, double *weights, size_t n, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_gauss_chebyshev_t_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `double *` (`float` in `_f32`) | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. |
| `weights` | `double *` (`float` in `_f32`) | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `n` | `size_t` | none | the number of nodes or items. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `nodes` and `weights` hold the rule. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `nodes` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `nodes` has more than 1,048,576 entries. Correct the input.
  - Status 3 (`RM_ORTHOPOLY_LENGTH_MISMATCH`): `weights` has a different length than `nodes`. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double nodes[3], weights[3];
size_t i;
if (rm_orthopoly_gauss_chebyshev_t(nodes, weights, 3, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 3; ++i) {
    printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
}
```

Printed result:

```text
node = -0.866025403784439, weight = 1.0471975511966
node = 0, weight = 1.0471975511966
node = 0.866025403784439, weight = 1.0471975511966
```

- **Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### `gauss_chebyshev_u`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

- **Call:** `int32_t rm_orthopoly_gauss_chebyshev_u(double *nodes, double *weights, size_t n, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_gauss_chebyshev_u_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `double *` (`float` in `_f32`) | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. |
| `weights` | `double *` (`float` in `_f32`) | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `n` | `size_t` | none | the number of nodes or items. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `nodes` and `weights` hold the rule. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `nodes` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `nodes` has more than 1,048,576 entries. Correct the input.
  - Status 3 (`RM_ORTHOPOLY_LENGTH_MISMATCH`): `weights` has a different length than `nodes`. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double nodes[3], weights[3];
size_t i;
if (rm_orthopoly_gauss_chebyshev_u(nodes, weights, 3, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 3; ++i) {
    printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
}
```

Printed result:

```text
node = -0.707106781186548, weight = 0.392699081698724
node = 0, weight = 0.785398163397448
node = 0.707106781186548, weight = 0.392699081698724
```

- **Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### `gauss_lobatto_legendre`

- **In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

- **Call:** `int32_t rm_orthopoly_gauss_lobatto_legendre(double *nodes, double *weights, size_t n, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_gauss_lobatto_legendre_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `double *` (`float` in `_f32`) | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. It needs at least 2 nodes. |
| `weights` | `double *` (`float` in `_f32`) | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `n` | `size_t` | none | the number of nodes or items. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `nodes` and `weights` hold the rule. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `nodes` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `nodes` has more than 1,048,576 entries. Correct the input.
  - Status 3 (`RM_ORTHOPOLY_LENGTH_MISMATCH`): `weights` has a different length than `nodes`. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `nodes` has exactly 1 entry. Correct the input.
  - Status 5 (`RM_ORTHOPOLY_NO_CONVERGENCE`): The Newton steps do not converge in 64 steps. Then the outputs may be partly written. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double nodes[3], weights[3];
size_t i;
if (rm_orthopoly_gauss_lobatto_legendre(nodes, weights, 3, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 3; ++i) {
    printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
}
```

Printed result:

```text
node = -1, weight = 0.333333333333333
node = -0, weight = 1.33333333333333
node = 1, weight = 0.333333333333333
```

- **Method:** It finds the inner nodes with Newton steps on the slope of a Legendre polynomial.

### `gauss_radau_legendre`

- **In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

- **Call:** `int32_t rm_orthopoly_gauss_radau_legendre(double *nodes, double *weights, size_t n, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_gauss_radau_legendre_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `double *` (`float` in `_f32`) | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. One node is allowed. |
| `weights` | `double *` (`float` in `_f32`) | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `n` | `size_t` | none | the number of nodes or items. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `nodes` and `weights` hold the rule. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `nodes` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `nodes` has more than 1,048,576 entries. Correct the input.
  - Status 3 (`RM_ORTHOPOLY_LENGTH_MISMATCH`): `weights` has a different length than `nodes`. Correct the input.
  - Status 5 (`RM_ORTHOPOLY_NO_CONVERGENCE`): The Newton steps do not converge in 64 steps. Then the outputs may be partly written. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double nodes[3], weights[3];
size_t i;
if (rm_orthopoly_gauss_radau_legendre(nodes, weights, 3, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 3; ++i) {
    printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
}
```

Printed result:

```text
node = -1, weight = 0.222222222222222
node = -0.289897948556636, weight = 1.02497165237684
node = 0.689897948556636, weight = 0.752806125400936
```

- **Method:** It finds the other nodes with Newton steps on a mix of two Legendre polynomials.

### `gauss_hermite`

- **In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

- **Call:** `int32_t rm_orthopoly_gauss_hermite(double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_gauss_hermite_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `double *` (`float` in `_f32`) | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. |
| `weights` | `double *` (`float` in `_f32`) | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `work` | `double *` (`float` in `_f32`) | none | scratch list that the caller makes. | Length `n`. The contents on return are not defined. |
| `n` | `size_t` | none | the number of nodes or items. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `nodes` and `weights` hold the rule. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `nodes` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `nodes` has more than 1,048,576 entries. Correct the input.
  - Status 3 (`RM_ORTHOPOLY_LENGTH_MISMATCH`): `weights` or `work` has a different length than `nodes`. Correct the input.
  - Status 5 (`RM_ORTHOPOLY_NO_CONVERGENCE`): The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double nodes[3], weights[3], work[3];
size_t i;
if (rm_orthopoly_gauss_hermite(nodes, weights, work, 3, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 3; ++i) {
    printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
}
```

Printed result:

```text
node = -1.22474487139159, weight = 0.295408975150919
node = 0, weight = 1.18163590060368
node = 1.22474487139159, weight = 0.295408975150919
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_hermite_e`

- **In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

- **Call:** `int32_t rm_orthopoly_gauss_hermite_e(double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_gauss_hermite_e_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `double *` (`float` in `_f32`) | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. |
| `weights` | `double *` (`float` in `_f32`) | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `work` | `double *` (`float` in `_f32`) | none | scratch list that the caller makes. | Length `n`. The contents on return are not defined. |
| `n` | `size_t` | none | the number of nodes or items. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `nodes` and `weights` hold the rule. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `nodes` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `nodes` has more than 1,048,576 entries. Correct the input.
  - Status 3 (`RM_ORTHOPOLY_LENGTH_MISMATCH`): `weights` or `work` has a different length than `nodes`. Correct the input.
  - Status 5 (`RM_ORTHOPOLY_NO_CONVERGENCE`): The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double nodes[3], weights[3], work[3];
size_t i;
if (rm_orthopoly_gauss_hermite_e(nodes, weights, work, 3, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 3; ++i) {
    printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
}
```

Printed result:

```text
node = -1.73205080756888, weight = 0.417771379105167
node = 0, weight = 1.67108551642067
node = 1.73205080756888, weight = 0.417771379105167
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_laguerre`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

- **Call:** `int32_t rm_orthopoly_gauss_laguerre(double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_gauss_laguerre_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `double *` (`float` in `_f32`) | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. |
| `weights` | `double *` (`float` in `_f32`) | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `work` | `double *` (`float` in `_f32`) | none | scratch list that the caller makes. | Length `n`. The contents on return are not defined. |
| `n` | `size_t` | none | the number of nodes or items. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `nodes` and `weights` hold the rule. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `nodes` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `nodes` has more than 1,048,576 entries. Correct the input.
  - Status 3 (`RM_ORTHOPOLY_LENGTH_MISMATCH`): `weights` or `work` has a different length than `nodes`. Correct the input.
  - Status 5 (`RM_ORTHOPOLY_NO_CONVERGENCE`): The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double nodes[3], weights[3], work[3];
size_t i;
if (rm_orthopoly_gauss_laguerre(nodes, weights, work, 3, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 3; ++i) {
    printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
}
```

Printed result:

```text
node = 0.415774556783479, weight = 0.711093009929173
node = 2.29428036027904, weight = 0.278517733569241
node = 6.28994508293748, weight = 0.0103892565015861
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_gen_laguerre`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

- **Call:** `int32_t rm_orthopoly_gauss_gen_laguerre(double alpha, double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_gauss_gen_laguerre_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `double` (`float` in `_f32`) | none | the shape parameter. | It is a number with no unit. It must be finite and greater than -1. |
| `nodes` | `double *` (`float` in `_f32`) | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. |
| `weights` | `double *` (`float` in `_f32`) | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `work` | `double *` (`float` in `_f32`) | none | scratch list that the caller makes. | Length `n`. The contents on return are not defined. |
| `n` | `size_t` | none | the number of nodes or items. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `nodes` and `weights` hold the rule. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `nodes` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `nodes` has more than 1,048,576 entries. Correct the input.
  - Status 3 (`RM_ORTHOPOLY_LENGTH_MISMATCH`): `weights` or `work` has a different length than `nodes`. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `alpha` is NaN, infinite or outside its allowed range. Correct the input.
  - Status 5 (`RM_ORTHOPOLY_NO_CONVERGENCE`): The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double nodes[3], weights[3], work[3];
size_t i;
if (rm_orthopoly_gauss_gen_laguerre(1.5, nodes, weights, work, 3, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 3; ++i) {
    printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
}
```

Printed result:

```text
node = 1.22040231755888, weight = 0.730637894350016
node = 3.80888072146707, weight = 0.566249100686606
node = 8.47071696097405, weight = 0.0324533931425152
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_gegenbauer`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

- **Call:** `int32_t rm_orthopoly_gauss_gegenbauer(double lambda, double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_gauss_gegenbauer_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lambda` | `double` (`float` in `_f32`) | none | the shape parameter. | It is a number with no unit. It must be finite, greater than -1/2 and not 0. |
| `nodes` | `double *` (`float` in `_f32`) | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. |
| `weights` | `double *` (`float` in `_f32`) | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `work` | `double *` (`float` in `_f32`) | none | scratch list that the caller makes. | Length `n`. The contents on return are not defined. |
| `n` | `size_t` | none | the number of nodes or items. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `nodes` and `weights` hold the rule. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `nodes` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `nodes` has more than 1,048,576 entries. Correct the input.
  - Status 3 (`RM_ORTHOPOLY_LENGTH_MISMATCH`): `weights` or `work` has a different length than `nodes`. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `lambda` is NaN, infinite or outside its allowed range. Correct the input.
  - Status 5 (`RM_ORTHOPOLY_NO_CONVERGENCE`): The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double nodes[3], weights[3], work[3];
size_t i;
if (rm_orthopoly_gauss_gegenbauer(1.5, nodes, weights, work, 3, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 3; ++i) {
    printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
}
```

Printed result:

```text
node = -0.654653670707977, weight = 0.311111111111111
node = 0, weight = 0.711111111111111
node = 0.654653670707977, weight = 0.311111111111111
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_jacobi`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

- **Call:** `int32_t rm_orthopoly_gauss_jacobi(double alpha, double beta, double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_gauss_jacobi_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `double` (`float` in `_f32`) | none | the first shape parameter. | It is a number with no unit. It must be finite and greater than -1. |
| `beta` | `double` (`float` in `_f32`) | none | the second shape parameter. | It is a number with no unit. It must be finite and greater than -1. |
| `nodes` | `double *` (`float` in `_f32`) | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. |
| `weights` | `double *` (`float` in `_f32`) | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `work` | `double *` (`float` in `_f32`) | none | scratch list that the caller makes. | Length `n`. The contents on return are not defined. |
| `n` | `size_t` | none | the number of nodes or items. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `nodes` and `weights` hold the rule. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `nodes` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `nodes` has more than 1,048,576 entries. Correct the input.
  - Status 3 (`RM_ORTHOPOLY_LENGTH_MISMATCH`): `weights` or `work` has a different length than `nodes`. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `alpha` or `beta` is NaN, infinite or outside its allowed range. Correct the input.
  - Status 5 (`RM_ORTHOPOLY_NO_CONVERGENCE`): The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
double nodes[3], weights[3], work[3];
size_t i;
if (rm_orthopoly_gauss_jacobi(0.5, 1.5, nodes, weights, work, 3, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 3; ++i) {
    printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
}
```

Printed result:

```text
node = -0.537986204352048, weight = 0.241593923125581
node = 0.15282886386478, weight = 0.803073960008211
node = 0.760157340487268, weight = 0.526128443661105
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_from_recurrence`

- **In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

- **Call:** `int32_t rm_orthopoly_gauss_from_recurrence(const double *alpha, const double *beta, double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_gauss_from_recurrence_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `const double *` (`float` in `_f32`) | none | the first number of each recurrence pair. | It has the unit of your variable. Each entry must be finite. |
| `beta` | `const double *` (`float` in `_f32`) | none | the second number of each recurrence pair. | Entry 0 is the total mass; it sets the unit of the weights. Each entry must be finite and greater than 0. Give the monic form, not the orthonormal form. |
| `nodes` | `double *` (`float` in `_f32`) | none | a list of numbers that the caller makes. | Length as in the table of arrays in the technical notes. |
| `weights` | `double *` (`float` in `_f32`) | none | a list of numbers that the caller makes. | Length as in the table of arrays in the technical notes. |
| `work` | `double *` (`float` in `_f32`) | none | scratch list that the caller makes. | Length `n`. The contents on return are not defined. |
| `n` | `size_t` | none | the number of nodes or items. | At least 1. At most 1,048,576. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `nodes` and `weights` hold the rule. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `alpha` (the first list) is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): The length is above 1,048,576. Correct the input.
  - Status 3 (`RM_ORTHOPOLY_LENGTH_MISMATCH`): The five lists have different lengths. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): An entry of `alpha` is NaN or infinite, or an entry of `beta` is NaN, infinite or not above 0. Correct the input.
  - Status 3 (`RM_ORTHOPOLY_LENGTH_MISMATCH`): The method uses more than 30 times the length of QL sweeps, a value overflows, or a node or weight cannot be stored. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
const double alpha[3] = {0.0, 0.0, 0.0};
const double beta[3] = {2.0, 1.0 / 3.0, 4.0 / 15.0};
double nodes[3], weights[3], work[3];
size_t i;
if (rm_orthopoly_gauss_from_recurrence(alpha, beta, nodes, weights, work, 3, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 3; ++i) {
    printf("node = %.15g, weight = %.15g\n", nodes[i], weights[i]);
}
```

Printed result:

```text
node = -0.774596669241483, weight = 0.555555555555556
node = 0, weight = 0.888888888888889
node = 0.774596669241483, weight = 0.555555555555556
```

- **Method:** It finds the nodes as the eigenvalues of a small matrix that the coefficients make (Golub–Welsch method).

### `chebyshev_series`

- **In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

- **Call:** `int32_t rm_orthopoly_chebyshev_series(const double *coeffs, size_t len, double x, double *out, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_chebyshev_series_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `const double *` (`float` in `_f32`) | none | the factor of each polynomial; entry `k` goes with order `k`. | They have the unit of the curve. It must have 1 or more entries. Each entry must be finite. |
| `len` | `size_t` | none | the number of items in the output list. | At least 1. At most 1,048,576. |
| `x` | `double` (`float` in `_f32`) | none | the point. | It has no unit. It must be finite. The accuracy limits hold for `x` from -1 to 1. |
| `out` | `double *` (`float` in `_f32`) | none | the output value. One item. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. The value of the sum, as a number of the same type as `x`. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `coeffs` is empty. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `coeffs` has more than 1,048,577 entries. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): An entry of `coeffs` is NaN or infinite. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
const double coeffs[3] = {1.0, 2.0, 3.0};
double out;
if (rm_orthopoly_chebyshev_series(coeffs, 3, 0.5, &out, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
```

Printed result:

```text
0.5
```

- **Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### `legendre_series`

- **In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

- **Call:** `int32_t rm_orthopoly_legendre_series(const double *coeffs, size_t len, double x, double *out, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_legendre_series_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `const double *` (`float` in `_f32`) | none | the factor of each polynomial; entry `k` goes with order `k`. | They have the unit of the curve. It must have 1 or more entries. Each entry must be finite. |
| `len` | `size_t` | none | the number of items in the output list. | At least 1. At most 1,048,576. |
| `x` | `double` (`float` in `_f32`) | none | the point. | It has no unit. It must be finite. The accuracy limits hold for `x` from -1 to 1. |
| `out` | `double *` (`float` in `_f32`) | none | the output value. One item. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. The value of the sum, as a number of the same type as `x`. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `coeffs` is empty. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `coeffs` has more than 1,048,577 entries. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): An entry of `coeffs` is NaN or infinite. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): `x` is NaN or infinite. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
const double coeffs[3] = {1.0, 2.0, 3.0};
double out;
if (rm_orthopoly_legendre_series(coeffs, 3, 0.5, &out, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
```

Printed result:

```text
1.625
```

- **Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### `stieltjes`

- **In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

- **Call:** `int32_t rm_orthopoly_stieltjes(const double *nodes, const double *weights, size_t n, double *alpha, double *beta, size_t m, double *work, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_stieltjes_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `const double *` (`float` in `_f32`) | none | the points, `N` of them, in the unit of your variable. | Each must be finite. `N` is from 1 to 1,048,576. |
| `weights` | `const double *` (`float` in `_f32`) | none | the mass of each point, `N` of them. | Each must be finite and greater than 0. |
| `n` | `size_t` | none | the number of nodes or items. | At least 1. At most 1,048,576. |
| `alpha` | `double *` (`float` in `_f32`) | none | a list of numbers that the caller makes. | Length as in the table of arrays in the technical notes. |
| `beta` | `double *` (`float` in `_f32`) | none | a list of numbers that the caller makes. | Length as in the table of arrays in the technical notes. |
| `m` | `size_t` | none | the number of coefficients to compute. | 1 to `n`. |
| `work` | `double *` (`float` in `_f32`) | none | scratch list that the caller makes. | Length `2*n`. The contents on return are not defined. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `alpha` and `beta` hold the coefficients. `beta[0]` is the total mass. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `nodes` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `nodes` has more than 1,048,576 entries. Correct the input.
  - Status 3 (`RM_ORTHOPOLY_LENGTH_MISMATCH`): `weights`, `alpha`, `beta` or `work` has a wrong length. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): A node is NaN or infinite, or a weight is NaN, infinite or not above 0. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): A residual norm is not above 0 or is not finite. This happens when there are too few different points. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
const double nodes[3] = {-1.0, 0.0, 1.0};
const double weights[3] = {0.25, 0.5, 0.25};
double alpha[2], beta[2], work[6];
size_t i;
if (rm_orthopoly_stieltjes(nodes, weights, 3, alpha, beta, 2, work, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 2; ++i) {
    printf("alpha = %.15g, beta = %.15g\n", alpha[i], beta[i]);
}
```

Printed result:

```text
alpha = 0, beta = 1
alpha = 0, beta = 0.5
```

- **Method:** It builds each polynomial from the two before it and measures its size with the weights (the discrete Stieltjes procedure).

### `lanczos`

- **In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

- **Call:** `int32_t rm_orthopoly_lanczos(const double *nodes, const double *weights, size_t n, double *alpha, double *beta, size_t m, double *work, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_lanczos_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nodes` | `const double *` (`float` in `_f32`) | none | the points, `N` of them, in the unit of your variable. | Each must be finite. `N` is from 1 to 1,048,576. |
| `weights` | `const double *` (`float` in `_f32`) | none | the mass of each point, `N` of them. | Each must be finite and greater than 0. |
| `n` | `size_t` | none | the number of nodes or items. | At least 1. At most 1,048,576. |
| `alpha` | `double *` (`float` in `_f32`) | none | a list of numbers that the caller makes. | Length as in the table of arrays in the technical notes. |
| `beta` | `double *` (`float` in `_f32`) | none | a list of numbers that the caller makes. | Length as in the table of arrays in the technical notes. |
| `m` | `size_t` | none | the number of coefficients to compute. | 1 to `n`. |
| `work` | `double *` (`float` in `_f32`) | none | scratch list that the caller makes. | Length `2*n`. The contents on return are not defined. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. On success, `alpha` and `beta` hold the coefficients. `beta[0]` is the total mass. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 4 (`RM_ORTHOPOLY_EMPTY_SLICE`): `nodes` is empty. Correct the input.
  - Status 2 (`RM_ORTHOPOLY_ORDER_TOO_LARGE`): `nodes` has more than 1,048,576 entries. Correct the input.
  - Status 3 (`RM_ORTHOPOLY_LENGTH_MISMATCH`): `weights`, `alpha`, `beta` or `work` has a wrong length. Correct the input.
  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): A node is NaN or infinite, or a weight is NaN, infinite or not above 0. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
const double nodes[3] = {-1.0, 0.0, 1.0};
const double weights[3] = {0.25, 0.5, 0.25};
double alpha[2], beta[2], work[6];
size_t i;
if (rm_orthopoly_lanczos(nodes, weights, 3, alpha, beta, 2, work, &detail) != RM_ORTHOPOLY_OK) { return 1; }
for (i = 0; i < 2; ++i) {
    printf("alpha = %.15g, beta = %.15g\n", alpha[i], beta[i]);
}
```

Printed result:

```text
alpha = 0, beta = 1
alpha = 2.77555756156289e-17, beta = 0.5
```

- **Method:** It turns the problem into a matrix and reduces it with plane rotations (the Lanczos method).

### `family_check`

- **In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

- **Call:** `int32_t rm_orthopoly_family_check(int32_t family, double a, double b, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_family_check_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | `int32_t` | none | the family code, one of the `RM_ORTHOPOLY_FAMILY_` constants. | 0 to 7. Other codes give status 9. |
| `a` | `double` (`float` in `_f32`) | none | the first shape parameter of the family (`alpha` or `lambda`). | Not used by families without a shape parameter; then use 0. |
| `b` | `double` (`float` in `_f32`) | none | the second shape parameter of the family (`beta`). | Used by Jacobi only; otherwise use 0. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. One item. | May be `NULL`. Then you get the status code only. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. Nothing on success. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - Status 1 (`RM_ORTHOPOLY_INVALID_INPUT`): A shape parameter is NaN, infinite or outside its allowed range. Correct the input.
  - Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Pass a valid pointer.
  - Status 7 (`RM_ORTHOPOLY_PANIC`): the library caught an internal panic. This is a fault of the library. Report it on the issues page.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
rm_orthopoly_error detail;
int32_t status = rm_orthopoly_family_check(RM_ORTHOPOLY_FAMILY_JACOBI, 0.5, 1.5, &detail);
printf("status = %d (%s)\n", (int)status, rm_orthopoly_status_name(status));
```

Printed result:

```text
status = 0 (ok)
```

- **Method:** It compares each parameter with its bound.

### `family_support`

- **In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

- **Call:** `int32_t rm_orthopoly_family_support(int32_t family, double a, double b, double *lo, double *hi);` The `float` form is `rm_orthopoly_family_support_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | `int32_t` | none | the family code, one of the `RM_ORTHOPOLY_FAMILY_` constants. | 0 to 7. Other codes give status 9. |
| `a` | `double` (`float` in `_f32`) | none | the first shape parameter of the family (`alpha` or `lambda`). | Not used by families without a shape parameter; then use 0. |
| `b` | `double` (`float` in `_f32`) | none | the second shape parameter of the family (`beta`). | Used by Jacobi only; otherwise use 0. |
| `lo` | `double *` (`float` in `_f32`) | none | the output low end of the support. One item. | Not null. |
| `hi` | `double *` (`float` in `_f32`) | none | the output high end of the support. One item. | Not null. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. A pair with the low end and the high end of the range. An end can be infinite. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - No status for an input error: this function does not check the parameters.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
double lo, hi;
if (rm_orthopoly_family_support(RM_ORTHOPOLY_FAMILY_LAGUERRE, 0.5, 0.0, &lo, &hi) != RM_ORTHOPOLY_OK) { return 1; }
printf("support = [%g, %g]\n", lo, hi);
```

Printed result:

```text
support = [0, inf]
```

- **Method:** It reads the range from a table of families.

### `family_is_symmetric`

- **In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

- **Call:** `int32_t rm_orthopoly_family_is_symmetric(int32_t family, double a, double b, int32_t *out);` The `float` form is `rm_orthopoly_family_is_symmetric_f32`. It has the same arguments with `float` in place of `double`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | `int32_t` | none | the family code, one of the `RM_ORTHOPOLY_FAMILY_` constants. | 0 to 7. Other codes give status 9. |
| `a` | `double` (`float` in `_f32`) | none | the first shape parameter of the family (`alpha` or `lambda`). | Not used by families without a shape parameter; then use 0. |
| `b` | `double` (`float` in `_f32`) | none | the second shape parameter of the family (`beta`). | Used by Jacobi only; otherwise use 0. |
| `out` | `int32_t *` | none | the output value. One item. | Not null. |

- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success. `true` or `false`. On success the outputs are written. On any other status the scalar outputs do not change and the output lists are not defined.

- **Errors:** The function returns one of these status codes. Read `detail` for the cause.

  - No status for an input error: this function does not check the parameters.

- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.

```c
int32_t out;
if (rm_orthopoly_family_is_symmetric(RM_ORTHOPOLY_FAMILY_HERMITE_H, 0.0, 0.0, &out) != RM_ORTHOPOLY_OK) { return 1; }
printf("symmetric = %d\n", (int)out);
```

Printed result:

```text
symmetric = 1
```

- **Method:** It reads the answer from a table of families.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### `assoc_legendre_p`
- **In plain words:** Gives the associated Legendre function (plain) of degree `l` and order `m` at `x`, the cosine of the colatitude.
- **Call:** `int32_t rm_orthopoly_assoc_legendre_p(size_t l, size_t m, double x, int32_t phase, double *out, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_assoc_legendre_p_f32`. It has the same arguments with `float` in place of `double`.
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | `size_t` | none | the degree. | At most `MAX_ORDER` (1,048,576). |
| `m` | `size_t` | none | the order. | At most `l`. |
| `x` | `double` | none | the cosine of the colatitude. | Finite, from -1 to 1. |
| `phase` | `int32_t` | none | 0 keeps the Condon-Shortley factor (-1)^m, 1 leaves it out. | 0 or 1. |
| `out` | `double *` | none | the output value. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success, and then writes the value. On any other status the scalar outputs do not change.
- **Errors:** Status 2: `l` is above `MAX_ORDER`. Status 1: `m` is above `l`, `x` is outside [-1, 1], or `phase` is not 0 or 1. Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Read `detail` for the cause.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
double out = 0;
if (rm_orthopoly_assoc_legendre_p(2, 0, 0.5, 0, &out, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
```
Printed result:
```text
-0.125
```

### `assoc_legendre_p_with_dtheta`
- **In plain words:** Gives the same value and its derivative with respect to the colatitude `theta`. It is finite at both poles.
- **Call:** `int32_t rm_orthopoly_assoc_legendre_p_with_dtheta(size_t l, size_t m, double theta, int32_t phase, double *value, double *dtheta, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_assoc_legendre_p_with_dtheta_f32`. It has the same arguments with `float` in place of `double`.
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | `size_t` | none | the degree. | At most `MAX_ORDER` (1,048,576). |
| `m` | `size_t` | none | the order. | At most `l`. |
| `theta` | `double` | radians | the colatitude. | Finite, from 0 to pi. |
| `phase` | `int32_t` | none | 0 keeps the Condon-Shortley factor (-1)^m, 1 leaves it out. | 0 or 1. |
| `value` | `double *` | none | the output value. | Not null. |
| `dtheta` | `double *` | none | the derivative in theta. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success, and then writes the value and the derivative. On any other status the scalar outputs do not change.
- **Errors:** Status 2: `l` is above `MAX_ORDER`. Status 1: `m` is above `l`, `theta` is outside [0, pi], or `phase` is invalid. Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Read `detail` for the cause.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
double out = 0, out2 = 0;
if (rm_orthopoly_assoc_legendre_p_with_dtheta(1, 0, 1.0, 0, &out, &out2, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
printf("%.15g\n", out2);
```
Printed result:
```text
0.54030230586814
-0.841470984807897
```

### `assoc_legendre_p_all`
- **In plain words:** Fills a table with every degree up to `lmax` and every order up to the degree. The item for (`l`, `m`) is `out[l*(l+1)/2+m]`.
- **Call:** `int32_t rm_orthopoly_assoc_legendre_p_all(size_t lmax, double x, int32_t phase, double *out, size_t len, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_assoc_legendre_p_all_f32`. It has the same arguments with `float` in place of `double`.
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lmax` | `size_t` | none | the highest degree. | At most `MAX_ORDER`. |
| `x` | `double` | none | the cosine of the colatitude. | Finite, from -1 to 1. |
| `phase` | `int32_t` | none | 0 keeps the Condon-Shortley factor (-1)^m, 1 leaves it out. | 0 or 1. |
| `out` | `double *` | none | the table. | Not null. |
| `len` | `size_t` | none | the length of `out`. | Exactly (lmax+1)(lmax+2)/2. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success, and then writes the table. On any other status the scalar outputs do not change.
- **Errors:** Status 3: `len` has the wrong value. Status 2: `lmax` is too large. Status 1: `x` or `phase` is invalid. Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Read `detail` for the cause.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
double tab[6];
if (rm_orthopoly_assoc_legendre_p_all(2, 0.5, 0, tab, 6, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", tab[5]);
```
Printed result:
```text
2.25
```

### `assoc_legendre_p_orthonormal`
- **In plain words:** Gives the associated Legendre function (orthonormal, so the squared integral over the sphere is 1) of degree `l` and order `m` at `x`, the cosine of the colatitude.
- **Call:** `int32_t rm_orthopoly_assoc_legendre_p_orthonormal(size_t l, size_t m, double x, int32_t phase, double *out, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_assoc_legendre_p_orthonormal_f32`. It has the same arguments with `float` in place of `double`.
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | `size_t` | none | the degree. | At most `MAX_ORDER` (1,048,576). |
| `m` | `size_t` | none | the order. | At most `l`. |
| `x` | `double` | none | the cosine of the colatitude. | Finite, from -1 to 1. |
| `phase` | `int32_t` | none | 0 keeps the Condon-Shortley factor (-1)^m, 1 leaves it out. | 0 or 1. |
| `out` | `double *` | none | the output value. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success, and then writes the value. On any other status the scalar outputs do not change.
- **Errors:** Status 2: `l` is above `MAX_ORDER`. Status 1: `m` is above `l`, `x` is outside [-1, 1], or `phase` is not 0 or 1. Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Read `detail` for the cause.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
double out = 0;
if (rm_orthopoly_assoc_legendre_p_orthonormal(2, 0, 0.5, 0, &out, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
```
Printed result:
```text
-0.07884789131313
```

### `assoc_legendre_p_orthonormal_with_dtheta`
- **In plain words:** Gives the same value and its derivative with respect to the colatitude `theta`. It is finite at both poles.
- **Call:** `int32_t rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta(size_t l, size_t m, double theta, int32_t phase, double *value, double *dtheta, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta_f32`. It has the same arguments with `float` in place of `double`.
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | `size_t` | none | the degree. | At most `MAX_ORDER` (1,048,576). |
| `m` | `size_t` | none | the order. | At most `l`. |
| `theta` | `double` | radians | the colatitude. | Finite, from 0 to pi. |
| `phase` | `int32_t` | none | 0 keeps the Condon-Shortley factor (-1)^m, 1 leaves it out. | 0 or 1. |
| `value` | `double *` | none | the output value. | Not null. |
| `dtheta` | `double *` | none | the derivative in theta. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success, and then writes the value and the derivative. On any other status the scalar outputs do not change.
- **Errors:** Status 2: `l` is above `MAX_ORDER`. Status 1: `m` is above `l`, `theta` is outside [0, pi], or `phase` is invalid. Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Read `detail` for the cause.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
double out = 0, out2 = 0;
if (rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta(1, 0, 1.0, 0, &out, &out2, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
printf("%.15g\n", out2);
```
Printed result:
```text
0.263993063834113
-0.411144836870562
```

### `assoc_legendre_p_orthonormal_all`
- **In plain words:** Fills a table with every degree up to `lmax` and every order up to the degree. The item for (`l`, `m`) is `out[l*(l+1)/2+m]`.
- **Call:** `int32_t rm_orthopoly_assoc_legendre_p_orthonormal_all(size_t lmax, double x, int32_t phase, double *out, size_t len, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_assoc_legendre_p_orthonormal_all_f32`. It has the same arguments with `float` in place of `double`.
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lmax` | `size_t` | none | the highest degree. | At most `MAX_ORDER`. |
| `x` | `double` | none | the cosine of the colatitude. | Finite, from -1 to 1. |
| `phase` | `int32_t` | none | 0 keeps the Condon-Shortley factor (-1)^m, 1 leaves it out. | 0 or 1. |
| `out` | `double *` | none | the table. | Not null. |
| `len` | `size_t` | none | the length of `out`. | Exactly (lmax+1)(lmax+2)/2. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success, and then writes the table. On any other status the scalar outputs do not change.
- **Errors:** Status 3: `len` has the wrong value. Status 2: `lmax` is too large. Status 1: `x` or `phase` is invalid. Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Read `detail` for the cause.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
double tab[6];
if (rm_orthopoly_assoc_legendre_p_orthonormal_all(2, 0.5, 0, tab, 6, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", tab[5]);
```
Printed result:
```text
0.289705651517392
```

### `assoc_legendre_p_schmidt`
- **In plain words:** Gives the associated Legendre function (Schmidt semi-normalised) of degree `l` and order `m` at `x`, the cosine of the colatitude.
- **Call:** `int32_t rm_orthopoly_assoc_legendre_p_schmidt(size_t l, size_t m, double x, int32_t phase, double *out, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_assoc_legendre_p_schmidt_f32`. It has the same arguments with `float` in place of `double`.
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | `size_t` | none | the degree. | At most `MAX_ORDER` (1,048,576). |
| `m` | `size_t` | none | the order. | At most `l`. |
| `x` | `double` | none | the cosine of the colatitude. | Finite, from -1 to 1. |
| `phase` | `int32_t` | none | 0 keeps the Condon-Shortley factor (-1)^m, 1 leaves it out. | 0 or 1. |
| `out` | `double *` | none | the output value. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success, and then writes the value. On any other status the scalar outputs do not change.
- **Errors:** Status 2: `l` is above `MAX_ORDER`. Status 1: `m` is above `l`, `x` is outside [-1, 1], or `phase` is not 0 or 1. Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Read `detail` for the cause.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
double out = 0;
if (rm_orthopoly_assoc_legendre_p_schmidt(2, 0, 0.5, 0, &out, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
```
Printed result:
```text
-0.125
```

### `assoc_legendre_p_schmidt_with_dtheta`
- **In plain words:** Gives the same value and its derivative with respect to the colatitude `theta`. It is finite at both poles.
- **Call:** `int32_t rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta(size_t l, size_t m, double theta, int32_t phase, double *value, double *dtheta, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta_f32`. It has the same arguments with `float` in place of `double`.
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | `size_t` | none | the degree. | At most `MAX_ORDER` (1,048,576). |
| `m` | `size_t` | none | the order. | At most `l`. |
| `theta` | `double` | radians | the colatitude. | Finite, from 0 to pi. |
| `phase` | `int32_t` | none | 0 keeps the Condon-Shortley factor (-1)^m, 1 leaves it out. | 0 or 1. |
| `value` | `double *` | none | the output value. | Not null. |
| `dtheta` | `double *` | none | the derivative in theta. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success, and then writes the value and the derivative. On any other status the scalar outputs do not change.
- **Errors:** Status 2: `l` is above `MAX_ORDER`. Status 1: `m` is above `l`, `theta` is outside [0, pi], or `phase` is invalid. Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Read `detail` for the cause.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
double out = 0, out2 = 0;
if (rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta(1, 0, 1.0, 0, &out, &out2, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
printf("%.15g\n", out2);
```
Printed result:
```text
0.54030230586814
-0.841470984807897
```

### `assoc_legendre_p_schmidt_all`
- **In plain words:** Fills a table with every degree up to `lmax` and every order up to the degree. The item for (`l`, `m`) is `out[l*(l+1)/2+m]`.
- **Call:** `int32_t rm_orthopoly_assoc_legendre_p_schmidt_all(size_t lmax, double x, int32_t phase, double *out, size_t len, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_assoc_legendre_p_schmidt_all_f32`. It has the same arguments with `float` in place of `double`.
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lmax` | `size_t` | none | the highest degree. | At most `MAX_ORDER`. |
| `x` | `double` | none | the cosine of the colatitude. | Finite, from -1 to 1. |
| `phase` | `int32_t` | none | 0 keeps the Condon-Shortley factor (-1)^m, 1 leaves it out. | 0 or 1. |
| `out` | `double *` | none | the table. | Not null. |
| `len` | `size_t` | none | the length of `out`. | Exactly (lmax+1)(lmax+2)/2. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success, and then writes the table. On any other status the scalar outputs do not change.
- **Errors:** Status 3: `len` has the wrong value. Status 2: `lmax` is too large. Status 1: `x` or `phase` is invalid. Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Read `detail` for the cause.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
double tab[6];
if (rm_orthopoly_assoc_legendre_p_schmidt_all(2, 0.5, 0, tab, 6, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", tab[5]);
```
Printed result:
```text
0.649519052838329
```

### `complex_spherical_harmonic`
- **In plain words:** Gives the complex spherical harmonic of degree `l` and order `m` at the colatitude `theta` and the azimuth `phi`, as a real part and an imaginary part.
- **Call:** `int32_t rm_orthopoly_complex_spherical_harmonic(size_t l, ptrdiff_t m, double theta, double phi, int32_t phase, double *re, double *im, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_complex_spherical_harmonic_f32`. It has the same arguments with `float` in place of `double`.
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | `size_t` | none | the degree. | At most `MAX_ORDER` (1,048,576). |
| `m` | `ptrdiff_t` | none | the order. | Between `-l` and `l`. |
| `theta` | `double` | radians | the colatitude. | Finite, from 0 to pi. |
| `phi` | `double` | radians | the azimuth. | Finite. |
| `phase` | `int32_t` | none | 0 keeps the Condon-Shortley factor (-1)^m, 1 leaves it out. | 0 or 1. |
| `re` | `double *` | none | the real part. | Not null. |
| `im` | `double *` | none | the imaginary part. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success, and then writes the two parts. On any other status the scalar outputs do not change.
- **Errors:** Status 2: `l` is too large. Status 1: `|m|` is above `l`, an angle is not finite, or `phase` is invalid. Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Read `detail` for the cause.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
double out = 0, out2 = 0;
if (rm_orthopoly_complex_spherical_harmonic(0, 0, 0.5, 0.5, 0, &out, &out2, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
printf("%.15g\n", out2);
```
Printed result:
```text
0.282094791773878
0
```

### `real_spherical_harmonic`
- **In plain words:** Gives the real spherical harmonic of degree `l` and order `m` (cosine terms for positive `m`, sine terms for negative `m`).
- **Call:** `int32_t rm_orthopoly_real_spherical_harmonic(size_t l, ptrdiff_t m, double theta, double phi, int32_t phase, double *out, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_real_spherical_harmonic_f32`. It has the same arguments with `float` in place of `double`.
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | `size_t` | none | the degree. | At most `MAX_ORDER` (1,048,576). |
| `m` | `ptrdiff_t` | none | the order. | Between `-l` and `l`. |
| `theta` | `double` | radians | the colatitude. | Finite, from 0 to pi. |
| `phi` | `double` | radians | the azimuth. | Finite. |
| `phase` | `int32_t` | none | 0 keeps the Condon-Shortley factor (-1)^m, 1 leaves it out. | 0 or 1. |
| `out` | `double *` | none | the output value. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success, and then writes the value. On any other status the scalar outputs do not change.
- **Errors:** Status 2: `l` is too large. Status 1: `|m|` is above `l`, an angle is not finite, or `phase` is invalid. Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Read `detail` for the cause.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
double out = 0;
if (rm_orthopoly_real_spherical_harmonic(0, 0, 0.5, 0.5, 0, &out, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
```
Printed result:
```text
0.282094791773878
```

### `zernike_radial`
- **In plain words:** Gives the radial part of the Zernike polynomial of orders `n` and `m` at the radius `rho`.
- **Call:** `int32_t rm_orthopoly_zernike_radial(size_t n, ptrdiff_t m, double rho, double *out, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_zernike_radial_f32`. It has the same arguments with `float` in place of `double`.
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the radial order. | At most `MAX_ORDER`. |
| `m` | `ptrdiff_t` | none | the azimuthal order. | `|m|` at most `n`, and `n - |m|` even. |
| `rho` | `double` | disc radius | the radius. | From 0 to 1. |
| `out` | `double *` | none | the output value. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success, and then writes the value. On any other status the scalar outputs do not change.
- **Errors:** Status 2: `n` is too large. Status 1: `m` does not fit `n`, a coordinate is not finite or is outside the disc, or an enum code is invalid. Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Read `detail` for the cause.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
double out = 0;
if (rm_orthopoly_zernike_radial(2, 0, 0.5, &out, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
```
Printed result:
```text
-0.5
```

### `zernike_radial_with_derivative`
- **In plain words:** Gives the radial part and its derivative in `rho`.
- **Call:** `int32_t rm_orthopoly_zernike_radial_with_derivative(size_t n, ptrdiff_t m, double rho, double *value, double *derivative, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_zernike_radial_with_derivative_f32`. It has the same arguments with `float` in place of `double`.
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the radial order. | At most `MAX_ORDER`. |
| `m` | `ptrdiff_t` | none | the azimuthal order. | `|m|` at most `n`, and `n - |m|` even. |
| `rho` | `double` | disc radius | the radius. | From 0 to 1. |
| `value` | `double *` | none | the output value. | Not null. |
| `derivative` | `double *` | none | the derivative in rho. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success, and then writes the value and the derivative. On any other status the scalar outputs do not change.
- **Errors:** Status 2: `n` is too large. Status 1: `m` does not fit `n`, a coordinate is not finite or is outside the disc, or an enum code is invalid. Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Read `detail` for the cause.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
double out = 0, out2 = 0;
if (rm_orthopoly_zernike_radial_with_derivative(2, 0, 0.5, &out, &out2, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
printf("%.15g\n", out2);
```
Printed result:
```text
-0.5
2
```

### `zernike`
- **In plain words:** Gives the full Zernike polynomial at the polar point (`rho`, `theta`). A negative `m` is the sine term.
- **Call:** `int32_t rm_orthopoly_zernike(size_t n, ptrdiff_t m, double rho, double theta, int32_t norm, double *out, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_zernike_f32`. It has the same arguments with `float` in place of `double`.
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the radial order. | At most `MAX_ORDER`. |
| `m` | `ptrdiff_t` | none | the azimuthal order. | `|m|` at most `n`, and `n - |m|` even. |
| `rho` | `double` | disc radius | the radius. | From 0 to 1. |
| `theta` | `double` | radians | the angle. | Finite. |
| `norm` | `int32_t` | none | 0 = value 1 at the rim, 1 = mean square 1 on the disc. | 0 or 1. |
| `out` | `double *` | none | the output value. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success, and then writes the value. On any other status the scalar outputs do not change.
- **Errors:** Status 2: `n` is too large. Status 1: `m` does not fit `n`, a coordinate is not finite or is outside the disc, or an enum code is invalid. Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Read `detail` for the cause.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
double out = 0;
if (rm_orthopoly_zernike(2, 0, 0.5, 0.0, 0, &out, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
```
Printed result:
```text
-0.5
```

### `zernike_with_gradient`
- **In plain words:** Gives the polynomial and its gradient at the point (`x`, `y`) in the unit disc.
- **Call:** `int32_t rm_orthopoly_zernike_with_gradient(size_t n, ptrdiff_t m, double x, double y, int32_t norm, double *value, double *dx, double *dy, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_zernike_with_gradient_f32`. It has the same arguments with `float` in place of `double`.
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | none | the radial order. | At most `MAX_ORDER`. |
| `m` | `ptrdiff_t` | none | the azimuthal order. | `|m|` at most `n`, and `n - |m|` even. |
| `x` | `double` | disc radius | the x coordinate. | `hypot(x, y)` at most 1. |
| `y` | `double` | disc radius | the y coordinate. | `hypot(x, y)` at most 1. |
| `norm` | `int32_t` | none | 0 = value 1 at the rim, 1 = mean square 1 on the disc. | 0 or 1. |
| `value` | `double *` | none | the output value. | Not null. |
| `dx` | `double *` | none | the x derivative. | Not null. |
| `dy` | `double *` | none | the y derivative. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success, and then writes the value and the gradient. On any other status the scalar outputs do not change.
- **Errors:** Status 2: `n` is too large. Status 1: `m` does not fit `n`, a coordinate is not finite or is outside the disc, or an enum code is invalid. Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Read `detail` for the cause.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
double out = 0, out2 = 0, out3 = 0;
if (rm_orthopoly_zernike_with_gradient(2, 0, 0.5, 0.0, 0, &out, &out2, &out3, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
printf("%.15g\n", out2);
printf("%.15g\n", out3);
```
Printed result:
```text
-0.5
2
0
```

### `zernike_wavefront`
- **In plain words:** Adds up the coefficients times their Zernike terms at the polar point (`rho`, `theta`).
- **Call:** `int32_t rm_orthopoly_zernike_wavefront(const double *coeffs, size_t ncoeffs, int32_t order, int32_t norm, double rho, double theta, double *out, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_zernike_wavefront_f32`. It has the same arguments with `float` in place of `double`.
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `const double *` | as the wavefront | the coefficients. | `ncoeffs` items; not null unless `ncoeffs` is 0. |
| `ncoeffs` | `size_t` | none | the number of coefficients. | At least 1. |
| `order` | `int32_t` | none | 0 = OSA index, 1 = Noll index. | 0 or 1. |
| `norm` | `int32_t` | none | 0 = value 1 at the rim, 1 = mean square 1 on the disc. | 0 or 1. |
| `rho` | `double` | disc radius | the radius. | From 0 to 1. |
| `theta` | `double` | radians | the angle. | Finite. |
| `out` | `double *` | none | the output value. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success, and then writes the wavefront. On any other status the scalar outputs do not change.
- **Errors:** Status 4: no coefficients. Status 2: an index is too large. Status 1: a coordinate or an enum code is invalid. Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Read `detail` for the cause.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
double c[3] = {1.0, 0.5, 0.25};
double out = 0;
if (rm_orthopoly_zernike_wavefront(c, 3, 0, 0, 0.5, 0.0, &out, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
```
Printed result:
```text
1.125
```

### `zernike_wavefront_with_gradient`
- **In plain words:** Gives the wavefront and its gradient at the point (`x`, `y`).
- **Call:** `int32_t rm_orthopoly_zernike_wavefront_with_gradient(const double *coeffs, size_t ncoeffs, int32_t order, int32_t norm, double x, double y, double *value, double *dx, double *dy, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_zernike_wavefront_with_gradient_f32`. It has the same arguments with `float` in place of `double`.
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `const double *` | as the wavefront | the coefficients. | `ncoeffs` items; not null unless `ncoeffs` is 0. |
| `ncoeffs` | `size_t` | none | the number of coefficients. | At least 1. |
| `order` | `int32_t` | none | 0 = OSA index, 1 = Noll index. | 0 or 1. |
| `norm` | `int32_t` | none | 0 = value 1 at the rim, 1 = mean square 1 on the disc. | 0 or 1. |
| `x` | `double` | disc radius | the x coordinate. | `hypot(x, y)` at most 1. |
| `y` | `double` | disc radius | the y coordinate. | `hypot(x, y)` at most 1. |
| `value` | `double *` | none | the output value. | Not null. |
| `dx` | `double *` | none | the output value. | Not null. |
| `dy` | `double *` | none | the output value. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success, and then writes the wavefront and the gradient. On any other status the scalar outputs do not change.
- **Errors:** Status 4: no coefficients. Status 2: an index is too large. Status 1: a coordinate or an enum code is invalid. Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Read `detail` for the cause.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
double c[3] = {1.0, 0.5, 0.25};
double out = 0, out2 = 0, out3 = 0;
if (rm_orthopoly_zernike_wavefront_with_gradient(c, 3, 0, 0, 0.5, 0.0, &out, &out2, &out3, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
printf("%.15g\n", out2);
printf("%.15g\n", out3);
```
Printed result:
```text
1.125
0.25
0.5
```

### `zernike_fit`
- **In plain words:** Fits `ncoeffs` coefficients to values measured at points in the unit disc, by least squares. Give a work array of `rm_orthopoly_zernike_fit_work_len(ncoeffs)` items.
- **Call:** `int32_t rm_orthopoly_zernike_fit(int32_t order, int32_t norm, const double *xs, const double *ys, const double *values, size_t npoints, double *coeffs, size_t ncoeffs, double *work, size_t nwork, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_zernike_fit_f32`. It has the same arguments with `float` in place of `double`.
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int32_t` | none | 0 = OSA index, 1 = Noll index. | 0 or 1. |
| `norm` | `int32_t` | none | 0 = value 1 at the rim, 1 = mean square 1 on the disc. | 0 or 1. |
| `xs`, `ys`, `values` | `const double *` | as the data | the points and the values. | `npoints` items each. |
| `npoints` | `size_t` | none | the number of points. | At least `ncoeffs`. |
| `coeffs` | `double *` | none | the fitted coefficients. | Not null. |
| `ncoeffs` | `size_t` | none | the number of coefficients. | At least 1. |
| `work` | `double *` | none | work memory. | Not null. |
| `nwork` | `size_t` | none | the length of `work`. | Exactly (ncoeffs+1)^2. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success, and then writes the coefficients. On any other status the scalar outputs do not change.
- **Errors:** Status 3: a length is wrong. Status 4: an empty list. Status 1: too few points, points that do not fix the coefficients, or a point outside the disc. Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Read `detail` for the cause.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
double xs[4] = {0.0, 0.5, -0.5, 0.0}, ys[4] = {0.0, 0.0, 0.0, 0.5}, vs[4] = {1.0, 2.0, 0.0, 2.5};
double fit[3], work[16];
if (rm_orthopoly_zernike_fit(0, 0, xs, ys, vs, 4, fit, 3, work, 16, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.6f %.6f %.6f\n", fit[0], fit[1], fit[2]);
```
Printed result:
```text
1.000000 3.000000 2.000000
```

### `zernike_rms`
- **In plain words:** Gives the root-mean-square size of the wavefront without the piston term.
- **Call:** `int32_t rm_orthopoly_zernike_rms(const double *coeffs, size_t ncoeffs, int32_t order, int32_t norm, double *out, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_zernike_rms_f32`. It has the same arguments with `float` in place of `double`.
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `const double *` | as the wavefront | the coefficients. | `ncoeffs` items; not null unless `ncoeffs` is 0. |
| `ncoeffs` | `size_t` | none | the number of coefficients. | At least 1. |
| `order` | `int32_t` | none | 0 = OSA index, 1 = Noll index. | 0 or 1. |
| `norm` | `int32_t` | none | 0 = value 1 at the rim, 1 = mean square 1 on the disc. | 0 or 1. |
| `out` | `double *` | none | the output value. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success, and then writes the rms value. On any other status the scalar outputs do not change.
- **Errors:** Status 4: no coefficients. Status 2: an index is too large. Status 1: a coordinate or an enum code is invalid. Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Read `detail` for the cause.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
double c[3] = {1.0, 0.5, 0.25};
double out = 0;
if (rm_orthopoly_zernike_rms(c, 3, 0, 1, &out, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
```
Printed result:
```text
0.559016994374947
```

### `zernike_rms_total`
- **In plain words:** Gives the root-mean-square size of the wavefront with the piston term.
- **Call:** `int32_t rm_orthopoly_zernike_rms_total(const double *coeffs, size_t ncoeffs, int32_t order, int32_t norm, double *out, rm_orthopoly_error *detail);` The `float` form is `rm_orthopoly_zernike_rms_total_f32`. It has the same arguments with `float` in place of `double`.
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `const double *` | as the wavefront | the coefficients. | `ncoeffs` items; not null unless `ncoeffs` is 0. |
| `ncoeffs` | `size_t` | none | the number of coefficients. | At least 1. |
| `order` | `int32_t` | none | 0 = OSA index, 1 = Noll index. | 0 or 1. |
| `norm` | `int32_t` | none | 0 = value 1 at the rim, 1 = mean square 1 on the disc. | 0 or 1. |
| `out` | `double *` | none | the output value. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** The function returns an `int32_t` status: 0 (`RM_ORTHOPOLY_OK`) on success, and then writes the rms value. On any other status the scalar outputs do not change.
- **Errors:** Status 4: no coefficients. Status 2: an index is too large. Status 1: a coordinate or an enum code is invalid. Status 6 (`RM_ORTHOPOLY_NULL_POINTER`): a required pointer is null. Read `detail` for the cause.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
double c[3] = {1.0, 0.5, 0.25};
double out = 0;
if (rm_orthopoly_zernike_rms_total(c, 3, 0, 1, &out, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%.15g\n", out);
```
Printed result:
```text
1.14564392373896
```

### `zernike_fit_work_len`
- **In plain words:** Gives the length of the work array that the fit calls need: (`ncoeffs` + 1) squared. It has no status.
- **Call:** `size_t rm_orthopoly_zernike_fit_work_len(size_t ncoeffs);`
- **Inputs:** `ncoeffs`, the number of coefficients, a whole number with no unit.
- **Result:** The work length.
- **Errors:** None.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
printf("%zu\n", rm_orthopoly_zernike_fit_work_len(6));
```
Printed result:
```text
49
```

### `zernike_osa_to_nm`
- **In plain words:** Turns an OSA/ANSI index `j` (from 0) into the orders `n` and `m`.
- **Call:** `int32_t rm_orthopoly_zernike_osa_to_nm(size_t j, size_t *n, ptrdiff_t *m, rm_orthopoly_error *detail);`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `j` | `size_t` | none | the index. | Noll from 1, OSA from 0. |
| output | pointer | none | the result. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** Status 0, and the result is written.
- **Errors:** Status 2: the index or `n` is too large. Status 1: `m` does not fit `n`, or `j` is 0 for Noll. Status 6: a pointer is null.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
size_t n = 0;
ptrdiff_t m = 0;
if (rm_orthopoly_zernike_osa_to_nm(4, &n, &m, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%zu %td\n", n, m);
```
Printed result:
```text
2 0
```

### `zernike_noll_to_nm`
- **In plain words:** Turns a Noll index `j` (from 1) into the orders `n` and `m`.
- **Call:** `int32_t rm_orthopoly_zernike_noll_to_nm(size_t j, size_t *n, ptrdiff_t *m, rm_orthopoly_error *detail);`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `j` | `size_t` | none | the index. | Noll from 1, OSA from 0. |
| output | pointer | none | the result. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** Status 0, and the result is written.
- **Errors:** Status 2: the index or `n` is too large. Status 1: `m` does not fit `n`, or `j` is 0 for Noll. Status 6: a pointer is null.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
size_t n = 0;
ptrdiff_t m = 0;
if (rm_orthopoly_zernike_noll_to_nm(4, &n, &m, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%zu %td\n", n, m);
```
Printed result:
```text
2 0
```

### `zernike_nm_to_osa`
- **In plain words:** Turns the orders `n` and `m` into an OSA/ANSI index (from 0).
- **Call:** `int32_t rm_orthopoly_zernike_nm_to_osa(size_t n, ptrdiff_t m, size_t *j, rm_orthopoly_error *detail);`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n`, `m` | `size_t`, `ptrdiff_t` | none | the orders. | `|m|` at most `n`, and `n - |m|` even. |
| output | pointer | none | the result. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** Status 0, and the result is written.
- **Errors:** Status 2: the index or `n` is too large. Status 1: `m` does not fit `n`, or `j` is 0 for Noll. Status 6: a pointer is null.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
size_t j = 0;
if (rm_orthopoly_zernike_nm_to_osa(2, 0, &j, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%zu\n", j);
```
Printed result:
```text
4
```

### `zernike_nm_to_noll`
- **In plain words:** Turns the orders `n` and `m` into a Noll index (from 1).
- **Call:** `int32_t rm_orthopoly_zernike_nm_to_noll(size_t n, ptrdiff_t m, size_t *j, rm_orthopoly_error *detail);`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n`, `m` | `size_t`, `ptrdiff_t` | none | the orders. | `|m|` at most `n`, and `n - |m|` even. |
| output | pointer | none | the result. | Not null. |
| `detail` | `rm_orthopoly_error *` | none | the error detail. | May be `NULL`. |
- **Result:** Status 0, and the result is written.
- **Errors:** Status 2: the index or `n` is too large. Status 1: `m` does not fit `n`, or `j` is 0 for Noll. Status 6: a pointer is null.
- **Example:** This code goes in `main`, after `#include "ricemath_orthopoly.h"` and `#include <stdio.h>`.
```c
rm_orthopoly_error detail;
size_t j = 0;
if (rm_orthopoly_zernike_nm_to_noll(2, 0, &j, &detail) != RM_ORTHOPOLY_OK) { return 1; }
printf("%zu\n", j);
```
Printed result:
```text
4
```
## Errors

Every routine returns a status code. Check it before you use the outputs. The constants have the prefix `RM_ORTHOPOLY_`. The function `rm_orthopoly_status_name(status)` returns the name of a code.

Status constants have the prefix `RM_ORTHOPOLY_`.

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

A caught panic returns 7. An aborting panic cannot be caught.

### How to read the error detail

Pass a pointer to an `rm_orthopoly_error` as `detail`, or pass `NULL` if you need no detail. The type is:

```c
typedef struct rm_orthopoly_error {
    uint64_t value;
    uint64_t limit;
    int32_t status;
    char name[20];
    char reason[64];
} rm_orthopoly_error;
```

If `detail` is not `NULL`, the library fills it once before it returns, also on success. At first `value`, `limit`, `name` and `reason` are zero, and `status` is the returned status. Then the library copies these fields for the error:

| Status | Fields filled beyond `status` |
|---|---|
| 1 | Argument `name` and `reason` |
| 2 | `name`, offending order into `value`, maximum into `limit` |
| 3 | `name`, found length into `value`, expected length into `limit` |
| 4 | `name` |
| 5 | `reason` |
| 0, 6, 7, 8, 9 | None |

The library copies text as bytes. It cuts `name` at 19 bytes and `reason` at 63 bytes, and adds zero bytes. The functions `family_support` and `family_is_symmetric` have no `detail` argument. An unknown family code returns 9 before the output pointers are checked.

## Number types


Plain functions take `double`. The `_f32` forms take and return `float` through
caller-owned output pointers. For example, `rm_orthopoly_legendre_p_f32(2,
0.5f, &out, NULL)` writes `-0.125f` and returns status 0.

The `_ratio` forms take `rm_ratio { int64_t num; int64_t den; }` for each real
input. For example, `rm_orthopoly_legendre_p_ratio(2, (rm_ratio){1, 2}, &out,
NULL)` writes `-0.125` and returns 0. The shared list currently marks all C
ratio results as rounded: outputs are `double`, rounded by the plain routine.
There are no exact-result C forms in the current list. An exact-result form
would return `rm_ratio` and report an error if its numerator or denominator
does not fit in `int64_t`.

The `_i64` forms take `int64_t` for each real input. For example,
`rm_orthopoly_legendre_p_i64(2, 1, &out, NULL)` writes `1.0` and returns 0.
C converts `int64_t` to `double` silently, including values above 2^53.
These forms reject integers that `double` cannot represent exactly, including
2^53 + 1. An `int32_t` passes to `_i64` without loss.

A zero denominator is an error. Integral ratios receive the same exact-input
check as integers. Ratios with non-integral values round once to `double`.
Outputs remain unchanged on scalar input errors. Values beyond the `float`
range are not valid finite `_f32` inputs; the existing finite-input checks apply.
No form allocates storage in the library.

The [generated exceptions table](c-number-forms.md) names functions
without a listed form and gives the reason. Array and structured inputs retain
only forms supported by their existing binding without library allocation.


- `double` (`f64`) has about 16 digits. The routines `rm_orthopoly_<name>` use it.
- `float` (`f32`) has about 7 digits. The routines `rm_orthopoly_<name>_f32` use it. They have the same arguments with `float` in place of `double`, and the same list lengths.
- `size_t` holds orders and list lengths. The largest order is `rm_orthopoly_max_order()`: 1,048,576.
- `int32_t` holds status codes and family codes. Use these constants with the prefix `RM_ORTHOPOLY_FAMILY_`:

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

Three more functions have no `float` form. `const char *rm_orthopoly_status_name(int32_t status)` returns the name of a status (`"unknown"` for other codes). `const char *rm_orthopoly_version(void)` returns the core version. `size_t rm_orthopoly_max_order(void)` returns the largest order. The returned strings are static and end with a zero byte. Do not free them.

## Accuracy

The library was compared with values from a 60-digit reference computation and with a second source (a numeric package). The comparison covers each routine that has reference rows, for `f64` and for `f32`. The [validation report](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/validation-report.json) lists each routine.

- The errors are scaled errors: the error divided by the size that the test allows. For values this size is a machine epsilon times a magnitude. For Gauss rules it is a node scale or a weight. So you cannot read them as absolute errors.
- The largest scaled error for `f64` is 5.317 (routine `gen_laguerre_l_with_derivative`).
- The largest scaled error for `f32` is 2.878 (routine `gen_laguerre_l_with_derivative`).
- The C library returns the same floating-point bits as the Rust routines for the same inputs.
- Where a value overflows inside the Hermite zeros, there is no accuracy promise.

Not in this language: chebyshev_t_u, chebyshev_t_propagate, chebyshev_t_with_derivative_u, chebyshev_t_with_derivative_propagate, chebyshev_u_with_derivative_u, chebyshev_u_with_derivative_propagate, gegenbauer_c_u, gegenbauer_c_propagate, gegenbauer_c_with_derivative_u, gegenbauer_c_with_derivative_propagate, hermite_h_u, hermite_h_propagate, hermite_h_with_derivative_u, hermite_h_with_derivative_propagate, hermite_he_u, hermite_he_propagate, hermite_he_with_derivative_u, hermite_he_with_derivative_propagate, jacobi_p_u, jacobi_p_propagate, jacobi_p_with_derivative_u, jacobi_p_with_derivative_propagate, laguerre_l_u, laguerre_l_propagate, laguerre_l_with_derivative_u, laguerre_l_with_derivative_propagate, gen_laguerre_l_u, gen_laguerre_l_propagate, gen_laguerre_l_with_derivative_u, gen_laguerre_l_with_derivative_propagate, legendre_p_u, legendre_p_propagate, legendre_p_with_derivative_u, legendre_p_with_derivative_propagate, recurrence_coefficients_u, recurrence_coefficients_propagate

## Release notes

Newest first. Only changes that a C user can see are here. The [full change log](https://github.com/ricemath/ricemath-orthopoly/blob/main/CHANGELOG.md) has all changes.

- **Unreleased:** nothing yet.
- **0.1.1 (2026-12-08):** the version number is now 0.1.1, the same as in the other packages. The C functions do not change.
- **0.1.0 (2026-12-08):** the repository holds the C library in `capi/`: 45 routines for `double` and `float`, the families, the status codes and the error detail.

## Help

If you find a fault or have a question, open an issue: [the issues page](https://github.com/ricemath/ricemath-orthopoly/issues).

## Numbers with an uncertainty

The Rust forms `chebyshev_series_u` and `legendre_series_u` are not exported: the C forms come with their own task.


Some inputs come from a measurement and have a standard deviation. The optional headers `ricemath_orthopoly_uncertain.h` and `ricemath_orthopoly_measured.h` give each function a second call that takes the standard deviation and returns one with the result. The plain header and the plain calls do not change. Both optional headers are in the `include/` folder of the prebuilt archive, next to `ricemath_orthopoly.h`; for plain calls without an uncertainty, include only `ricemath_orthopoly.h`.

### Plain and measured calls side by side

| | Plain call | Measured call |
|---|---|---|
| Header | `ricemath_orthopoly.h` | `ricemath_orthopoly_measured.h` |
| Name | `rm_orthopoly_gen_laguerre_l(n, alpha, x, &out, &detail)` | `rm_orthopoly_gen_laguerre_l_u(n, alpha, x, &out, &detail)` |
| `float` name | `rm_orthopoly_gen_laguerre_l_f32` | `rm_orthopoly_gen_laguerre_l_f32_u` |
| Real inputs | `double alpha, double x` | `rm_measured alpha, rm_measured x`, each `{value, std_dev}` |
| Output | `double *out` | `rm_measured_out *out`: `value`, `std_dev`, `note` and `reserved` (zero) |
| With derivative | two `double` outputs | one `rm_measured_pair_out` with `value` and `derivative` |

- **Input order and units:** the order of the parameters is the plain order. Each real input is replaced by one `rm_measured` that you pass by value. The `std_dev` is in the same unit as its `value`. It must be finite and not negative.
- **Exact inputs:** a standard deviation of `0` means the input is exact. The order `n` is always exact. `recurrence_coefficients` has no measured call, because its inputs are exact.
- **Independent inputs:** the measured calls treat the inputs as independent. For a full correlation matrix use the lower-level form at the end of this section.

### Errors and notes

A call returns a status. Look at the status first. A status other than `RM_ORTHOPOLY_OK` is an error. The output is not changed, and `detail` names the reason. These errors are new:

- `10` (`RM_ORTHOPOLY_BAD_STD_DEV`): a standard deviation is not finite or is negative. `detail.name` is `std_dev`.
- `11` (`RM_ORTHOPOLY_BAD_CORRELATION`): the correlation matrix of the lower-level form is not valid.
- `12` (`RM_ORTHOPOLY_UNAVAILABLE`): no output has a valid standard deviation.

The plain status codes also apply. For example, an `x` outside the range of the function gives status `1` and an output that is not changed.

Then read the `note` of each output, **also when the status is `0`**. The low 8 bits of the note are the kind. The other bits are the one-based position of the input that caused it.

- `RM_ORTHOPOLY_NOTE_NONE` (0): the standard deviation is valid.
- `RM_ORTHOPOLY_NOTE_NEAR_LIMIT` (1, `near_limit`): the status is `0` and the standard deviation is valid, but an input is within 2 standard deviations of the limit of its range (for example `alpha` near -1 for the generalized Laguerre polynomial) or of a corner. The estimate from a straight line may be too small there. Treat the result with care.
- `RM_ORTHOPOLY_NOTE_UNAVAILABLE` (2, `unavailable`): the status is `0`, but this output has no valid standard deviation. Its `value`, `std_dev` and gradient are NaN. Do not use them. This happens when the calculation of one of several outputs, for example the derivative of a Hermite polynomial of high order, overflows. The other outputs keep their own notes and valid values.

`rm_orthopoly_note_text(note)` returns a static text for the kind. You must not free it or change it. You can keep it as long as the program runs. The text starts with the name of the kind, for example `near_limit: input 1 is within 2 standard deviations of its limit or a corner`. For no note the text is `no note`.

### Example

This program calls the plain and the measured function, checks the status, and reads the note of each output.

```c
/* Build and run as described in "Numbers with an uncertainty" of docs/c-api.md. */
#include "ricemath_orthopoly_measured.h"
#include <math.h>
#include <stdio.h>

/* Print one measured output. The note is read even when the status is 0. */
static void show(const char *label, const rm_measured_out *o) {
    if ((o->note & 255u) == RM_ORTHOPOLY_NOTE_UNAVAILABLE) {
        printf("%s: unavailable (%s)\n", label, rm_orthopoly_note_text(o->note));
        return;
    }
    printf("%s: %.6g +- %.3g", label, o->value, o->std_dev);
    if (o->note != RM_ORTHOPOLY_NOTE_NONE) {
        printf(" [warning: %s]", rm_orthopoly_note_text(o->note));
    }
    printf("\n");
}

/* Call the measured generalized Laguerre value and report the status before any output. */
static void run_value(const char *label, double alpha, double alpha_sd, double x, double x_sd) {
    rm_measured_out out;
    rm_orthopoly_error detail;
    int32_t status = rm_orthopoly_gen_laguerre_l_u(
        3, (rm_measured){alpha, alpha_sd}, (rm_measured){x, x_sd}, &out, &detail);
    if (status != RM_ORTHOPOLY_OK) {
        printf("%s: error %d, name = %s\n", label, (int)status, detail.name);
        return;
    }
    show(label, &out);
}

/* Print a value and derivative pair of the Hermite polynomial; return 1 when only one is unavailable. */
static int run_pair(const char *label, size_t n, double x, double sd, int quiet) {
    rm_measured_pair_out out;
    rm_orthopoly_error detail;
    int32_t status = rm_orthopoly_hermite_h_with_derivative_u(n, (rm_measured){x, sd}, &out, &detail);
    int value_gone = (out.value.note & 255u) == RM_ORTHOPOLY_NOTE_UNAVAILABLE;
    int derivative_gone = (out.derivative.note & 255u) == RM_ORTHOPOLY_NOTE_UNAVAILABLE;
    if (status != RM_ORTHOPOLY_OK) {
        if (!quiet) {
            printf("%s\n  error %d\n", label, (int)status);
        }
        return 0;
    }
    if (quiet && value_gone == derivative_gone) {
        return 0;
    }
    printf("%s\n", label);
    show("  value", &out.value);
    show("  derivative", &out.derivative);
    return 1;
}

int main(void) {
    double plain;
    rm_orthopoly_error detail;
    static const double points[4] = {2.0, 6.0, 20.0, 60.0};
    size_t n;
    int32_t status = rm_orthopoly_gen_laguerre_l(3, 0.5, 1.2, &plain, &detail);
    if (status != RM_ORTHOPOLY_OK) {
        return 1;
    }
    printf("plain L_3(0.5; 1.2) = %.6g\n", plain);
    run_value("ordinary", 0.5, 0.01, 1.2, 0.05);
    run_value("near the limit", -0.95, 0.05, 1.2, 0.05);
    run_value("bad std_dev", 0.5, -1.0, 1.2, 0.05);
    run_value("outside the range", -2.0, 0.01, 1.2, 0.05);
    run_pair("pair, ordinary", 3, 0.5, 0.01, 0);
    run_pair("pair, too large", 100, 1e30, 1.0, 0);
    /* Look for an order where only one output of the pair is unavailable. */
    for (n = 4; n < 2000; ++n) {
        double x = points[n % 4];
        if (run_pair("pair, one output unavailable", n, x, 0.001, 1)) {
            break;
        }
    }
    return 0;
}
```

Output:

```text
plain L_3(0.5; 1.2) = -0.8305
ordinary: -0.8305 +- 0.0448
near the limit: -0.0855625 +- 0.0503 [warning: near_limit: input 1 is within 2 standard deviations of its limit or a corner]
bad std_dev: error 10, name = std_dev
outside the range: error 1, name = alpha
pair, ordinary
  value: -5 +- 0.06
  derivative: -6 +- 0.24
pair, too large
  error 12
pair, one output unavailable
  value: -5.64938e+151 +- 2.77e+149
  derivative: unavailable (unavailable: this output has no valid standard deviation)
```

### The lower-level form with linked inputs

The `_propagate` functions in `ricemath_orthopoly_uncertain.h` take arrays for all inputs together. Use them when the inputs are not independent, or when you want the gradient of each output. The inputs are `value[n]`, `std_dev[n]` and an optional row-major `corr[n*n]` in the order of the plain function (the parameters, then `x`). `NULL` for `corr` means independent inputs. The outputs are `out_value[k]`, `out_std_dev[k]`, `out_note[k]` and an optional row-major `out_grad[k*n]` (`NULL` skips it). Here `k` is 1 for a value function and 2 (value, then derivative) for a `_with_derivative_propagate` function. The status codes and the notes are the same as above, and the output is not changed when the status is not `0`.

```h
int32_t rm_orthopoly_legendre_p_propagate(size_t n, const double *value, const double *std_dev,
    const double *corr, double *out_value, double *out_std_dev, uint32_t *out_note,
    double *out_grad, rm_orthopoly_error *detail);
```

## Technical notes

This part is for people who maintain the library.

The C library is a thin layer over the Rust crate. It has no algorithm of its own. The wrappers are in [`capi/src/lib.rs`](https://github.com/ricemath/ricemath-orthopoly/blob/main/capi/src/lib.rs).

### Routines and arguments

Names are `rm_orthopoly_<routine>` for `double` (f64) and
`rm_orthopoly_<routine>_f32` for `float` (f32). The table lists all 45 numerical
routines with their double arguments in declaration order. For the float form,
replace every `double` with `float`; all other types and array lengths stay the same.
Every routine in this table returns `int32_t` status. A scalar output pointer needs
one item. Every `detail` is an optional `rm_orthopoly_error *`, with one item if non-null.
Array lengths count elements, not bytes. `const` arrays are inputs; `work` is scratch;
other arrays are outputs. `_all` writes orders 0 through `len - 1`.

| Routine (after `rm_orthopoly_`) | C arguments | Arrays and lengths |
|---|---|---|
| `legendre_p` | `size_t n, double x, double *out, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `legendre_p_with_derivative` | `size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `legendre_p_all` | `double x, double *out, size_t len, rm_orthopoly_error *detail` | out[len] |
| `chebyshev_t` | `size_t n, double x, double *out, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `chebyshev_t_with_derivative` | `size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `chebyshev_t_all` | `double x, double *out, size_t len, rm_orthopoly_error *detail` | out[len] |
| `chebyshev_u` | `size_t n, double x, double *out, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `chebyshev_u_with_derivative` | `size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `chebyshev_u_all` | `double x, double *out, size_t len, rm_orthopoly_error *detail` | out[len] |
| `hermite_h` | `size_t n, double x, double *out, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `hermite_h_with_derivative` | `size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `hermite_h_all` | `double x, double *out, size_t len, rm_orthopoly_error *detail` | out[len] |
| `hermite_he` | `size_t n, double x, double *out, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `hermite_he_with_derivative` | `size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `hermite_he_all` | `double x, double *out, size_t len, rm_orthopoly_error *detail` | out[len] |
| `laguerre_l` | `size_t n, double x, double *out, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `laguerre_l_with_derivative` | `size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `laguerre_l_all` | `double x, double *out, size_t len, rm_orthopoly_error *detail` | out[len] |
| `gen_laguerre_l` | `size_t n, double alpha, double x, double *out, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `gen_laguerre_l_with_derivative` | `size_t n, double alpha, double x, double *value, double *derivative, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `gen_laguerre_l_all` | `double alpha, double x, double *out, size_t len, rm_orthopoly_error *detail` | out[len] |
| `gegenbauer_c` | `size_t n, double lambda, double x, double *out, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `gegenbauer_c_with_derivative` | `size_t n, double lambda, double x, double *value, double *derivative, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `gegenbauer_c_all` | `double lambda, double x, double *out, size_t len, rm_orthopoly_error *detail` | out[len] |
| `jacobi_p` | `size_t n, double alpha, double beta, double x, double *out, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `jacobi_p_with_derivative` | `size_t n, double alpha, double beta, double x, double *value, double *derivative, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `jacobi_p_all` | `double alpha, double beta, double x, double *out, size_t len, rm_orthopoly_error *detail` | out[len] |
| `recurrence_coefficients` | `int32_t family, double a, double b, size_t k, double *alpha, double *beta, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `recurrence_table` | `int32_t family, double a, double b, double *alpha, double *beta, size_t len, rm_orthopoly_error *detail` | alpha[len], beta[len] |
| `chebyshev_series` | `const double *coeffs, size_t len, double x, double *out, rm_orthopoly_error *detail` | coeffs[len] |
| `legendre_series` | `const double *coeffs, size_t len, double x, double *out, rm_orthopoly_error *detail` | coeffs[len] |
| `gauss_legendre` | `double *nodes, double *weights, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n] |
| `gauss_chebyshev_t` | `double *nodes, double *weights, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n] |
| `gauss_chebyshev_u` | `double *nodes, double *weights, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n] |
| `gauss_lobatto_legendre` | `double *nodes, double *weights, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n] |
| `gauss_radau_legendre` | `double *nodes, double *weights, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n] |
| `gauss_hermite` | `double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n], work[n] |
| `gauss_hermite_e` | `double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n], work[n] |
| `gauss_laguerre` | `double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n], work[n] |
| `gauss_gen_laguerre` | `double alpha, double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n], work[n] |
| `gauss_gegenbauer` | `double lambda, double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n], work[n] |
| `gauss_jacobi` | `double alpha, double beta, double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n], work[n] |
| `gauss_from_recurrence` | `const double *alpha, const double *beta, double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail` | alpha[n], beta[n], nodes[n], weights[n], work[n] |
| `stieltjes` | `const double *nodes, const double *weights, size_t n, double *alpha, double *beta, size_t m, double *work, rm_orthopoly_error *detail` | nodes[n], weights[n], alpha[m], beta[m], work[2*n]; 1 ≤ m ≤ n |
| `lanczos` | `const double *nodes, const double *weights, size_t n, double *alpha, double *beta, size_t m, double *work, rm_orthopoly_error *detail` | nodes[n], weights[n], alpha[m], beta[m], work[2*n]; 1 ≤ m ≤ n |

The family helpers also come in both precisions, with the same replacement rule:

| Function (after `rm_orthopoly_`) | Double arguments | Result |
|---|---|---|
| `family_check` | `int32_t family, double a, double b, rm_orthopoly_error *detail` | Status after checking parameters |
| `family_support` | `int32_t family, double a, double b, double *lo, double *hi` | Status; two scalar support endpoints, without checking parameters |
| `family_is_symmetric` | `int32_t family, double a, double b, int32_t *out` | Status; one scalar integer, 1 for symmetry, 0 otherwise |

Metadata functions have no float variants: `const char *rm_orthopoly_status_name(int32_t status)`
returns the status name (`"unknown"` for other codes), `const char *rm_orthopoly_version(void)`
returns the core version, and `size_t rm_orthopoly_max_order(void)` returns the largest
supported polynomial order. Returned strings are static and zero-terminated; do not free them.

### Arrays, outputs and threads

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

### Checks

The gate builds the example with the static and the shared library. It compares both outputs with the block marked `expected output of capi/examples/example.c`. The test `capi/tests/page_examples.rs` compiles and runs each C block of this page, and compares its output with the text block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
