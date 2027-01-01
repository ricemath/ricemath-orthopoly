# ricemathorthopoly

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-orthopoly/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orthopoly/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orthopoly/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orthopoly/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orthopoly/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orthopoly/blob/main/cobol/README.md)

This library does two jobs with special families of curves called orthogonal polynomials. First, it gives you the values of those curves at any point. Second, it gives you short lists of points and factors, called Gauss rules, that find the area under a curve with few computations.

`ricemathorthopoly` is the package of this library for R. It gives the Legendre, Chebyshev, Hermite, Laguerre, Gegenbauer and Jacobi families, and Gauss rules for them. You do not need to know Rust or C. The package calls the C library of this project.

## Install

You need R 4.0 or newer, a C compiler, the header `ricemath_orthopoly.h` and the static library `libricemath_orthopoly_capi.a` of the C library. Build the library with `cargo build --release -p ricemath-orthopoly-capi`. Then tell the installer where the files are, and install the package from the `r` folder:

```sh
export RICEMATH_ORTHOPOLY_INCLUDE=/path/to/capi/include
export RICEMATH_ORTHOPOLY_LIBDIR=/path/to/target/release
R CMD INSTALL r
```

`RICEMATH_ORTHOPOLY_LIBDIR` is the folder that holds `libricemath_orthopoly_capi.so` (and the static library of the same name). The header folder is `capi/include`.

Then add this line to your program:

```r
library(ricemathorthopoly)
```

## Quick start

```r
library(ricemathorthopoly)

print(op_eval("legendre_p", 3, 0.5))
print(op_gauss("legendre", 3)$nodes)
```

Output:

```text
[1] -0.4375
[1] -0.7745967  0.0000000  0.7745967
```

## How to read an error

A call that the C library rejects does not stop R. It signals an R error that you can catch with `tryCatch`. The error has the class `ricemath_orthopoly_error`. Its message holds the name of the status and its number, then the name of the function and the reason. The error also holds the field `status`, the number of the status.

```r
r <- tryCatch(op_eval("legendre_p", 3, NaN), error = function(e) conditionMessage(e))
print(r)
```

A wrong function name, rule name or family name is also an R error. It lists the names that you can use. Pass finite numbers, a whole order of 0 or more and at most `op_max_order()`, and shape parameters in their limits.

## Functions

Each function takes plain R numbers and gives plain R numbers. No value has a unit. The polynomial names are the names used in the other languages: `legendre_p`, `chebyshev_t`, `chebyshev_u`, `hermite_h`, `hermite_he`, `laguerre_l`, `gen_laguerre_l`, `gegenbauer_c` and `jacobi_p`. Shape parameters go in `params`: none for the first six, one (`alpha`) for `gen_laguerre_l` and `gegenbauer_c`, and two (`alpha`, `beta`) for `jacobi_p`.

### `op_eval`

**In plain words:** Tells you the value of the polynomial of order `n` at the point `x`. Use it when you need one value.

**Call:** `op_eval(fn, n, x, params = numeric(0))`

**Inputs:** `fn` is the function name (text). `n` is the order, a whole number from 0 to `op_max_order()`. `x` is the point, a finite number. `params` holds the shape parameters.

**Result:** One number: the value of the polynomial at `x`. It has no unit.

### `op_eval_derivative`

**In plain words:** Tells you the value of the polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero.

**Call:** `op_eval_derivative(fn, n, x, params = numeric(0))`

**Inputs:** The same as `op_eval`.

**Result:** A vector with two named numbers: `value` and `derivative`.

### `op_eval_derivative_propagate`

**In plain words:** Gives the value and slope, their standard deviations and their gradients when the inputs have uncertainty.

**Call:** `op_eval_derivative_propagate(fn, n, x, params = numeric(0), std_x = 0, std_params = rep(0, length(params)), corr = NULL)`

**Inputs:** The polynomial name, order, point and parameters are as for `op_eval`.
Give one standard deviation per parameter in `std_params` and that of the point in `std_x`.
`corr` is a correlation matrix in parameter order followed by `x`; `NULL` means independent inputs.

**Result:** A list with `value` and `derivative`. Each holds `value`, `std_dev`,
`gradient` (named by parameters followed by `x`) and the C `note` code.

The nine C `<name>_with_derivative_propagate` functions use this R name.
The nine `<name>_with_derivative_u` functions use `op_eval_derivative` with measured inputs.
This applies to `legendre_p`, `chebyshev_t`, `chebyshev_u`, `hermite_h`, `hermite_he`,
`laguerre_l`, `gen_laguerre_l`, `gegenbauer_c` and `jacobi_p`.

### `op_eval_all`

**In plain words:** Gives you the values of the polynomial for every order from 0 up to `len` minus one. All values are for the same point `x`. Use it when you need many orders at one point.

