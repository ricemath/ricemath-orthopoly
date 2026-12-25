# ricemath-orthopoly for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-orthopoly/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#vb)

This library evaluates orthogonal polynomials, their derivatives and series.
It also makes Gauss quadrature rules and monic recurrence coefficients.
The module is `ricemath_orthopoly`. It calls the C library through `iso_c_binding`.
It needs a Fortran 2008 compiler (for example gfortran) and the [Fortran package manager](https://fpm.fortran-lang.org) (fpm).

## Install

First build the C library with Rust. This makes `libricemath_orthopoly_capi` in `target/release`:

```sh
cargo build --release -p ricemath-orthopoly-capi
```

Then build the module from the `fortran` folder. Give fpm the folder of the C library:

```sh
cd fortran
fpm build --link-flag "-L../target/release"
```

When a program is linked with the shared C library, set `LD_LIBRARY_PATH` to the same folder when you run it.
On macOS use `DYLD_LIBRARY_PATH`.
To use the module in your own fpm project, copy `fortran/src/ricemath_orthopoly.f90` into its `src` folder
and add `link = ["ricemath_orthopoly_capi", "pthread", "dl", "m"]` to the `[build]` table of its `fpm.toml`.

## Example

Save this as `fortran/example/demo.f90`. It calls the Legendre polynomial of order 3 at 0.5.
Then it calls the same function with a NaN, which the library rejects, and prints the status and its name.

```fortran
! Copyright 2026 Kevin J. Rice
! One Legendre value, then an input the C library rejects.
program demo
  use, intrinsic :: iso_c_binding, only: c_double, c_size_t, c_loc, c_int32_t, c_ptr, c_char, c_f_pointer, c_null_char
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  use ricemath_orthopoly, only: rm_orthopoly_legendre_p, rm_orthopoly_error, rm_orthopoly_status_name
  implicit none
  real(c_double), target :: value
  real(c_double) :: x
  type(rm_orthopoly_error), target :: detail
  integer(c_int32_t) :: status
  type(c_ptr) :: name_ptr
  character(kind=c_char), pointer :: raw(:)
  character(len=32) :: label
  integer :: i, n

  status = rm_orthopoly_legendre_p(3_c_size_t, 0.5_c_double, c_loc(value), c_loc(detail))
  if (status /= 0) error stop "legendre_p failed"
  print "(F7.4)", value

  x = ieee_value(x, ieee_quiet_nan)
  status = rm_orthopoly_legendre_p(3_c_size_t, x, c_loc(value), c_loc(detail))
  name_ptr = rm_orthopoly_status_name(status)
  call c_f_pointer(name_ptr, raw, [32])
  n = 0
  do i = 1, 32
    if (raw(i) == c_null_char) exit
    n = n + 1
    label(n:n) = raw(i)
  end do
  print "(I0,1X,A)", status, label(1:n)
end program demo
```

Run it with `fpm run --example demo --link-flag "-L../target/release"`. Output:

<!-- expected output of fortran/example/demo.f90 -->
```text
-0.4375
1 invalid_input
```

## Errors

Each function returns a status of kind `integer(c_int32_t)`. 0 means success.
Any other value means the call was rejected, and the output values are not set.
Use `rm_orthopoly_status_name(status)` to get the name of a status as a C string pointer.

| Status | Name | Meaning |
|---|---|---|
| 0 | ok | success |
| 1 | invalid_input | an input is not valid, for example NaN |
| 2 | order_too_large | the order is above `rm_orthopoly_max_order()` |
| 3 | length_mismatch | the lengths of the arrays disagree |
| 4 | empty_slice | an array has length 0 |
| 5 | no_convergence | an iteration did not finish |
| 6 | null_pointer | a pointer that is needed is null |
| 7 | panic | an internal fault was caught |
| 8 | unknown_error | the error is not one that the library knows |
| 9 | unknown_family | the family code is not 0 to 7 |

These names are also named constants: `RM_ORTHOPOLY_OK`, `RM_ORTHOPOLY_INVALID_INPUT` and so on.
The last argument of most functions is a `type(rm_orthopoly_error)` variable. Pass `c_loc(detail)`, or `c_null_ptr` when you do not want it.
The variable is filled on every call: `status` is the status, `name` is the name of the input at fault (a zero-ended text),
`reason` is a short text, and `value` and `limit` hold the counts for an order or length error.

## Inputs and results

Numbers have no unit. Orders, lengths and counts are whole numbers of kind `c_size_t`.
Floating inputs must be finite. Family parameters have no unit.
Pointer arguments are `type(c_ptr)`: pass `c_loc(x)` of a variable or array with the `target` attribute.
Pass arrays of length `n` or `len` as written in each function below.
The functions with the suffix `_f32` take `real(c_float)` and float arrays instead of `real(c_double)`.
Family codes: `RM_ORTHOPOLY_FAMILY_LEGENDRE` 0, `CHEBYSHEV_T` 1, `CHEBYSHEV_U` 2, `HERMITE_H` 3, `HERMITE_HE` 4,
`LAGUERRE` 5 (a is alpha), `GEGENBAUER` 6 (a is lambda), `JACOBI` 7 (a and b are alpha and beta).
Calls on separate data may run at the same time.

## Measured inputs and uncertainty

Plain calls do not change. Each plain function name is also a generic name. A plain call selects the
original procedure. A call with `rm_measured` arguments selects the measured one.

```fortran
status = rm_orthopoly_legendre_p(3_c_size_t, 0.5_c_double, c_loc(y), c_loc(detail))             ! plain
status = rm_orthopoly_legendre_p(3_c_size_t, rm_measured(0.5_c_double, 0.01_c_double), res)     ! measured
```

- Measured arguments follow the plain input order: parameters, then `x`. `n` stays an integer.
- `res` is `rm_measured_result` (`rm_measured_result_f32` for the `_f32` generics). For a `_with_derivative`
  call it is an array of 2. It holds `value`, `std_dev`, `note` and `grad(1:k)`, the gradient with respect to the inputs.
- Optional `detail` receives the error detail. Optional `corr` is a square correlation matrix; omit it for the identity.
- The call returns the plain status codes plus `RM_ORTHOPOLY_BAD_STD_DEV` (10), `RM_ORTHOPOLY_BAD_CORRELATION` (11)
  and `RM_ORTHOPOLY_UNAVAILABLE` (12). `res` stays unchanged on a non-zero status.
- Notes: `rm_orthopoly_note_kind(res%note)` gives `RM_ORTHOPOLY_NOTE_NONE`, `RM_ORTHOPOLY_NOTE_NEAR_LIMIT` or
  `RM_ORTHOPOLY_NOTE_UNAVAILABLE`. `rm_orthopoly_note_input(res%note)` gives the 1-based input.
  `rm_orthopoly_note_text(res%note)` gives the text.

## Functions

The `###` titles use the names of the function page. Each Fortran name has the prefix `rm_orthopoly_`.

### legendre_p

**In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

Fortran name: `rm_orthopoly_legendre_p`. Float version: `rm_orthopoly_legendre_p_f32`.

```fortran
status = rm_orthopoly_legendre_p(n, x, c_loc(out), c_loc(detail))
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

### legendre_p_with_derivative

**In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Fortran name: `rm_orthopoly_legendre_p_with_derivative`. Float version: `rm_orthopoly_legendre_p_with_derivative_f32`.

```fortran
status = rm_orthopoly_legendre_p_with_derivative(n, x, c_loc(value), c_loc(derivative), c_loc(detail))
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

### legendre_p_all

**In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

Fortran name: `rm_orthopoly_legendre_p_all`. Float version: `rm_orthopoly_legendre_p_all_f32`.

```fortran
status = rm_orthopoly_legendre_p_all(x, c_loc(out), len, c_loc(detail))
```

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

### chebyshev_t

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

Fortran name: `rm_orthopoly_chebyshev_t`. Float version: `rm_orthopoly_chebyshev_t_f32`.

```fortran
status = rm_orthopoly_chebyshev_t(n, x, c_loc(out), c_loc(detail))
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

### chebyshev_t_with_derivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Fortran name: `rm_orthopoly_chebyshev_t_with_derivative`. Float version: `rm_orthopoly_chebyshev_t_with_derivative_f32`.

```fortran
status = rm_orthopoly_chebyshev_t_with_derivative(n, x, c_loc(value), c_loc(derivative), c_loc(detail))
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

### chebyshev_t_all

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

Fortran name: `rm_orthopoly_chebyshev_t_all`. Float version: `rm_orthopoly_chebyshev_t_all_f32`.

```fortran
status = rm_orthopoly_chebyshev_t_all(x, c_loc(out), len, c_loc(detail))
```

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

### chebyshev_u

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

Fortran name: `rm_orthopoly_chebyshev_u`. Float version: `rm_orthopoly_chebyshev_u_f32`.

```fortran
status = rm_orthopoly_chebyshev_u(n, x, c_loc(out), c_loc(detail))
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

### chebyshev_u_with_derivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Fortran name: `rm_orthopoly_chebyshev_u_with_derivative`. Float version: `rm_orthopoly_chebyshev_u_with_derivative_f32`.

```fortran
status = rm_orthopoly_chebyshev_u_with_derivative(n, x, c_loc(value), c_loc(derivative), c_loc(detail))
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

### chebyshev_u_all

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

Fortran name: `rm_orthopoly_chebyshev_u_all`. Float version: `rm_orthopoly_chebyshev_u_all_f32`.

```fortran
status = rm_orthopoly_chebyshev_u_all(x, c_loc(out), len, c_loc(detail))
```

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

### hermite_h

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

Fortran name: `rm_orthopoly_hermite_h`. Float version: `rm_orthopoly_hermite_h_f32`.

```fortran
status = rm_orthopoly_hermite_h(n, x, c_loc(out), c_loc(detail))
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

### hermite_h_with_derivative

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Fortran name: `rm_orthopoly_hermite_h_with_derivative`. Float version: `rm_orthopoly_hermite_h_with_derivative_f32`.

```fortran
status = rm_orthopoly_hermite_h_with_derivative(n, x, c_loc(value), c_loc(derivative), c_loc(detail))
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed.

**Result:** A pair: the value and the slope, both of the same type as `x`.

### hermite_h_all

**In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

Fortran name: `rm_orthopoly_hermite_h_all`. Float version: `rm_orthopoly_hermite_h_all_f32`.

```fortran
status = rm_orthopoly_hermite_h_all(x, c_loc(out), len, c_loc(detail))
```

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

### hermite_he

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

Fortran name: `rm_orthopoly_hermite_he`. Float version: `rm_orthopoly_hermite_he_f32`.

```fortran
status = rm_orthopoly_hermite_he(n, x, c_loc(out), c_loc(detail))
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

### hermite_he_with_derivative

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Fortran name: `rm_orthopoly_hermite_he_with_derivative`. Float version: `rm_orthopoly_hermite_he_with_derivative_f32`.

```fortran
status = rm_orthopoly_hermite_he_with_derivative(n, x, c_loc(value), c_loc(derivative), c_loc(detail))
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed.

**Result:** A pair: the value and the slope, both of the same type as `x`.

### hermite_he_all

**In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

Fortran name: `rm_orthopoly_hermite_he_all`. Float version: `rm_orthopoly_hermite_he_all_f32`.

```fortran
status = rm_orthopoly_hermite_he_all(x, c_loc(out), len, c_loc(detail))
```

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

### laguerre_l

**In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

Fortran name: `rm_orthopoly_laguerre_l`. Float version: `rm_orthopoly_laguerre_l_f32`.

```fortran
status = rm_orthopoly_laguerre_l(n, x, c_loc(out), c_loc(detail))
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

### laguerre_l_with_derivative

**In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Fortran name: `rm_orthopoly_laguerre_l_with_derivative`. Float version: `rm_orthopoly_laguerre_l_with_derivative_f32`.

```fortran
status = rm_orthopoly_laguerre_l_with_derivative(n, x, c_loc(value), c_loc(derivative), c_loc(detail))
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

### laguerre_l_all

**In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

Fortran name: `rm_orthopoly_laguerre_l_all`. Float version: `rm_orthopoly_laguerre_l_all_f32`.

```fortran
status = rm_orthopoly_laguerre_l_all(x, c_loc(out), len, c_loc(detail))
```

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

### gen_laguerre_l

**In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

Fortran name: `rm_orthopoly_gen_laguerre_l`. Float version: `rm_orthopoly_gen_laguerre_l_f32`.

```fortran
status = rm_orthopoly_gen_laguerre_l(n, alpha, x, c_loc(out), c_loc(detail))
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`alpha`**: the shape parameter. It is a number with no unit. It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

### gen_laguerre_l_with_derivative

**In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Fortran name: `rm_orthopoly_gen_laguerre_l_with_derivative`. Float version: `rm_orthopoly_gen_laguerre_l_with_derivative_f32`.

```fortran
status = rm_orthopoly_gen_laguerre_l_with_derivative(n, alpha, x, c_loc(value), c_loc(derivative), c_loc(detail))
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`alpha`**: the shape parameter. It is a number with no unit. It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

### gen_laguerre_l_all

**In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

Fortran name: `rm_orthopoly_gen_laguerre_l_all`. Float version: `rm_orthopoly_gen_laguerre_l_all_f32`.

```fortran
status = rm_orthopoly_gen_laguerre_l_all(alpha, x, c_loc(out), len, c_loc(detail))
```

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`alpha`**: the shape parameter. It is a number with no unit. It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial.
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

### gegenbauer_c

**In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

Fortran name: `rm_orthopoly_gegenbauer_c`. Float version: `rm_orthopoly_gegenbauer_c_f32`.

```fortran
status = rm_orthopoly_gegenbauer_c(n, lam, x, c_loc(out), c_loc(detail))
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`lambda`**: the shape parameter. It is a number with no unit. It must be finite, greater than -1/2 and not 0.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

### gegenbauer_c_with_derivative

**In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Fortran name: `rm_orthopoly_gegenbauer_c_with_derivative`. Float version: `rm_orthopoly_gegenbauer_c_with_derivative_f32`.

```fortran
status = rm_orthopoly_gegenbauer_c_with_derivative(n, lam, x, c_loc(value), c_loc(derivative), c_loc(detail))
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`lambda`**: the shape parameter. It is a number with no unit. It must be finite, greater than -1/2 and not 0.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

### gegenbauer_c_all

**In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

Fortran name: `rm_orthopoly_gegenbauer_c_all`. Float version: `rm_orthopoly_gegenbauer_c_all_f32`.

```fortran
status = rm_orthopoly_gegenbauer_c_all(lam, x, c_loc(out), len, c_loc(detail))
```

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`lambda`**: the shape parameter. It is a number with no unit. It must be finite, greater than -1/2 and not 0.
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

### jacobi_p

**In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

Fortran name: `rm_orthopoly_jacobi_p`. Float version: `rm_orthopoly_jacobi_p_f32`.

```fortran
status = rm_orthopoly_jacobi_p(n, alpha, beta, x, c_loc(out), c_loc(detail))
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`alpha`**: the first shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`beta`**: the second shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

### jacobi_p_with_derivative

**In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Fortran name: `rm_orthopoly_jacobi_p_with_derivative`. Float version: `rm_orthopoly_jacobi_p_with_derivative_f32`.

```fortran
status = rm_orthopoly_jacobi_p_with_derivative(n, alpha, beta, x, c_loc(value), c_loc(derivative), c_loc(detail))
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`alpha`**: the first shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`beta`**: the second shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

### jacobi_p_all

**In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

Fortran name: `rm_orthopoly_jacobi_p_all`. Float version: `rm_orthopoly_jacobi_p_all_f32`.

```fortran
status = rm_orthopoly_jacobi_p_all(alpha, beta, x, c_loc(out), len, c_loc(detail))
```

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`alpha`**: the first shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`beta`**: the second shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

### recurrence_coefficients

**In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

Fortran name: `rm_orthopoly_recurrence_coefficients`. Float version: `rm_orthopoly_recurrence_coefficients_f32`.

```fortran
status = rm_orthopoly_recurrence_coefficients(family, a, b, k, c_loc(alpha), c_loc(beta), c_loc(detail))
```

**Inputs:**

- **`family`**: the family, as a `Family` value (for example `Family::Legendre` or `Family::Jacobi { alpha, beta }`). Its shape parameters have no unit. Laguerre and Jacobi need `alpha` and Jacobi needs `beta`, each finite and greater than -1. Gegenbauer needs `lambda`, finite, greater than -1/2 and not 0.
- **`k`**: the step. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).

**Result:** A pair `(alpha, beta)` of numbers of the same type as the shape parameters of `family`.

### recurrence_table

**In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

Fortran name: `rm_orthopoly_recurrence_table`. Float version: `rm_orthopoly_recurrence_table_f32`.

```fortran
status = rm_orthopoly_recurrence_table(family, a, b, c_loc(alpha), c_loc(beta), len, c_loc(detail))
```

**Inputs:**

- **`family`**: the family, as a `Family` value (for example `Family::Legendre` or `Family::Jacobi { alpha, beta }`). Its shape parameters have no unit. Laguerre and Jacobi need `alpha` and Jacobi needs `beta`, each finite and greater than -1. Gegenbauer needs `lambda`, finite, greater than -1/2 and not 0.
- **`alpha`**: the list that receives the first number of each pair. It must have 1 or more entries, and at most 1,048,577.
- **`beta`**: the list that receives the second number of each pair. It must have the same length as `alpha`.

**Result:** Nothing. On success, `alpha[k]` and `beta[k]` hold the pair for step `k`.

### gauss_legendre

**In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

Fortran name: `rm_orthopoly_gauss_legendre`. Float version: `rm_orthopoly_gauss_legendre_f32`.

```fortran
status = rm_orthopoly_gauss_legendre(c_loc(nodes), c_loc(weights), n, c_loc(detail))
```

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