**Call:** `op_eval_all(fn, len, x, params = numeric(0))`

**Inputs:** `len` is the number of orders. The other inputs are as for `op_eval`.

**Result:** A vector of `len` numbers.

### Names of the `_all` and `_with_derivative` functions

The C library has a function `<name>_all` and a function `<name>_with_derivative` for each of the nine polynomial functions. R does not have a separate function for each one. `op_eval_all(fn, len, x, params)` is the `<name>_all` function, and `op_eval_derivative(fn, n, x, params)` is the `<name>_with_derivative` function. Give the name in `fn`: `legendre_p`, `chebyshev_t`, `chebyshev_u`, `hermite_h`, `hermite_he`, `laguerre_l`, `gen_laguerre_l`, `gegenbauer_c` or `jacobi_p`. Both functions check their results against the reference transcript in `r/tests/testthat/test-replay.R`, and `test-errors.R` tests invalid input.

### chebyshev_t_all

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

R name: `op_eval_all("chebyshev_t", len, x, params)`.

### chebyshev_t_with_derivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

R name: `op_eval_derivative("chebyshev_t", n, x, params)`.

### chebyshev_t_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `chebyshev_t_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

R name: `op_eval_derivative_propagate("chebyshev_t", n, x, params, std_x, std_params, corr)`.

### chebyshev_t_with_derivative_u

**In plain words:** Tells you the value and the slope of `chebyshev_t_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

R name: `op_eval_derivative("chebyshev_t", n, x, params) with measured inputs`.

### chebyshev_u_all

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

R name: `op_eval_all("chebyshev_u", len, x, params)`.

### chebyshev_u_with_derivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

R name: `op_eval_derivative("chebyshev_u", n, x, params)`.

### chebyshev_u_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `chebyshev_u_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

R name: `op_eval_derivative_propagate("chebyshev_u", n, x, params, std_x, std_params, corr)`.

### chebyshev_u_with_derivative_u

**In plain words:** Tells you the value and the slope of `chebyshev_u_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

R name: `op_eval_derivative("chebyshev_u", n, x, params) with measured inputs`.

### gegenbauer_c_all

**In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

R name: `op_eval_all("gegenbauer_c", len, x, params)`.

### gegenbauer_c_with_derivative

**In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

R name: `op_eval_derivative("gegenbauer_c", n, x, params)`.

### gegenbauer_c_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `gegenbauer_c_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

R name: `op_eval_derivative_propagate("gegenbauer_c", n, x, params, std_x, std_params, corr)`.

### gegenbauer_c_with_derivative_u

**In plain words:** Tells you the value and the slope of `gegenbauer_c_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

R name: `op_eval_derivative("gegenbauer_c", n, x, params) with measured inputs`.

### gen_laguerre_l_all

**In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

R name: `op_eval_all("gen_laguerre_l", len, x, params)`.

### gen_laguerre_l_with_derivative

**In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

R name: `op_eval_derivative("gen_laguerre_l", n, x, params)`.

### gen_laguerre_l_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `gen_laguerre_l_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

R name: `op_eval_derivative_propagate("gen_laguerre_l", n, x, params, std_x, std_params, corr)`.

### gen_laguerre_l_with_derivative_u

**In plain words:** Tells you the value and the slope of `gen_laguerre_l_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

R name: `op_eval_derivative("gen_laguerre_l", n, x, params) with measured inputs`.

### hermite_h_all

**In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

R name: `op_eval_all("hermite_h", len, x, params)`.

### hermite_h_with_derivative

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

R name: `op_eval_derivative("hermite_h", n, x, params)`.

### hermite_h_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `hermite_h_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

R name: `op_eval_derivative_propagate("hermite_h", n, x, params, std_x, std_params, corr)`.

### hermite_h_with_derivative_u

**In plain words:** Tells you the value and the slope of `hermite_h_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

R name: `op_eval_derivative("hermite_h", n, x, params) with measured inputs`.

### hermite_he_all

**In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

R name: `op_eval_all("hermite_he", len, x, params)`.

### hermite_he_with_derivative

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

R name: `op_eval_derivative("hermite_he", n, x, params)`.

### hermite_he_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `hermite_he_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

R name: `op_eval_derivative_propagate("hermite_he", n, x, params, std_x, std_params, corr)`.

### hermite_he_with_derivative_u

**In plain words:** Tells you the value and the slope of `hermite_he_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

R name: `op_eval_derivative("hermite_he", n, x, params) with measured inputs`.

### jacobi_p_all

**In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

R name: `op_eval_all("jacobi_p", len, x, params)`.

### jacobi_p_with_derivative

**In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

R name: `op_eval_derivative("jacobi_p", n, x, params)`.

### jacobi_p_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `jacobi_p_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