### gauss_chebyshev_t

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

Fortran name: `rm_orthopoly_gauss_chebyshev_t`. Float version: `rm_orthopoly_gauss_chebyshev_t_f32`.

```fortran
status = rm_orthopoly_gauss_chebyshev_t(c_loc(nodes), c_loc(weights), n, c_loc(detail))
```

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

### gauss_chebyshev_u

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

Fortran name: `rm_orthopoly_gauss_chebyshev_u`. Float version: `rm_orthopoly_gauss_chebyshev_u_f32`.

```fortran
status = rm_orthopoly_gauss_chebyshev_u(c_loc(nodes), c_loc(weights), n, c_loc(detail))
```

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

### gauss_lobatto_legendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

Fortran name: `rm_orthopoly_gauss_lobatto_legendre`. Float version: `rm_orthopoly_gauss_lobatto_legendre_f32`.

```fortran
status = rm_orthopoly_gauss_lobatto_legendre(c_loc(nodes), c_loc(weights), n, c_loc(detail))
```

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. It needs at least 2 nodes.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

### gauss_radau_legendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

Fortran name: `rm_orthopoly_gauss_radau_legendre`. Float version: `rm_orthopoly_gauss_radau_legendre_f32`.

```fortran
status = rm_orthopoly_gauss_radau_legendre(c_loc(nodes), c_loc(weights), n, c_loc(detail))
```

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. One node is allowed.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

### gauss_hermite

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

Fortran name: `rm_orthopoly_gauss_hermite`. Float version: `rm_orthopoly_gauss_hermite_f32`.

```fortran
status = rm_orthopoly_gauss_hermite(c_loc(nodes), c_loc(weights), c_loc(work), n, c_loc(detail))
```

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

### gauss_hermite_e

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

Fortran name: `rm_orthopoly_gauss_hermite_e`. Float version: `rm_orthopoly_gauss_hermite_e_f32`.

```fortran
status = rm_orthopoly_gauss_hermite_e(c_loc(nodes), c_loc(weights), c_loc(work), n, c_loc(detail))
```

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

### gauss_laguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

Fortran name: `rm_orthopoly_gauss_laguerre`. Float version: `rm_orthopoly_gauss_laguerre_f32`.

```fortran
status = rm_orthopoly_gauss_laguerre(c_loc(nodes), c_loc(weights), c_loc(work), n, c_loc(detail))
```

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

### gauss_gen_laguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

Fortran name: `rm_orthopoly_gauss_gen_laguerre`. Float version: `rm_orthopoly_gauss_gen_laguerre_f32`.

```fortran
status = rm_orthopoly_gauss_gen_laguerre(alpha, c_loc(nodes), c_loc(weights), c_loc(work), n, c_loc(detail))
```