R name: `op_eval_derivative_propagate("jacobi_p", n, x, params, std_x, std_params, corr)`.

### jacobi_p_with_derivative_u

**In plain words:** Tells you the value and the slope of `jacobi_p_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

R name: `op_eval_derivative("jacobi_p", n, x, params) with measured inputs`.

### laguerre_l_all

**In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

R name: `op_eval_all("laguerre_l", len, x, params)`.

### laguerre_l_with_derivative

**In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

R name: `op_eval_derivative("laguerre_l", n, x, params)`.

### laguerre_l_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `laguerre_l_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

R name: `op_eval_derivative_propagate("laguerre_l", n, x, params, std_x, std_params, corr)`.

### laguerre_l_with_derivative_u

**In plain words:** Tells you the value and the slope of `laguerre_l_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

R name: `op_eval_derivative("laguerre_l", n, x, params) with measured inputs`.

### legendre_p_with_derivative

**In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

R name: `op_eval_derivative("legendre_p", n, x, params)`.

### legendre_p_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `legendre_p_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

R name: `op_eval_derivative_propagate("legendre_p", n, x, params, std_x, std_params, corr)`.

### legendre_p_with_derivative_u

**In plain words:** Tells you the value and the slope of `legendre_p_with_derivative` for inputs with an uncertainty, together with the uncertainty of the result. Use it when each input is a measured number; the plain call stays the right choice when it is not.

R name: `op_eval_derivative("legendre_p", n, x, params) with measured inputs`.

### `op_series`

**In plain words:** Tells you the value at `x` of a sum of Chebyshev or Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

**Call:** `op_series(kind = c("chebyshev", "legendre"), coeffs, x)`

**Inputs:** `kind` is the family. `coeffs` is the vector of factors, from order 0. `x` is a finite number.

**Result:** One number.

### `op_gauss`

**In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function. Use it when you need an area under a curve and each computation of the curve is costly.

**Call:** `op_gauss(rule, n, params = numeric(0))`

**Inputs:** `rule` is one of `legendre`, `chebyshev_t`, `chebyshev_u`, `lobatto_legendre`, `radau_legendre`, `hermite`, `hermite_e`, `laguerre`, `gen_laguerre`, `gegenbauer` and `jacobi`. `n` is the number of nodes. `params` holds the shape parameters.

**Result:** A list with `nodes` and `weights`, two vectors of `n` numbers.

### `op_gauss_from_recurrence`

**In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

**Call:** `op_gauss_from_recurrence(alpha, beta)`

**Inputs:** `alpha` and `beta` are the monic recurrence vectors.

**Result:** A list with `nodes` and `weights`.

### `op_recurrence`

**In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

**Call:** `op_recurrence(family, k, a = 0, b = 0)`

**Inputs:** `family` is one of `legendre`, `chebyshev_t`, `chebyshev_u`, `hermite_h`, `hermite_he`, `laguerre`, `gegenbauer` and `jacobi`. `k` is the order. `a` and `b` are the shape parameters.

**Result:** A vector with two named numbers: `alpha` and `beta`.

### recurrence_coefficients_u

**In plain words:** Tells you the two recurrence numbers `alpha_k` and `beta_k` of `recurrence_coefficients` for family parameters with an uncertainty, together with the uncertainty of each result. Use it when a parameter of the family is a measured number.

R name: `op_recurrence_coefficients_u`.

### recurrence_coefficients_propagate

**In plain words:** Tells you `alpha_k` and `beta_k` with their uncertainty and the full gradient. Use it when the two family parameters are correlated or when you need the partial derivatives.

R name: `op_recurrence_coefficients_propagate`.

**Call:** `op_recurrence_coefficients_u(family, k, a = 0, b = 0)` and `op_recurrence_coefficients_propagate(family, k, a = 0, b = 0, std_a = 0, std_b = 0, corr = NULL)`

**Inputs:** `op_recurrence_coefficients_u` takes `a` and `b` as plain numbers or as measured (S3 `uncertain`) objects. `op_recurrence_coefficients_propagate` takes plain numbers with their standard deviations and an optional 2 by 2 correlation matrix.

**Result:** A list with `alpha` and `beta`. For `op_recurrence_coefficients_propagate` each has `value`, `std_dev`, `gradient` (the partial derivatives over `a` and `b`) and `note`. An invalid standard deviation raises the error class `ricemath_orthopoly_bad_std_dev`.


### `op_family_check`

**In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

**Call:** `op_family_check(family, a = 0, b = 0)`

**Result:** `TRUE` when they are allowed. Otherwise an R error.

### `op_family_support`

**In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

**Call:** `op_family_support(family, a = 0, b = 0)`