**Inputs:**

- **`alpha`**: the shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

### gauss_gegenbauer

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

Fortran name: `rm_orthopoly_gauss_gegenbauer`. Float version: `rm_orthopoly_gauss_gegenbauer_f32`.

```fortran
status = rm_orthopoly_gauss_gegenbauer(lam, c_loc(nodes), c_loc(weights), c_loc(work), n, c_loc(detail))
```

**Inputs:**

- **`lambda`**: the shape parameter. It is a number with no unit. It must be finite, greater than -1/2 and not 0.
- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

### gauss_jacobi

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

Fortran name: `rm_orthopoly_gauss_jacobi`. Float version: `rm_orthopoly_gauss_jacobi_f32`.

```fortran
status = rm_orthopoly_gauss_jacobi(alpha, beta, c_loc(nodes), c_loc(weights), c_loc(work), n, c_loc(detail))
```

**Inputs:**

- **`alpha`**: the first shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`beta`**: the second shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

### gauss_from_recurrence

**In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

Fortran name: `rm_orthopoly_gauss_from_recurrence`. Float version: `rm_orthopoly_gauss_from_recurrence_f32`.

```fortran
status = rm_orthopoly_gauss_from_recurrence(c_loc(alpha), c_loc(beta), c_loc(nodes), c_loc(weights), c_loc(work), n, c_loc(detail))
```