**Result:** A vector with two named numbers: `lo` and `hi`.

### `op_family_is_symmetric`

**In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

**Call:** `op_family_is_symmetric(family, a = 0, b = 0)`

**Result:** `TRUE` or `FALSE`.

### `op_recurrence_table`

**In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

**Call:** `op_recurrence_table(family, len, a = 0, b = 0)`

**Inputs:** `family`, `a` and `b` are the same as for `op_recurrence`. They have no unit. `len` is the number of pairs, from 1 up to `op_max_order()` plus one.

**Result:** A list with `alpha` and `beta`. Entry `k` (starting at 1 in R) is the pair for step `k - 1`. The numbers have no unit.

### `op_stieltjes`

**In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

**Call:** `op_stieltjes(nodes, weights, m = length(nodes))`

**Inputs:** `nodes` are the points, in the unit of your variable. `weights` are the masses. Both vectors have the same length, from 1 to `op_max_order()`. `m` is how many pairs you want, from 1 up to that length.

**Result:** A list with `alpha` and `beta`. The numbers have no unit. `beta[1]` is the total mass.

### `op_lanczos`

**In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

**Call:** `op_lanczos(nodes, weights, m = length(nodes))`

**Inputs:** The same as `op_stieltjes`.

**Result:** A list with `alpha` and `beta`, the same shape as `op_stieltjes`.

### `op_version`, `op_max_order` and `op_status_name`

`op_version()` gives the version of the C library as text. `op_max_order()` gives the largest order, 1,048,576. `op_status_name(status)` gives the name of a status number.

Not in this language: legendre_p, legendre_p_all, chebyshev_t, chebyshev_u, hermite_h, hermite_he, laguerre_l, gen_laguerre_l, gegenbauer_c, jacobi_p, recurrence_coefficients, recurrence_table, gauss_legendre, gauss_chebyshev_t, gauss_chebyshev_u, gauss_lobatto_legendre, gauss_radau_legendre, gauss_hermite, gauss_hermite_e, gauss_laguerre, gauss_gen_laguerre, gauss_gegenbauer, gauss_jacobi, gauss_from_recurrence, chebyshev_series, legendre_series, stieltjes, lanczos, Family::check, Family::support, Family::is_symmetric.

C names ending in `_ratio` or `_i64` whose plain C function exists may
have no binding here: the forms of this language come with its own task.
Existing bindings remain available.

In R, the functions with the prefix `op_` above cover these.

Not in this language: chebyshev_t_u, chebyshev_u_u, chebyshev_u_propagate, chebyshev_t_propagate, gegenbauer_c_u, gegenbauer_c_propagate, hermite_h_u, hermite_h_propagate, hermite_he_u, hermite_he_propagate, jacobi_p_u, jacobi_p_propagate, laguerre_l_u, laguerre_l_propagate, gen_laguerre_l_u, gen_laguerre_l_propagate, legendre_p_u, legendre_p_propagate.

Associated Legendre functions, spherical harmonics and Zernike polynomials: the R package does not have them yet. The C library, C#, Java, Python and Fortran have them. The R wrappers need new C glue code and tests, and these are planned as a follow-up.

Not in this language: assoc_legendre_p, assoc_legendre_p_with_dtheta, assoc_legendre_p_all, assoc_legendre_p_orthonormal, assoc_legendre_p_orthonormal_with_dtheta, assoc_legendre_p_orthonormal_all, assoc_legendre_p_schmidt, assoc_legendre_p <<cut 380 chars by kit>>

## Measured inputs (uncertainty)

This section is separate from the plain calls above. You do not need it to use the package.

An input of an in-scope function may also be an S3 object of class `uncertain` that has the accessors `nominal()` and `std_dev()`. The function keeps its name. A measured call does not take a batch (`op_eval_all`).

Side by side:

```r
nominal <- function(x) as.numeric(x)
std_dev <- function(x) attr(x, "sd")
x <- structure(0.3, sd = 0.01, class = "uncertain")

plain <- op_eval("legendre_p", 3, 0.3)
measured <- op_eval("legendre_p", 3, x)
print(c(plain = plain, measured = as.numeric(measured)))
```

- Plain calls do not change: the types, the errors and the result bits are the same, and no uncertainty code is run.
- A rejected measured call signals the error class of the binding with the input name. Near a corner or an input limit, the result comes with a `near_limit` warning.

## Release notes

### R 0.1.0

- First release of the package `ricemathorthopoly` for R. It calls the C library, so it gives the same results as the Rust crate.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-orthopoly/blob/main/CHANGELOG.md).

## Source

The source of this package is in the folder [r](https://github.com/ricemath/ricemath-orthopoly/tree/main/r).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-orthopoly/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