**Inputs:**

- **`alpha`**: the first number of each recurrence pair. It has the unit of your variable. Each entry must be finite.
- **`beta`**: the second number of each recurrence pair. Entry 0 is the total mass; it sets the unit of the weights. Each entry must be finite and greater than 0. Give the monic form, not the orthonormal form.
- **`nodes`**, **`weights`** and **`work`**: lists that the caller makes. All five lists must have the same length, from 1 to 1,048,576. The nodes come out sorted.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

### chebyshev_series

**In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

Fortran name: `rm_orthopoly_chebyshev_series`. Float version: `rm_orthopoly_chebyshev_series_f32`.

```fortran
status = rm_orthopoly_chebyshev_series(c_loc(coeffs), len, x, c_loc(out), c_loc(detail))
```

**Inputs:**

- **`coeffs`**: the factor of each polynomial; entry `k` goes with order `k`. They have the unit of the curve. It must have 1 or more entries. Each entry must be finite.
- **`x`**: the point. It has no unit. It must be finite. The accuracy limits hold for `x` from -1 to 1.

**Result:** The value of the sum, as a number of the same type as `x`.

### legendre_series

**In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

Fortran name: `rm_orthopoly_legendre_series`. Float version: `rm_orthopoly_legendre_series_f32`.

```fortran
status = rm_orthopoly_legendre_series(c_loc(coeffs), len, x, c_loc(out), c_loc(detail))
```

**Inputs:**

- **`coeffs`**: the factor of each polynomial; entry `k` goes with order `k`. They have the unit of the curve. It must have 1 or more entries. Each entry must be finite.
- **`x`**: the point. It has no unit. It must be finite. The accuracy limits hold for `x` from -1 to 1.

**Result:** The value of the sum, as a number of the same type as `x`.

### stieltjes

**In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

Fortran name: `rm_orthopoly_stieltjes`. Float version: `rm_orthopoly_stieltjes_f32`.

```fortran
status = rm_orthopoly_stieltjes(c_loc(nodes), c_loc(weights), n, c_loc(alpha), c_loc(beta), m, c_loc(work), c_loc(detail))
```

**Inputs:**

- **`nodes`**: the points, `N` of them, in the unit of your variable. Each must be finite. `N` is from 1 to 1,048,576.
- **`weights`**: the mass of each point, `N` of them. Each must be finite and greater than 0.
- **`alpha`** and **`beta`**: lists that receive the coefficients. They must have the same length, from 1 up to `N`.
- **`work`**: scratch space of exactly 2 times `N` entries.

**Result:** Nothing. On success, `alpha` and `beta` hold the coefficients. `beta[0]` is the total mass.

### lanczos

**In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

Fortran name: `rm_orthopoly_lanczos`. Float version: `rm_orthopoly_lanczos_f32`.

```fortran
status = rm_orthopoly_lanczos(c_loc(nodes), c_loc(weights), n, c_loc(alpha), c_loc(beta), m, c_loc(work), c_loc(detail))
```

**Inputs:**

- **`nodes`**: the points, `N` of them, in the unit of your variable. Each must be finite. `N` is from 1 to 1,048,576.
- **`weights`**: the mass of each point, `N` of them. Each must be finite and greater than 0.
- **`alpha`** and **`beta`**: lists that receive the coefficients. They must have the same length, from 1 up to `N`.
- **`work`**: scratch space of exactly 2 times `N` entries.

**Result:** Nothing. On success, `alpha` and `beta` hold the coefficients. `beta[0]` is the total mass.

### Family::check

**In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

Fortran name: `rm_orthopoly_family_check`. Float version: `rm_orthopoly_family_check_f32`.

```fortran
status = rm_orthopoly_family_check(family, a, b, c_loc(detail))
```

**Inputs:**

- **`self`**: the family. Shape parameters have no unit. Laguerre and Jacobi need `alpha` greater than -1, and Jacobi needs `beta` greater than -1. Gegenbauer needs `lambda` greater than -1/2 and not 0. All must be finite.

**Result:** Nothing on success.

### Family::support

**In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

Fortran name: `rm_orthopoly_family_support`. Float version: `rm_orthopoly_family_support_f32`.

```fortran
status = rm_orthopoly_family_support(family, a, b, c_loc(lo), c_loc(hi))
```

**Inputs:**

- **`self`**: the family.

**Result:** A pair with the low end and the high end of the range. An end can be infinite.

### Family::is_symmetric

**In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

Fortran name: `rm_orthopoly_family_is_symmetric`. Float version: `rm_orthopoly_family_is_symmetric_f32`.

```fortran
status = rm_orthopoly_family_is_symmetric(family, a, b, c_loc(out))
```

**Inputs:**

- **`self`**: the family.

**Result:** `true` or `false`.

## Functions of the C library that this page does not list

<<<<<<< HEAD
<<<<<<< HEAD
Not in this language: chebyshev_t_u, chebyshev_t_propagate, chebyshev_t_with_derivative_u, chebyshev_t_with_derivative_propagate, chebyshev_u_with_derivative_u, chebyshev_u_with_derivative_propagate, gegenbauer_c_u, gegenbauer_c_propagate, gegenbauer_c_with_derivative_u, gegenbauer_c_with_derivative_propagate, hermite_h_u, hermite_h_propagate, hermite_h_with_derivative_u, hermite_h_with_derivative_propagate, hermite_he_u, hermite_he_propagate, hermite_he_with_derivative_u, hermite_he_with_derivative_propagate, jacobi_p_u, jacobi_p_propagate, jacobi_p_with_derivative_u, jacobi_p_with_derivative_propagate, laguerre_l_u, laguerre_l_propagate, laguerre_l_with_derivative_u, laguerre_l_with_derivative_propagate, gen_laguerre_l_u, gen_laguerre_l_propagate, gen_laguerre_l_with_derivative_u, gen_laguerre_l_with_derivative_propagate, legendre_p_u, legendre_p_propagate, legendre_p_with_derivative_u, legendre_p_with_derivative_propagate, recurrence_coefficients_u, recurrence_coefficients_propagate
=======
Not in this language: chebyshev_t_u, chebyshev_u_u, chebyshev_u_propagate, chebyshev_t_propagate, chebyshev_t_with_derivative_u, chebyshev_t_with_derivative_propagate, chebyshev_u_with_derivative_u, chebyshev_u_with_derivative_propagate, gegenbauer_c_u, gegenbauer_c_propagate, gegenbauer_c_with_derivative_u, gegenbauer_c_with_derivative_propagate, hermite_h_u, hermite_h_propagate, hermite_h_with_derivative_u, hermite_h_with_derivative_propagate, hermite_he_u, hermite_he_propagate, hermite_he_with_derivative_u, hermite_he_with_derivative_propagate, jacobi_p_u, jacobi_p_propagate, jacobi_p_with_derivative_u, jacobi_p_with_derivative_propagate, laguerre_l_u, laguerre_l_propagate, laguerre_l_with_derivative_u, laguerre_l_with_derivative_propagate, gen_laguerre_l_u, gen_laguerre_l_propagate, gen_laguerre_l_with_derivative_u, gen_laguerre_l_with_derivative_propagate, legendre_p_u, legendre_p_propagate, legendre_p_with_derivative_u, legendre_p_with_derivative_propagate
>>>>>>> 2d99e6a967427ffd9138462f42a8a87a5370ba93
=======
Not in this language: chebyshev_t_u, chebyshev_u_u, chebyshev_u_propagate, chebyshev_t_propagate, chebyshev_t_with_derivative_u, chebyshev_t_with_derivative_propagate, chebyshev_u_with_derivative_u, chebyshev_u_with_derivative_propagate, gegenbauer_c_u, gegenbauer_c_propagate, gegenbauer_c_with_derivative_u, gegenbauer_c_with_derivative_propagate, hermite_h_u, hermite_h_propagate, hermite_h_with_derivative_u, hermite_h_with_derivative_propagate, hermite_he_u, hermite_he_propagate, hermite_he_with_derivative_u, hermite_he_with_derivative_propagate, jacobi_p_u, jacobi_p_propagate, jacobi_p_with_derivative_u, jacobi_p_with_derivative_propagate, laguerre_l_u, laguerre_l_propagate, laguerre_l_with_derivative_u, laguerre_l_with_derivative_propagate, gen_laguerre_l_u, gen_laguerre_l_propagate, gen_laguerre_l_with_derivative_u, gen_laguerre_l_with_derivative_propagate, legendre_p_u, legendre_p_propagate, legendre_p_with_derivative_u, legendre_p_with_derivative_propagate, recurrence_coefficients_u, recurrence_coefficients_propagate
>>>>>>> ae2e14e6f6e09fb9d27905c9f5baeee6ab1ef8d3

## Release notes

Version 0.1.1 adds the Fortran module over the C library, with one procedure for each function of the C header, for double and float calculations.

## Source

The source folder is [fortran](https://github.com/ricemath/ricemath-orthopoly/tree/main/fortran).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

