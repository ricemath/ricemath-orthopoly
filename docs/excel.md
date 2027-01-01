# ricemath-orthopoly, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-orthopoly/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orthopoly/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orthopoly/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orthopoly/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orthopoly/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orthopoly/blob/main/cobol/README.md)

This library does two jobs with special families of curves called orthogonal polynomials. First, it gives you the values of those curves at any point. Second, it gives you short lists of points and factors, called Gauss rules, to find the area under a curve. Engineers, scientists and data analysts use it when they must integrate or fit a smooth curve and do not want to compute it at thousands of points. For example, suppose each computation of your curve takes a long time. A Gauss rule with 5 points lets you compute the curve only 5 times, multiply each result by its factor and add them. For a smooth curve, the sum is very close to the true area. The library works on small devices, makes no memory requests and gives the same result on every platform.

This page is for people who use the library from Excel. Every function is a worksheet formula in the namespace `ORTHOPOLY`. A cell calls it as `=ORTHOPOLY.<NAME>(...)`, for example `=ORTHOPOLY.LEGENDRE_P(3, 0.3)`.

## Install

Build the add-in from a copy of the repository. There are two routes to the same formulas:

- **Office add-in** (folder `excel/`). It runs in Excel on the web, on Mac and on Windows. It needs a small web server on your own computer for its files. Choose it when you do not use Windows, or when you want the same add-in everywhere.
- **XLL add-in** (folder `excel-xll/`). It is a native file for 64-bit Excel on Windows only. It needs no web server and it is faster on large sheets, because each call goes directly to native code. It is not signed, so Windows asks you to unblock it. Its install steps and technical text are on the page [docs/excel-xll.md](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel-xll.md).

Both routes use the same names, `ORTHOPOLY.<NAME>`. Load only one route in Excel at a time. This page describes the formulas of both routes.

Needs for the Office add-in: a Rust toolchain with the target `wasm32-unknown-unknown`, Node.js 22.6 or newer, and a copy of this repository. Steps, from the repository root:

1. Build the WebAssembly module as in [docs/wasm.md](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/wasm.md) and copy it to `target/wasm/ricemath_orthopoly_wasm.wasm`.
2. Build the add-in. The output holds the compiled scripts, `functions.html`, `functions.json`, `manifest.xml`, the wrapper and the module:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` over HTTPS on `localhost:3000` with a certificate that the computer trusts.
4. In Excel, select Insert > Add-ins > Upload My Add-in, and select `target/excel/dist/excel/manifest.xml`.

There is no import line. After step 4, type a formula in a cell.

## Quick start

A formula that gives a result. Type it in cell A1. Excel shows the value in the cell:

```excel
=ORTHOPOLY.LEGENDRE_P(3, 0.3)
```

```text
-0.3825
```

A formula that gives an error. The degree `-1` is not allowed, so the cell shows `#NUM!`. The hover message says which argument is wrong:

```excel
=ORTHOPOLY.LEGENDRE_P(-1, 0.3)
```

```text
#NUM!  (hover: n: must be an integer in 0..MAX_ORDER)
```

```excel
=ORTHOPOLY.GAUSS_LEGENDRE(A1:A2, B1:B3)
```

```text
#VALUE!  (hover: weights: ranges differ in size)
```

Second example: the two ranges have different sizes (2 cells and 3 cells), so the cell shows `#VALUE!`.

## Functions

All arguments and results are double-precision numbers (`f64`). All quantities are dimensionless. `MAX_ORDER` is the degree limit of the library: 1,048,576. A range argument gives its size to the call. Its cell count, counted row by row, is the number of degrees, points or coefficients. The cell values of a range are not read, unless the text says so. A range result spills into the cells below and to the right of the formula.

The table lists every function. Select a name to go to its section. Each section is named by the name of the function in the library; the formula name is in the **Call** line.

| Excel name | Result | What it does |
|---|---|---|
| [`ORTHOPOLY.CHEBYSHEV_T`](#chebyshev_t) | number | Evaluate the Chebyshev polynomial of the first kind. |
| [`ORTHOPOLY.CHEBYSHEV_T_WITH_DERIVATIVE`](#chebyshev_t_with_derivative) | range (spills) | Evaluate the first-kind polynomial and its derivative with respect to x. |
| [`ORTHOPOLY.CHEBYSHEV_T_ALL`](#chebyshev_t_all) | range (spills) | Evaluate consecutive first-kind degrees using the range size. |
| [`ORTHOPOLY.CHEBYSHEV_U`](#chebyshev_u) | number | Evaluate the Chebyshev polynomial of the second kind. |
| [`ORTHOPOLY.CHEBYSHEV_U_WITH_DERIVATIVE`](#chebyshev_u_with_derivative) | range (spills) | Evaluate the second-kind polynomial and its derivative with respect to x. |
| [`ORTHOPOLY.CHEBYSHEV_U_ALL`](#chebyshev_u_all) | range (spills) | Evaluate consecutive second-kind degrees using the range size. |
| [`ORTHOPOLY.GAUSS_CHEBYSHEV_T`](#gauss_chebyshev_t) | range (spills) | Build the Gauss-Chebyshev first-kind rule with as many points as the range has cells. |
| [`ORTHOPOLY.GAUSS_CHEBYSHEV_U`](#gauss_chebyshev_u) | range (spills) | Build the Gauss-Chebyshev second-kind rule with as many points as the range has cells. |
| [`ORTHOPOLY.STIELTJES`](#stieltjes) | range (spills) | Rebuild recurrence coefficients of a discrete measure by the Stieltjes procedure. |
| [`ORTHOPOLY.LANCZOS`](#lanczos) | range (spills) | Rebuild recurrence coefficients of a discrete measure by the Lanczos procedure. |
| [`ORTHOPOLY.GEGENBAUER_C`](#gegenbauer_c) | number | Evaluate the Gegenbauer polynomial. |
| [`ORTHOPOLY.GEGENBAUER_C_WITH_DERIVATIVE`](#gegenbauer_c_with_derivative) | range (spills) | Evaluate the Gegenbauer polynomial and its derivative with respect to x. |
| [`ORTHOPOLY.GEGENBAUER_C_ALL`](#gegenbauer_c_all) | range (spills) | Evaluate consecutive Gegenbauer degrees using the range size. |
| [`ORTHOPOLY.GAUSS_FROM_RECURRENCE`](#gauss_from_recurrence) | range (spills) | Build a Gauss rule from recurrence coefficients by the Golub-Welsch method. |
| [`ORTHOPOLY.HERMITE_H`](#hermite_h) | number | Evaluate the physicists' Hermite polynomial H_n. |
| [`ORTHOPOLY.HERMITE_H_WITH_DERIVATIVE`](#hermite_h_with_derivative) | range (spills) | Evaluate H_n and its derivative with respect to x. |
| [`ORTHOPOLY.HERMITE_H_ALL`](#hermite_h_all) | range (spills) | Evaluate consecutive physicists' Hermite degrees using the range size. |
| [`ORTHOPOLY.HERMITE_HE`](#hermite_he) | number | Evaluate the probabilists' Hermite polynomial He_n. |
| [`ORTHOPOLY.HERMITE_HE_WITH_DERIVATIVE`](#hermite_he_with_derivative) | range (spills) | Evaluate He_n and its derivative with respect to x. |
| [`ORTHOPOLY.HERMITE_HE_ALL`](#hermite_he_all) | range (spills) | Evaluate consecutive probabilists' Hermite degrees using the range size. |
| [`ORTHOPOLY.JACOBI_P`](#jacobi_p) | number | Evaluate the Jacobi polynomial. |
| [`ORTHOPOLY.JACOBI_P_WITH_DERIVATIVE`](#jacobi_p_with_derivative) | range (spills) | Evaluate the Jacobi polynomial and its derivative with respect to x. |
| [`ORTHOPOLY.JACOBI_P_ALL`](#jacobi_p_all) | range (spills) | Evaluate consecutive Jacobi degrees using the range size. |
| [`ORTHOPOLY.LAGUERRE_L`](#laguerre_l) | number | Evaluate the Laguerre polynomial L_n. |
| [`ORTHOPOLY.LAGUERRE_L_WITH_DERIVATIVE`](#laguerre_l_with_derivative) | range (spills) | Evaluate L_n and its derivative with respect to x. |
| [`ORTHOPOLY.LAGUERRE_L_ALL`](#laguerre_l_all) | range (spills) | Evaluate consecutive Laguerre degrees using the range size. |
| [`ORTHOPOLY.GEN_LAGUERRE_L`](#gen_laguerre_l) | number | Evaluate the generalized Laguerre polynomial. |
| [`ORTHOPOLY.GEN_LAGUERRE_L_WITH_DERIVATIVE`](#gen_laguerre_l_with_derivative) | range (spills) | Evaluate the generalized Laguerre polynomial and its derivative with respect to x. |
| [`ORTHOPOLY.GEN_LAGUERRE_L_ALL`](#gen_laguerre_l_all) | range (spills) | Evaluate consecutive generalized Laguerre degrees using the range size. |
| [`ORTHOPOLY.LEGENDRE_P`](#legendre_p) | number | Evaluate the Legendre polynomial. |
| [`ORTHOPOLY.LEGENDRE_P_WITH_DERIVATIVE`](#legendre_p_with_derivative) | range (spills) | Evaluate the Legendre polynomial and its derivative with respect to x. |
| [`ORTHOPOLY.LEGENDRE_P_ALL`](#legendre_p_all) | range (spills) | Evaluate consecutive Legendre degrees using the range size. |
| [`ORTHOPOLY.GAUSS_LEGENDRE`](#gauss_legendre) | range (spills) | Build the Gauss-Legendre rule with as many points as the range has cells. |
| [`ORTHOPOLY.GAUSS_LOBATTO_LEGENDRE`](#gauss_lobatto_legendre) | range (spills) | Build the Gauss-Lobatto-Legendre rule with as many points as the range has cells. |
| [`ORTHOPOLY.GAUSS_RADAU_LEGENDRE`](#gauss_radau_legendre) | range (spills) | Build the Gauss-Radau-Legendre rule with as many points as the range has cells. |
| [`ORTHOPOLY.FAMILY_CHECK`](#family_check) | number | Check the shape parameters of a family. |
| [`ORTHOPOLY.FAMILY_IS_SYMMETRIC`](#family_is_symmetric) | number | Report whether the weight is symmetric about zero. |
| [`ORTHOPOLY.RECURRENCE_COEFFICIENTS`](#recurrence_coefficients) | range (spills) | Give the monic recurrence coefficients of one orthogonal family. |
| [`ORTHOPOLY.RECURRENCE_TABLE`](#recurrence_table) | range (spills) | Give the monic recurrence coefficients of one family for indices 0 to the range size minus one. |
| [`ORTHOPOLY.GAUSS_HERMITE`](#gauss_hermite) | range (spills) | Build the Gauss-Hermite rule (weight exp(-x^2)) with as many points as the range has cells. |
| [`ORTHOPOLY.GAUSS_HERMITE_E`](#gauss_hermite_e) | range (spills) | Build the probabilists' Gauss-Hermite rule with as many points as the range has cells. |
| [`ORTHOPOLY.GAUSS_LAGUERRE`](#gauss_laguerre) | range (spills) | Build the Gauss-Laguerre rule with as many points as the range has cells. |
| [`ORTHOPOLY.GAUSS_GEN_LAGUERRE`](#gauss_gen_laguerre) | range (spills) | Build the generalized Gauss-Laguerre rule with as many points as the range has cells. |
| [`ORTHOPOLY.GAUSS_GEGENBAUER`](#gauss_gegenbauer) | range (spills) | Build the Gauss-Gegenbauer rule with as many points as the range has cells. |
| [`ORTHOPOLY.GAUSS_JACOBI`](#gauss_jacobi) | range (spills) | Build the Gauss-Jacobi rule with as many points as the range has cells. |
| [`ORTHOPOLY.CHEBYSHEV_SERIES`](#chebyshev_series) | number | Sum a Chebyshev series. |
| [`ORTHOPOLY.LEGENDRE_SERIES`](#legendre_series) | number | Sum a Legendre series. |
| [`ORTHOPOLY.ASSOC_LEGENDRE_P`](#assoc_legendre_p) | number | Evaluate the Associated Legendre function at one point. |
| [`ORTHOPOLY.ASSOC_LEGENDRE_P_WITH_DTHETA`](#assoc_legendre_p_with_dtheta) | range (spills) | Evaluate the Associated Legendre function and its derivative with respect to theta. |
| [`ORTHOPOLY.ASSOC_LEGENDRE_P_ALL`](#assoc_legendre_p_all) | range (spills) | Evaluate the Associated Legendre function for every degree and order up to lmax. |
| [`ORTHOPOLY.ASSOC_LEGENDRE_P_ORTHONORMAL`](#assoc_legendre_p_orthonormal) | number | Evaluate the orthonormal associated Legendre function at one point. |
| [`ORTHOPOLY.ASSOC_LEGENDRE_P_ORTHONORMAL_WITH_DTHETA`](#assoc_legendre_p_orthonormal_with_dtheta) | range (spills) | Evaluate the orthonormal associated Legendre function and its derivative with respect to theta. |
| [`ORTHOPOLY.ASSOC_LEGENDRE_P_ORTHONORMAL_ALL`](#assoc_legendre_p_orthonormal_all) | range (spills) | Evaluate the orthonormal associated Legendre function for every degree and order up to lmax. |
| [`ORTHOPOLY.ASSOC_LEGENDRE_P_SCHMIDT`](#assoc_legendre_p_schmidt) | number | Evaluate the Schmidt semi-normalised associated Legendre function at one point. |
| [`ORTHOPOLY.ASSOC_LEGENDRE_P_SCHMIDT_WITH_DTHETA`](#assoc_legendre_p_schmidt_with_dtheta) | range (spills) | Evaluate the Schmidt semi-normalised associated Legendre function and its derivative with respect to theta. |
| [`ORTHOPOLY.ASSOC_LEGENDRE_P_SCHMIDT_ALL`](#assoc_legendre_p_schmidt_all) | range (spills) | Evaluate the Schmidt semi-normalised associated Legendre function for every degree and order up to lmax. |
| [`ORTHOPOLY.COMPLEX_SPHERICAL_HARMONIC`](#complex_spherical_harmonic) | range (spills) | Evaluate the complex spherical harmonic at colatitude theta and azimuth phi. |
| [`ORTHOPOLY.REAL_SPHERICAL_HARMONIC`](#real_spherical_harmonic) | number | Evaluate the real spherical harmonic at colatitude theta and azimuth phi. |
| [`ORTHOPOLY.ZERNIKE_RADIAL`](#zernike_radial) | number | Evaluate the Zernike radial polynomial. |
| [`ORTHOPOLY.ZERNIKE_RADIAL_WITH_DERIVATIVE`](#zernike_radial_with_derivative) | range (spills) | Evaluate the Zernike radial polynomial and its derivative with respect to rho. |
| [`ORTHOPOLY.ZERNIKE`](#zernike) | number | Evaluate one Zernike polynomial in polar coordinates. |
| [`ORTHOPOLY.ZERNIKE_WITH_GRADIENT`](#zernike_with_gradient) | range (spills) | Evaluate one Zernike polynomial and its gradient at a point of the unit disc. |
| [`ORTHOPOLY.ZERNIKE_WAVEFRONT`](#zernike_wavefront) | number | Sum a Zernike wavefront in polar coordinates. |
| [`ORTHOPOLY.ZERNIKE_WAVEFRONT_WITH_GRADIENT`](#zernike_wavefront_with_gradient) | range (spills) | Sum a Zernike wavefront and its gradient at a point of the unit disc. |
| [`ORTHOPOLY.ZERNIKE_FIT`](#zernike_fit) | range (spills) | Fit Zernike coefficients to wavefront samples by least squares. |
| [`ORTHOPOLY.ZERNIKE_RMS`](#zernike_rms) | number | Give the root mean square of the wavefront without the piston term from the coefficients. |
| [`ORTHOPOLY.ZERNIKE_RMS_TOTAL`](#zernike_rms_total) | number | Give the root mean square of the whole wavefront from the coefficients. |
| [`ORTHOPOLY.ZERNIKE_OSA_TO_NM`](#zernike_osa_to_nm) | range (spills) | Convert an OSA/ANSI index to the radial and azimuthal orders. |
| [`ORTHOPOLY.ZERNIKE_NOLL_TO_NM`](#zernike_noll_to_nm) | range (spills) | Convert a Noll index to the radial and azimuthal orders. |
| [`ORTHOPOLY.ZERNIKE_NM_TO_OSA`](#zernike_nm_to_osa) | number | Convert the orders n and m to the OSA/ANSI index. |
| [`ORTHOPOLY.ZERNIKE_NM_TO_NOLL`](#zernike_nm_to_noll) | number | Convert the orders n and m to the Noll index. |

Not in this language: Family::check, Family::support, Family::is_symmetric, zernike_fit_work_len

The work length of `zernike_fit` is a buffer size for the C interface. `ZERNIKE_FIT` makes its own work memory, so a sheet needs no such function.

### chebyshev_t

- **In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

- **Call:** `=ORTHOPOLY.CHEBYSHEV_T(n, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer degree, 0..MAX_ORDER. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; outside [-1, 1] overflow is possible. |

- **Result:** A single number. Dimensionless polynomial value.
- **Errors:**
  - `#NUM!` when `n` is negative, not a whole number or above `MAX_ORDER` (1,048,576). Give a whole number from 0 to `MAX_ORDER`.
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
- **Example:**

```excel
=ORTHOPOLY.CHEBYSHEV_T(7, 0.3)
```

```text
-0.8461632
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### chebyshev_t_with_derivative

- **In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `=ORTHOPOLY.CHEBYSHEV_T_WITH_DERIVATIVE(n, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer degree, 0..MAX_ORDER. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; outside [-1, 1] overflow is possible. |

- **Result:** A range that spills into the cells below and to the right. One dimensionless row in field order: value, derivative.
- **Errors:**
  - `#NUM!` when `n` is negative, not a whole number or above `MAX_ORDER` (1,048,576). Give a whole number from 0 to `MAX_ORDER`.
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
- **Example:**

```excel
=ORTHOPOLY.CHEBYSHEV_T_WITH_DERIVATIVE(7, 0.3)
```

```text
spills 1 rows:
-0.8461632  3.910592
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### chebyshev_t_all

- **In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `=ORTHOPOLY.CHEBYSHEV_T_ALL(x, out)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; outside [-1, 1] overflow is possible. |
| `out` | range of cells | none (dimensionless) | Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row. |

- **Result:** A range that spills into the cells below and to the right. Dimensionless column of values for degrees 0..cell count minus one.
- **Errors:**
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
- **Example:**

```excel
=ORTHOPOLY.CHEBYSHEV_T_ALL(0.3, A1:A4)
```

```text
spills 4 rows:
1
0.3
-0.82
-0.792
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### chebyshev_u

- **In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

- **Call:** `=ORTHOPOLY.CHEBYSHEV_U(n, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer degree, 0..MAX_ORDER. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; outside [-1, 1] overflow is possible. |

- **Result:** A single number. Dimensionless polynomial value.
- **Errors:**
  - `#NUM!` when `n` is negative, not a whole number or above `MAX_ORDER` (1,048,576). Give a whole number from 0 to `MAX_ORDER`.
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
- **Example:**

```excel
=ORTHOPOLY.CHEBYSHEV_U(4, 0.3)
```

```text
0.0496
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### chebyshev_u_with_derivative

- **In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `=ORTHOPOLY.CHEBYSHEV_U_WITH_DERIVATIVE(n, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer degree, 0..MAX_ORDER. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; outside [-1, 1] overflow is possible. |

- **Result:** A range that spills into the cells below and to the right. One dimensionless row in field order: value, derivative.
- **Errors:**
  - `#NUM!` when `n` is negative, not a whole number or above `MAX_ORDER` (1,048,576). Give a whole number from 0 to `MAX_ORDER`.
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
- **Example:**

```excel
=ORTHOPOLY.CHEBYSHEV_U_WITH_DERIVATIVE(4, 0.3)
```

```text
spills 1 rows:
0.0496  -5.472
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### chebyshev_u_all

- **In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `=ORTHOPOLY.CHEBYSHEV_U_ALL(x, out)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; outside [-1, 1] overflow is possible. |
| `out` | range of cells | none (dimensionless) | Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row. |

- **Result:** A range that spills into the cells below and to the right. Dimensionless column of values for degrees 0..cell count minus one.
- **Errors:**
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
- **Example:**

```excel
=ORTHOPOLY.CHEBYSHEV_U_ALL(0.3, A1:A4)
```

```text
spills 4 rows:
1
0.6
-0.64
-0.984
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### gauss_chebyshev_t

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

- **Call:** `=ORTHOPOLY.GAUSS_CHEBYSHEV_T(nodes, weights)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `nodes` | range of cells | none (dimensionless) | Dimensionless range for the nodes; its cell count is the rule size. |
| `weights` | range of cells | none (dimensionless) | Dimensionless range for the weights; same cell count as nodes. |

- **Result:** A range that spills into the cells below and to the right. Two dimensionless columns in field order: nodes, weights.
- **Errors:**
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
  - `#NUM!` when the iteration does not converge. Use fewer points.
- **Example:**

```excel
=ORTHOPOLY.GAUSS_CHEBYSHEV_T(A1:A3, B1:B3)
```

```text
spills 3 rows:
-0.866025403784  1.0471975512
0  1.0471975512
0.866025403784  1.0471975512
```

- **Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### gauss_chebyshev_u

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

- **Call:** `=ORTHOPOLY.GAUSS_CHEBYSHEV_U(nodes, weights)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `nodes` | range of cells | none (dimensionless) | Dimensionless range for the nodes; its cell count is the rule size. |
| `weights` | range of cells | none (dimensionless) | Dimensionless range for the weights; same cell count as nodes. |

- **Result:** A range that spills into the cells below and to the right. Two dimensionless columns in field order: nodes, weights.
- **Errors:**
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
  - `#NUM!` when the iteration does not converge. Use fewer points.
- **Example:**

```excel
=ORTHOPOLY.GAUSS_CHEBYSHEV_U(A1:A3, B1:B3)
```

```text
spills 3 rows:
-0.707106781187  0.392699081699
0  0.785398163397
0.707106781187  0.392699081699
```

- **Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### stieltjes

- **In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

- **Call:** `=ORTHOPOLY.STIELTJES(nodes, weights, alpha, beta, work)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `nodes` | range of cells | none (dimensionless) | Dimensionless range of the support points of the measure. |
| `weights` | range of cells | none (dimensionless) | Dimensionless range of the point weights; same cell count as nodes. |
| `alpha` | range of cells | none (dimensionless) | Dimensionless range for the alpha coefficients; its cell count is the output size. |
| `beta` | range of cells | none (dimensionless) | Dimensionless range for the beta coefficients; same cell count as alpha. |
| `work` | range of cells | none (dimensionless) | Unused scratch range, kept for the Rust argument list. |

- **Result:** A range that spills into the cells below and to the right. Two dimensionless columns in field order: alpha, beta.
- **Errors:**
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
  - `#NUM!` when the iteration does not converge. Use fewer points.
- **Example:**

```excel
=ORTHOPOLY.STIELTJES({0; 1; 2; 3}, {1; 1; 1; 1}, A1:A3, B1:B3, C1:C3)
```

```text
spills 3 rows:
1.5  4
1.5  1.25
1.5  0.8
```

- **Method:** It builds each polynomial from the two before it and measures its size with the weights (the discrete Stieltjes procedure).

### lanczos

- **In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

- **Call:** `=ORTHOPOLY.LANCZOS(nodes, weights, alpha, beta, work)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `nodes` | range of cells | none (dimensionless) | Dimensionless range of the support points of the measure. |
| `weights` | range of cells | none (dimensionless) | Dimensionless range of the point weights; same cell count as nodes. |
| `alpha` | range of cells | none (dimensionless) | Dimensionless range for the alpha coefficients; its cell count is the output size. |
| `beta` | range of cells | none (dimensionless) | Dimensionless range for the beta coefficients; same cell count as alpha. |
| `work` | range of cells | none (dimensionless) | Unused scratch range, kept for the Rust argument list. |

- **Result:** A range that spills into the cells below and to the right. Two dimensionless columns in field order: alpha, beta.
- **Errors:**
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
  - `#NUM!` when the iteration does not converge. Use fewer points.
- **Example:**

```excel
=ORTHOPOLY.LANCZOS({0; 1; 2; 3}, {1; 1; 1; 1}, A1:A3, B1:B3, C1:C3)
```

```text
spills 3 rows:
1.5  4
1.5  1.25
1.5  0.8
```

- **Method:** It turns the problem into a matrix and reduces it with plane rotations (the Lanczos method).

### gegenbauer_c

- **In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

- **Call:** `=ORTHOPOLY.GEGENBAUER_C(n, lambda, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer degree, 0..MAX_ORDER. |
| `lambda` | number | none (dimensionless) | Finite dimensionless parameter, greater than -1/2 and not zero. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; outside [-1, 1] overflow is possible. |

- **Result:** A single number. Dimensionless polynomial value.
- **Errors:**
  - `#NUM!` when `n` is negative, not a whole number or above `MAX_ORDER` (1,048,576). Give a whole number from 0 to `MAX_ORDER`.
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
- **Example:**

```excel
=ORTHOPOLY.GEGENBAUER_C(3, 1.5, 0.3)
```

```text
-1.7775
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### gegenbauer_c_with_derivative

- **In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `=ORTHOPOLY.GEGENBAUER_C_WITH_DERIVATIVE(n, lambda, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer degree, 0..MAX_ORDER. |
| `lambda` | number | none (dimensionless) | Finite dimensionless parameter, greater than -1/2 and not zero. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; outside [-1, 1] overflow is possible. |

- **Result:** A range that spills into the cells below and to the right. One dimensionless row in field order: value, derivative.
- **Errors:**
  - `#NUM!` when `n` is negative, not a whole number or above `MAX_ORDER` (1,048,576). Give a whole number from 0 to `MAX_ORDER`.
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
- **Example:**

```excel
=ORTHOPOLY.GEGENBAUER_C_WITH_DERIVATIVE(3, 1.5, 0.3)
```

```text
spills 1 rows:
-1.7775  -2.775
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### gegenbauer_c_all

- **In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `=ORTHOPOLY.GEGENBAUER_C_ALL(lambda, x, out)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `lambda` | number | none (dimensionless) | Finite dimensionless parameter, greater than -1/2 and not zero. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; outside [-1, 1] overflow is possible. |
| `out` | range of cells | none (dimensionless) | Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row. |

- **Result:** A range that spills into the cells below and to the right. Dimensionless column of values for degrees 0..cell count minus one.
- **Errors:**
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
- **Example:**

```excel
=ORTHOPOLY.GEGENBAUER_C_ALL(1.5, 0.3, A1:A4)
```

```text
spills 4 rows:
1
0.9
-0.825
-1.7775
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### gauss_from_recurrence

- **In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

- **Call:** `=ORTHOPOLY.GAUSS_FROM_RECURRENCE(alpha, beta, nodes, weights, work)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `alpha` | range of cells | none (dimensionless) | Dimensionless range of the alpha coefficients; its cell count is the rule size. |
| `beta` | range of cells | none (dimensionless) | Dimensionless range of the beta coefficients; same cell count as alpha. |
| `nodes` | range of cells | none (dimensionless) | Unused output range, kept for the Rust argument list. |
| `weights` | range of cells | none (dimensionless) | Unused output range, kept for the Rust argument list. |
| `work` | range of cells | none (dimensionless) | Unused scratch range, kept for the Rust argument list. |

- **Result:** A range that spills into the cells below and to the right. Two dimensionless columns in field order: nodes, weights.
- **Errors:**
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
  - `#NUM!` when the iteration does not converge. Use fewer points.
- **Example:**

```excel
=ORTHOPOLY.GAUSS_FROM_RECURRENCE({0; 0; 0}, {2; 0.3333333333333333; 0.26666666666666666}, A1:A3, B1:B3, C1:C3)
```

```text
spills 3 rows:
-0.774596669241  0.555555555556
0  0.888888888889
0.774596669241  0.555555555556
```

- **Method:** It finds the nodes as the eigenvalues of a small matrix that the coefficients make (Golub–Welsch method).

### hermite_h

- **In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

- **Call:** `=ORTHOPOLY.HERMITE_H(n, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer degree, 0..MAX_ORDER. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; overflow gives a signed infinity. |

- **Result:** A single number. Dimensionless polynomial value.
- **Errors:**
  - `#NUM!` when `n` is negative, not a whole number or above `MAX_ORDER` (1,048,576). Give a whole number from 0 to `MAX_ORDER`.
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
- **Example:**

```excel
=ORTHOPOLY.HERMITE_H(4, 1.5)
```

```text
-15
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### hermite_h_with_derivative

- **In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `=ORTHOPOLY.HERMITE_H_WITH_DERIVATIVE(n, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer degree, 0..MAX_ORDER. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; overflow gives a signed infinity. |

- **Result:** A range that spills into the cells below and to the right. One dimensionless row in field order: value, derivative.
- **Errors:**
  - `#NUM!` when `n` is negative, not a whole number or above `MAX_ORDER` (1,048,576). Give a whole number from 0 to `MAX_ORDER`.
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
- **Example:**

```excel
=ORTHOPOLY.HERMITE_H_WITH_DERIVATIVE(4, 1.5)
```

```text
spills 1 rows:
-15  72
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### hermite_h_all

- **In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `=ORTHOPOLY.HERMITE_H_ALL(x, out)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; overflow gives a signed infinity. |
| `out` | range of cells | none (dimensionless) | Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row. |

- **Result:** A range that spills into the cells below and to the right. Dimensionless column of values for degrees 0..cell count minus one.
- **Errors:**
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
- **Example:**

```excel
=ORTHOPOLY.HERMITE_H_ALL(1.5, A1:A4)
```

```text
spills 4 rows:
1
3
7
9
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### hermite_he

- **In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

- **Call:** `=ORTHOPOLY.HERMITE_HE(n, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer degree, 0..MAX_ORDER. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; overflow gives a signed infinity. |

- **Result:** A single number. Dimensionless polynomial value.
- **Errors:**
  - `#NUM!` when `n` is negative, not a whole number or above `MAX_ORDER` (1,048,576). Give a whole number from 0 to `MAX_ORDER`.
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
- **Example:**

```excel
=ORTHOPOLY.HERMITE_HE(4, 1.5)
```

```text
-5.4375
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### hermite_he_with_derivative

- **In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `=ORTHOPOLY.HERMITE_HE_WITH_DERIVATIVE(n, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer degree, 0..MAX_ORDER. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; overflow gives a signed infinity. |

- **Result:** A range that spills into the cells below and to the right. One dimensionless row in field order: value, derivative.
- **Errors:**
  - `#NUM!` when `n` is negative, not a whole number or above `MAX_ORDER` (1,048,576). Give a whole number from 0 to `MAX_ORDER`.
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
- **Example:**

```excel
=ORTHOPOLY.HERMITE_HE_WITH_DERIVATIVE(4, 1.5)
```

```text
spills 1 rows:
-5.4375  -4.5
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### hermite_he_all

- **In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `=ORTHOPOLY.HERMITE_HE_ALL(x, out)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; overflow gives a signed infinity. |
| `out` | range of cells | none (dimensionless) | Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row. |

- **Result:** A range that spills into the cells below and to the right. Dimensionless column of values for degrees 0..cell count minus one.
- **Errors:**
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
- **Example:**

```excel
=ORTHOPOLY.HERMITE_HE_ALL(1.5, A1:A4)
```

```text
spills 4 rows:
1
1.5
1.25
-1.125
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### jacobi_p

- **In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

- **Call:** `=ORTHOPOLY.JACOBI_P(n, alpha, beta, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer degree, 0..MAX_ORDER. |
| `alpha` | number | none (dimensionless) | Finite dimensionless parameter, greater than -1. |
| `beta` | number | none (dimensionless) | Finite dimensionless parameter, greater than -1. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; outside [-1, 1] overflow is possible. |

- **Result:** A single number. Dimensionless polynomial value.
- **Errors:**
  - `#NUM!` when `n` is negative, not a whole number or above `MAX_ORDER` (1,048,576). Give a whole number from 0 to `MAX_ORDER`.
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
- **Example:**

```excel
=ORTHOPOLY.JACOBI_P(2, 0.5, 1.5, 0.25)
```

```text
-0.703125
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### jacobi_p_with_derivative

- **In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `=ORTHOPOLY.JACOBI_P_WITH_DERIVATIVE(n, alpha, beta, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer degree, 0..MAX_ORDER. |
| `alpha` | number | none (dimensionless) | Finite dimensionless parameter, greater than -1. |
| `beta` | number | none (dimensionless) | Finite dimensionless parameter, greater than -1. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; outside [-1, 1] overflow is possible. |

- **Result:** A range that spills into the cells below and to the right. One dimensionless row in field order: value, derivative.
- **Errors:**
  - `#NUM!` when `n` is negative, not a whole number or above `MAX_ORDER` (1,048,576). Give a whole number from 0 to `MAX_ORDER`.
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
- **Example:**

```excel
=ORTHOPOLY.JACOBI_P_WITH_DERIVATIVE(2, 0.5, 1.5, 0.25)
```

```text
spills 1 rows:
-0.703125  0.625
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### jacobi_p_all

- **In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `=ORTHOPOLY.JACOBI_P_ALL(alpha, beta, x, out)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `alpha` | number | none (dimensionless) | Finite dimensionless parameter, greater than -1. |
| `beta` | number | none (dimensionless) | Finite dimensionless parameter, greater than -1. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; outside [-1, 1] overflow is possible. |
| `out` | range of cells | none (dimensionless) | Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row. |

- **Result:** A range that spills into the cells below and to the right. Dimensionless column of values for degrees 0..cell count minus one.
- **Errors:**
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
- **Example:**

```excel
=ORTHOPOLY.JACOBI_P_ALL(0.5, 1.5, 0.25, A1:A4)
```

```text
spills 4 rows:
1
0
-0.703125
-0.2734375
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### laguerre_l

- **In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

- **Call:** `=ORTHOPOLY.LAGUERRE_L(n, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer degree, 0..MAX_ORDER. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; negative x is accepted. |

- **Result:** A single number. Dimensionless polynomial value.
- **Errors:**
  - `#NUM!` when `n` is negative, not a whole number or above `MAX_ORDER` (1,048,576). Give a whole number from 0 to `MAX_ORDER`.
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
- **Example:**

```excel
=ORTHOPOLY.LAGUERRE_L(3, 1.2)
```

```text
-0.728
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### laguerre_l_with_derivative

- **In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `=ORTHOPOLY.LAGUERRE_L_WITH_DERIVATIVE(n, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer degree, 0..MAX_ORDER. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; negative x is accepted. |

- **Result:** A range that spills into the cells below and to the right. One dimensionless row in field order: value, derivative.
- **Errors:**
  - `#NUM!` when `n` is negative, not a whole number or above `MAX_ORDER` (1,048,576). Give a whole number from 0 to `MAX_ORDER`.
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
- **Example:**

```excel
=ORTHOPOLY.LAGUERRE_L_WITH_DERIVATIVE(3, 1.2)
```

```text
spills 1 rows:
-0.728  -0.12
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### laguerre_l_all

- **In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `=ORTHOPOLY.LAGUERRE_L_ALL(x, out)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; negative x is accepted. |
| `out` | range of cells | none (dimensionless) | Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row. |

- **Result:** A range that spills into the cells below and to the right. Dimensionless column of values for degrees 0..cell count minus one.
- **Errors:**
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
- **Example:**

```excel
=ORTHOPOLY.LAGUERRE_L_ALL(1.2, A1:A4)
```

```text
spills 4 rows:
1
-0.2
-0.68
-0.728
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### gen_laguerre_l

- **In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

- **Call:** `=ORTHOPOLY.GEN_LAGUERRE_L(n, alpha, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer degree, 0..MAX_ORDER. |
| `alpha` | number | none (dimensionless) | Finite dimensionless parameter, greater than -1. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; negative x is accepted. |

- **Result:** A single number. Dimensionless polynomial value.
- **Errors:**
  - `#NUM!` when `n` is negative, not a whole number or above `MAX_ORDER` (1,048,576). Give a whole number from 0 to `MAX_ORDER`.
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
- **Example:**

```excel
=ORTHOPOLY.GEN_LAGUERRE_L(3, 0.5, 1.2)
```

```text
-0.8305
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### gen_laguerre_l_with_derivative

- **In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `=ORTHOPOLY.GEN_LAGUERRE_L_WITH_DERIVATIVE(n, alpha, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer degree, 0..MAX_ORDER. |
| `alpha` | number | none (dimensionless) | Finite dimensionless parameter, greater than -1. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; negative x is accepted. |

- **Result:** A range that spills into the cells below and to the right. One dimensionless row in field order: value, derivative.
- **Errors:**
  - `#NUM!` when `n` is negative, not a whole number or above `MAX_ORDER` (1,048,576). Give a whole number from 0 to `MAX_ORDER`.
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
- **Example:**

```excel
=ORTHOPOLY.GEN_LAGUERRE_L_WITH_DERIVATIVE(3, 0.5, 1.2)
```

```text
spills 1 rows:
-0.8305  -0.895
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### gen_laguerre_l_all

- **In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `=ORTHOPOLY.GEN_LAGUERRE_L_ALL(alpha, x, out)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `alpha` | number | none (dimensionless) | Finite dimensionless parameter, greater than -1. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; negative x is accepted. |
| `out` | range of cells | none (dimensionless) | Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row. |

- **Result:** A range that spills into the cells below and to the right. Dimensionless column of values for degrees 0..cell count minus one.
- **Errors:**
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
- **Example:**

```excel
=ORTHOPOLY.GEN_LAGUERRE_L_ALL(0.5, 1.2, A1:A4)
```

```text
spills 4 rows:
1
0.3
-0.405
-0.8305
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### legendre_p

- **In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

- **Call:** `=ORTHOPOLY.LEGENDRE_P(n, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer degree, 0..MAX_ORDER. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; outside [-1, 1] overflow is possible. |

- **Result:** A single number. Dimensionless polynomial value.
- **Errors:**
  - `#NUM!` when `n` is negative, not a whole number or above `MAX_ORDER` (1,048,576). Give a whole number from 0 to `MAX_ORDER`.
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
- **Example:**

```excel
=ORTHOPOLY.LEGENDRE_P(3, 0.3)
```

```text
-0.3825
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### legendre_p_with_derivative

- **In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `=ORTHOPOLY.LEGENDRE_P_WITH_DERIVATIVE(n, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer degree, 0..MAX_ORDER. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; outside [-1, 1] overflow is possible. |

- **Result:** A range that spills into the cells below and to the right. One dimensionless row in field order: value, derivative.
- **Errors:**
  - `#NUM!` when `n` is negative, not a whole number or above `MAX_ORDER` (1,048,576). Give a whole number from 0 to `MAX_ORDER`.
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
- **Example:**

```excel
=ORTHOPOLY.LEGENDRE_P_WITH_DERIVATIVE(3, 0.3)
```

```text
spills 1 rows:
-0.3825  -0.825
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### legendre_p_all

- **In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `=ORTHOPOLY.LEGENDRE_P_ALL(x, out)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | number | none (dimensionless) | Finite dimensionless coordinate; outside [-1, 1] overflow is possible. |
| `out` | range of cells | none (dimensionless) | Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row. |

- **Result:** A range that spills into the cells below and to the right. Dimensionless column of values for degrees 0..cell count minus one.
- **Errors:**
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
- **Example:**

```excel
=ORTHOPOLY.LEGENDRE_P_ALL(0.3, A1:A4)
```

```text
spills 4 rows:
1
0.3
-0.365
-0.3825
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### gauss_legendre

- **In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

- **Call:** `=ORTHOPOLY.GAUSS_LEGENDRE(nodes, weights)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `nodes` | range of cells | none (dimensionless) | Dimensionless range for the nodes; its cell count is the rule size. |
| `weights` | range of cells | none (dimensionless) | Dimensionless range for the weights; same cell count as nodes. |

- **Result:** A range that spills into the cells below and to the right. Two dimensionless columns in field order: nodes, weights.
- **Errors:**
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
  - `#NUM!` when the iteration does not converge. Use fewer points.
- **Example:**

```excel
=ORTHOPOLY.GAUSS_LEGENDRE(A1:A3, B1:B3)
```

```text
spills 3 rows:
-0.774596669241  0.555555555556
0  0.888888888889
0.774596669241  0.555555555556
```

- **Method:** It refines each node with Newton steps on the Legendre polynomial.

### gauss_lobatto_legendre

- **In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

- **Call:** `=ORTHOPOLY.GAUSS_LOBATTO_LEGENDRE(nodes, weights)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `nodes` | range of cells | none (dimensionless) | Dimensionless range for the nodes; its cell count is the rule size. |
| `weights` | range of cells | none (dimensionless) | Dimensionless range for the weights; same cell count as nodes. |

- **Result:** A range that spills into the cells below and to the right. Two dimensionless columns in field order: nodes, weights.
- **Errors:**
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
  - `#NUM!` when the iteration does not converge. Use fewer points.
- **Example:**

```excel
=ORTHOPOLY.GAUSS_LOBATTO_LEGENDRE(A1:A3, B1:B3)
```

```text
spills 3 rows:
-1  0.333333333333
0  1.33333333333
1  0.333333333333
```

- **Method:** It finds the inner nodes with Newton steps on the slope of a Legendre polynomial.

### gauss_radau_legendre

- **In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

- **Call:** `=ORTHOPOLY.GAUSS_RADAU_LEGENDRE(nodes, weights)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `nodes` | range of cells | none (dimensionless) | Dimensionless range for the nodes; its cell count is the rule size. |
| `weights` | range of cells | none (dimensionless) | Dimensionless range for the weights; same cell count as nodes. |

- **Result:** A range that spills into the cells below and to the right. Two dimensionless columns in field order: nodes, weights.
- **Errors:**
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
  - `#NUM!` when the iteration does not converge. Use fewer points.
- **Example:**

```excel
=ORTHOPOLY.GAUSS_RADAU_LEGENDRE(A1:A3, B1:B3)
```

```text
spills 3 rows:
-1  0.222222222222
-0.289897948557  1.02497165238
0.689897948557  0.752806125401
```

- **Method:** It finds the other nodes with Newton steps on a mix of two Legendre polynomials.

### family_check

- **In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

- **Call:** `=ORTHOPOLY.FAMILY_CHECK(code, a, b)` (Office add-in).
- **Inputs:** `code` is 0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H, 4 Hermite He, 5 Laguerre, 6 Gegenbauer or 7 Jacobi. Optional `a` and `b` default to zero. `a` is alpha for Laguerre and Jacobi, or lambda for Gegenbauer; `b` is beta for Jacobi. All parameters are dimensionless. Alpha and beta must be finite and greater than -1; lambda must be finite, greater than -1/2 and nonzero. Families 0 through 4 ignore `a` and `b`.
- **Result:** The number 1 for valid parameters.
- **Errors:** `#NUM!` for invalid shape parameters; `#VALUE!` for an unknown family number. Correct the argument named by the hover message.
- **Example:**

```excel
=ORTHOPOLY.FAMILY_CHECK(7, 0.5, 1.5)
```

```text
1
```

- **Method:** Calls the family parameter check in WebAssembly.

### family_is_symmetric

- **In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

- **Call:** `=ORTHOPOLY.FAMILY_IS_SYMMETRIC(code, a, b)` (Office add-in).
- **Inputs:** The dimensionless family number and optional shape parameters use the same codes and defaults as `FAMILY_CHECK`. This query accepts unchecked shape parameters, as the C API does; call `FAMILY_CHECK` first to validate them.
- **Result:** The number 1 for a symmetric weight or 0 otherwise. Jacobi is symmetric when alpha equals beta; Laguerre is asymmetric.
- **Errors:** `#VALUE!` for an unknown family number. Give a whole number from 0 through 7.
- **Example:**

```excel
=ORTHOPOLY.FAMILY_IS_SYMMETRIC(7, 0.5, 1.5)
```

```text
0
```

- **Method:** Calls the family symmetry query in WebAssembly.

### recurrence_coefficients

- **In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

- **Call:** `=ORTHOPOLY.RECURRENCE_COEFFICIENTS(code, k, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `code` | number | none (dimensionless) | Family number: 0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H, 4 Hermite He, 5 Laguerre, 6 Gegenbauer, 7 Jacobi. |
| `k` | number | none (dimensionless) | Dimensionless integer index, 0..MAX_ORDER. |
| `a` | number | none (dimensionless) | Optional dimensionless first parameter: alpha (5, 7) or lambda (6). |
| `b` | number | none (dimensionless) | Optional dimensionless beta of Jacobi. |

- **Result:** A range that spills into the cells below and to the right. One dimensionless row in field order: alpha, beta.
- **Errors:**
  - `#NUM!` when `k` is negative, not a whole number or above `MAX_ORDER` (1,048,576). Give a whole number from 0 to `MAX_ORDER`.
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
  - `#VALUE!` when `code` is not a family number from 0 to 7. Use a number from the list in the table.
- **Example:**

```excel
=ORTHOPOLY.RECURRENCE_COEFFICIENTS(7, 3, 0.5, 1.5)
```

```text
spills 1 rows:
0.025  0.234375
```

- **Method:** It uses closed formulas for each family.

### recurrence_table

- **In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

- **Call:** `=ORTHOPOLY.RECURRENCE_TABLE(code, alpha, beta, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `code` | number | none (dimensionless) | Family number: 0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H, 4 Hermite He, 5 Laguerre, 6 Gegenbauer, 7 Jacobi. |
| `alpha` | range of cells | none (dimensionless) | Dimensionless range for the alpha coefficients; its cell count is the table size. |
| `beta` | range of cells | none (dimensionless) | Dimensionless range for the beta coefficients; same cell count as alpha. |
| `a` | number | none (dimensionless) | Optional dimensionless first parameter: alpha (5, 7) or lambda (6). |
| `b` | number | none (dimensionless) | Optional dimensionless beta of Jacobi. |

- **Result:** A range that spills into the cells below and to the right. Two dimensionless columns in field order: alpha, beta.
- **Errors:**
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
  - `#VALUE!` when `code` is not a family number from 0 to 7. Use a number from the list in the table.
- **Example:**

```excel
=ORTHOPOLY.RECURRENCE_TABLE(7, A1:A4, B1:B4, 0.5, 1.5)
```

```text
spills 4 rows:
0.25  1.57079632679
0.0833333333333  0.1875
0.0416666666667  0.222222222222
0.025  0.234375
```

- **Method:** It uses closed formulas for each family.

### gauss_hermite

- **In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

- **Call:** `=ORTHOPOLY.GAUSS_HERMITE(nodes, weights, work)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `nodes` | range of cells | none (dimensionless) | Dimensionless range for the nodes; its cell count is the rule size. |
| `weights` | range of cells | none (dimensionless) | Dimensionless range for the weights; same cell count as nodes. |
| `work` | range of cells | none (dimensionless) | Dimensionless scratch range; same cell count as nodes. |

- **Result:** A range that spills into the cells below and to the right. Two dimensionless columns in field order: nodes, weights.
- **Errors:**
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
  - `#NUM!` when the iteration does not converge. Use fewer points.
- **Example:**

```excel
=ORTHOPOLY.GAUSS_HERMITE(A1:A3, B1:B3, C1:C3)
```

```text
spills 3 rows:
-1.22474487139  0.295408975151
0  1.1816359006
1.22474487139  0.295408975151
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### gauss_hermite_e

- **In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

- **Call:** `=ORTHOPOLY.GAUSS_HERMITE_E(nodes, weights, work)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `nodes` | range of cells | none (dimensionless) | Dimensionless range for the nodes; its cell count is the rule size. |
| `weights` | range of cells | none (dimensionless) | Dimensionless range for the weights; same cell count as nodes. |
| `work` | range of cells | none (dimensionless) | Dimensionless scratch range; same cell count as nodes. |

- **Result:** A range that spills into the cells below and to the right. Two dimensionless columns in field order: nodes, weights.
- **Errors:**
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
  - `#NUM!` when the iteration does not converge. Use fewer points.
- **Example:**

```excel
=ORTHOPOLY.GAUSS_HERMITE_E(A1:A3, B1:B3, C1:C3)
```

```text
spills 3 rows:
-1.73205080757  0.417771379105
0  1.67108551642
1.73205080757  0.417771379105
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### gauss_laguerre

- **In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

- **Call:** `=ORTHOPOLY.GAUSS_LAGUERRE(nodes, weights, work)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `nodes` | range of cells | none (dimensionless) | Dimensionless range for the nodes; its cell count is the rule size. |
| `weights` | range of cells | none (dimensionless) | Dimensionless range for the weights; same cell count as nodes. |
| `work` | range of cells | none (dimensionless) | Dimensionless scratch range; same cell count as nodes. |

- **Result:** A range that spills into the cells below and to the right. Two dimensionless columns in field order: nodes, weights.
- **Errors:**
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
  - `#NUM!` when the iteration does not converge. Use fewer points.
- **Example:**

```excel
=ORTHOPOLY.GAUSS_LAGUERRE(A1:A3, B1:B3, C1:C3)
```

```text
spills 3 rows:
0.415774556783  0.711093009929
2.29428036028  0.278517733569
6.28994508294  0.0103892565016
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### gauss_gen_laguerre

- **In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

- **Call:** `=ORTHOPOLY.GAUSS_GEN_LAGUERRE(alpha, nodes, weights, work)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `alpha` | number | none (dimensionless) | Finite dimensionless parameter, greater than -1. |
| `nodes` | range of cells | none (dimensionless) | Dimensionless range for the nodes; its cell count is the rule size. |
| `weights` | range of cells | none (dimensionless) | Dimensionless range for the weights; same cell count as nodes. |
| `work` | range of cells | none (dimensionless) | Dimensionless scratch range; same cell count as nodes. |

- **Result:** A range that spills into the cells below and to the right. Two dimensionless columns in field order: nodes, weights.
- **Errors:**
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
  - `#NUM!` when the iteration does not converge. Use fewer points.
- **Example:**

```excel
=ORTHOPOLY.GAUSS_GEN_LAGUERRE(0.5, A1:A3, B1:B3, C1:C3)
```

```text
spills 3 rows:
0.666325907702  0.56718627784
2.80077505415  0.305371768845
7.03289903815  0.0136688787679
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### gauss_gegenbauer

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

- **Call:** `=ORTHOPOLY.GAUSS_GEGENBAUER(lambda, nodes, weights, work)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `lambda` | number | none (dimensionless) | Finite dimensionless parameter, greater than -1/2 and not zero. |
| `nodes` | range of cells | none (dimensionless) | Dimensionless range for the nodes; its cell count is the rule size. |
| `weights` | range of cells | none (dimensionless) | Dimensionless range for the weights; same cell count as nodes. |
| `work` | range of cells | none (dimensionless) | Dimensionless scratch range; same cell count as nodes. |

- **Result:** A range that spills into the cells below and to the right. Two dimensionless columns in field order: nodes, weights.
- **Errors:**
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
  - `#NUM!` when the iteration does not converge. Use fewer points.
- **Example:**

```excel
=ORTHOPOLY.GAUSS_GEGENBAUER(1.5, A1:A3, B1:B3, C1:C3)
```

```text
spills 3 rows:
-0.654653670708  0.311111111111
0  0.711111111111
0.654653670708  0.311111111111
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### gauss_jacobi

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

- **Call:** `=ORTHOPOLY.GAUSS_JACOBI(alpha, beta, nodes, weights, work)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `alpha` | number | none (dimensionless) | Finite dimensionless parameter, greater than -1. |
| `beta` | number | none (dimensionless) | Finite dimensionless parameter, greater than -1. |
| `nodes` | range of cells | none (dimensionless) | Dimensionless range for the nodes; its cell count is the rule size. |
| `weights` | range of cells | none (dimensionless) | Dimensionless range for the weights; same cell count as nodes. |
| `work` | range of cells | none (dimensionless) | Dimensionless scratch range; same cell count as nodes. |

- **Result:** A range that spills into the cells below and to the right. Two dimensionless columns in field order: nodes, weights.
- **Errors:**
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
  - `#NUM!` when the iteration does not converge. Use fewer points.
- **Example:**

```excel
=ORTHOPOLY.GAUSS_JACOBI(0.5, 1.5, A1:A3, B1:B3, C1:C3)
```

```text
spills 3 rows:
-0.537986204352  0.241593923126
0.152828863865  0.803073960008
0.760157340487  0.526128443661
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### chebyshev_series

- **In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

- **Call:** `=ORTHOPOLY.CHEBYSHEV_SERIES(coeffs, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `coeffs` | range of cells | none (dimensionless) | Dimensionless range of coefficients, counted row by row, at least one cell. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate. |

- **Result:** A single number. Dimensionless sum of the series.
- **Errors:**
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
- **Example:**

```excel
=ORTHOPOLY.CHEBYSHEV_SERIES({1, 0.5, 0.25}, 0.3)
```

```text
0.945
```

- **Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### legendre_series

- **In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

- **Call:** `=ORTHOPOLY.LEGENDRE_SERIES(coeffs, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `coeffs` | range of cells | none (dimensionless) | Dimensionless range of coefficients, counted row by row, at least one cell. |
| `x` | number | none (dimensionless) | Finite dimensionless coordinate. |

- **Result:** A single number. Dimensionless sum of the series.
- **Errors:**
  - `#NUM!` when a number argument is not allowed, for example a value that is not finite, or `alpha`, `beta` or `lambda` outside the limits in the table. Correct the argument that the hover message names.
  - `#VALUE!` when a range is empty, when two ranges that must have the same size differ in size, or when a range has too many cells. Give ranges of the same size, with at least one cell.
- **Example:**

```excel
=ORTHOPOLY.LEGENDRE_SERIES({1, 0.5, 0.25}, 0.3)
```

```text
1.05875
```

- **Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### assoc_legendre_p

- **In plain words:** Tells you the value of the associated Legendre function of degree `l` and order `m` at `x`, in the classical plain scale. Use it when you need one value of a spherical harmonic term.

- **Call:** `=ORTHOPOLY.ASSOC_LEGENDRE_P(l, m, x)`
- **With options:** `=ORTHOPOLY.ASSOC_LEGENDRE_P(l, m, x, phase)`. Leave the option arguments out for the default.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `l` | number | none (dimensionless) | Dimensionless integer degree l, 0..MAX_ORDER. |
| `m` | number | none (dimensionless) | Dimensionless integer order m, 0..l. |
| `x` | number | none (dimensionless) | Dimensionless x = cos(theta), in [-1, 1]. |
| `phase` | number | none (dimensionless) | Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out. |

- **Result:** A single number. Dimensionless value.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ASSOC_LEGENDRE_P(2, 1, 0.5)
```

```text
-1.29903810568
```

- **Method:** It runs a recurrence in the degree from the value at `m = l`, kept in scaled form so high degrees do not overflow.

### assoc_legendre_p_with_dtheta

- **In plain words:** Tells you the associated Legendre function and its slope with respect to the colatitude `theta`. The slope is finite at both poles. Use it when you need the change of a field along a meridian.

- **Call:** `=ORTHOPOLY.ASSOC_LEGENDRE_P_WITH_DTHETA(l, m, theta)`
- **With options:** `=ORTHOPOLY.ASSOC_LEGENDRE_P_WITH_DTHETA(l, m, theta, phase)`. Leave the option arguments out for the default.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `l` | number | none (dimensionless) | Dimensionless integer degree l, 0..MAX_ORDER. |
| `m` | number | none (dimensionless) | Dimensionless integer order m, 0..l. |
| `theta` | number | radians | Colatitude theta in radians, in [0, pi]. |
| `phase` | number | none (dimensionless) | Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out. |

- **Result:** A range that spills into the cells below and to the right. One dimensionless row in field order: value, derivative with respect to theta.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ASSOC_LEGENDRE_P_WITH_DTHETA(2, 1, 0.5)
```

```text
spills 1 rows:
-1.26220647721  -1.6209069176
```

- **Method:** It runs a recurrence in the degree from the value at `m = l`, kept in scaled form so high degrees do not overflow.

### assoc_legendre_p_all

- **In plain words:** Gives every associated Legendre value for the degrees 0 to `lmax` in one column. Use it when you need a whole table at one point.

- **Call:** `=ORTHOPOLY.ASSOC_LEGENDRE_P_ALL(lmax, x)`
- **With options:** `=ORTHOPOLY.ASSOC_LEGENDRE_P_ALL(lmax, x, phase)`. Leave the option arguments out for the default.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `lmax` | number | none (dimensionless) | Dimensionless integer top degree, 0..MAX_ORDER. |
| `x` | number | none (dimensionless) | Dimensionless x = cos(theta), in [-1, 1]. |
| `phase` | number | none (dimensionless) | Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out. |

- **Result:** A range that spills into the cells below and to the right. Dimensionless column of (lmax+1)(lmax+2)/2 values, at row l(l+1)/2+m for degree l and order m.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ASSOC_LEGENDRE_P_ALL(2, 0.5)
```

```text
spills 6 rows:
1
0.5
-0.866025403784
-0.125
-1.29903810568
2.25
```

- **Method:** It runs a recurrence in the degree from the value at `m = l`, kept in scaled form so high degrees do not overflow.

### assoc_legendre_p_orthonormal

- **In plain words:** Tells you the orthonormal associated Legendre function, the factor of a spherical harmonic. Use it for high degrees, where the plain scale is too large or too small.

- **Call:** `=ORTHOPOLY.ASSOC_LEGENDRE_P_ORTHONORMAL(l, m, x)`
- **With options:** `=ORTHOPOLY.ASSOC_LEGENDRE_P_ORTHONORMAL(l, m, x, phase)`. Leave the option arguments out for the default.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `l` | number | none (dimensionless) | Dimensionless integer degree l, 0..MAX_ORDER. |
| `m` | number | none (dimensionless) | Dimensionless integer order m, 0..l. |
| `x` | number | none (dimensionless) | Dimensionless x = cos(theta), in [-1, 1]. |
| `phase` | number | none (dimensionless) | Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out. |

- **Result:** A single number. Dimensionless value.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ASSOC_LEGENDRE_P_ORTHONORMAL(2, 1, 0.5)
```

```text
-0.334523271779
```

- **Method:** It runs a recurrence in the degree from the value at `m = l`, kept in scaled form so high degrees do not overflow.

### assoc_legendre_p_orthonormal_with_dtheta

- **In plain words:** Tells you the orthonormal function and its slope with respect to `theta`. Use it when you need the change of a harmonic along a meridian.

- **Call:** `=ORTHOPOLY.ASSOC_LEGENDRE_P_ORTHONORMAL_WITH_DTHETA(l, m, theta)`
- **With options:** `=ORTHOPOLY.ASSOC_LEGENDRE_P_ORTHONORMAL_WITH_DTHETA(l, m, theta, phase)`. Leave the option arguments out for the default.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `l` | number | none (dimensionless) | Dimensionless integer degree l, 0..MAX_ORDER. |
| `m` | number | none (dimensionless) | Dimensionless integer order m, 0..l. |
| `theta` | number | radians | Colatitude theta in radians, in [0, pi]. |
| `phase` | number | none (dimensionless) | Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out. |

- **Result:** A range that spills into the cells below and to the right. One dimensionless row in field order: value, derivative with respect to theta.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ASSOC_LEGENDRE_P_ORTHONORMAL_WITH_DTHETA(2, 1, 0.5)
```

```text
spills 1 rows:
-0.325038533182  -0.417409684101
```

- **Method:** It runs a recurrence in the degree from the value at `m = l`, kept in scaled form so high degrees do not overflow.

### assoc_legendre_p_orthonormal_all

- **In plain words:** Gives every orthonormal associated Legendre value for the degrees 0 to `lmax` in one column.

- **Call:** `=ORTHOPOLY.ASSOC_LEGENDRE_P_ORTHONORMAL_ALL(lmax, x)`
- **With options:** `=ORTHOPOLY.ASSOC_LEGENDRE_P_ORTHONORMAL_ALL(lmax, x, phase)`. Leave the option arguments out for the default.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `lmax` | number | none (dimensionless) | Dimensionless integer top degree, 0..MAX_ORDER. |
| `x` | number | none (dimensionless) | Dimensionless x = cos(theta), in [-1, 1]. |
| `phase` | number | none (dimensionless) | Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out. |

- **Result:** A range that spills into the cells below and to the right. Dimensionless column of (lmax+1)(lmax+2)/2 values, at row l(l+1)/2+m for degree l and order m.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ASSOC_LEGENDRE_P_ORTHONORMAL_ALL(2, 0.5)
```

```text
spills 6 rows:
0.282094791774
0.244301255951
-0.299206710301
-0.0788478913131
-0.334523271779
0.289705651517
```

- **Method:** It runs a recurrence in the degree from the value at `m = l`, kept in scaled form so high degrees do not overflow.

### assoc_legendre_p_schmidt

- **In plain words:** Tells you the Schmidt semi-normalised associated Legendre function, the scale of geomagnetic models.

- **Call:** `=ORTHOPOLY.ASSOC_LEGENDRE_P_SCHMIDT(l, m, x)`
- **With options:** `=ORTHOPOLY.ASSOC_LEGENDRE_P_SCHMIDT(l, m, x, phase)`. Leave the option arguments out for the default.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `l` | number | none (dimensionless) | Dimensionless integer degree l, 0..MAX_ORDER. |
| `m` | number | none (dimensionless) | Dimensionless integer order m, 0..l. |
| `x` | number | none (dimensionless) | Dimensionless x = cos(theta), in [-1, 1]. |
| `phase` | number | none (dimensionless) | Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out. |

- **Result:** A single number. Dimensionless value.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ASSOC_LEGENDRE_P_SCHMIDT(2, 1, 0.5)
```

```text
-0.75
```

- **Method:** It runs a recurrence in the degree from the value at `m = l`, kept in scaled form so high degrees do not overflow.

### assoc_legendre_p_schmidt_with_dtheta

- **In plain words:** Tells you the Schmidt semi-normalised function and its slope with respect to `theta`.

- **Call:** `=ORTHOPOLY.ASSOC_LEGENDRE_P_SCHMIDT_WITH_DTHETA(l, m, theta)`
- **With options:** `=ORTHOPOLY.ASSOC_LEGENDRE_P_SCHMIDT_WITH_DTHETA(l, m, theta, phase)`. Leave the option arguments out for the default.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `l` | number | none (dimensionless) | Dimensionless integer degree l, 0..MAX_ORDER. |
| `m` | number | none (dimensionless) | Dimensionless integer order m, 0..l. |
| `theta` | number | radians | Colatitude theta in radians, in [0, pi]. |
| `phase` | number | none (dimensionless) | Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out. |

- **Result:** A range that spills into the cells below and to the right. One dimensionless row in field order: value, derivative with respect to theta.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ASSOC_LEGENDRE_P_SCHMIDT_WITH_DTHETA(2, 1, 0.5)
```

```text
spills 1 rows:
-0.728735249391  -0.93583104521
```

- **Method:** It runs a recurrence in the degree from the value at `m = l`, kept in scaled form so high degrees do not overflow.

### assoc_legendre_p_schmidt_all

- **In plain words:** Gives every Schmidt semi-normalised value for the degrees 0 to `lmax` in one column.

- **Call:** `=ORTHOPOLY.ASSOC_LEGENDRE_P_SCHMIDT_ALL(lmax, x)`
- **With options:** `=ORTHOPOLY.ASSOC_LEGENDRE_P_SCHMIDT_ALL(lmax, x, phase)`. Leave the option arguments out for the default.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `lmax` | number | none (dimensionless) | Dimensionless integer top degree, 0..MAX_ORDER. |
| `x` | number | none (dimensionless) | Dimensionless x = cos(theta), in [-1, 1]. |
| `phase` | number | none (dimensionless) | Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out. |

- **Result:** A range that spills into the cells below and to the right. Dimensionless column of (lmax+1)(lmax+2)/2 values, at row l(l+1)/2+m for degree l and order m.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ASSOC_LEGENDRE_P_SCHMIDT_ALL(2, 0.5)
```

```text
spills 6 rows:
1
0.5
-0.866025403784
-0.125
-0.75
0.649519052838
```

- **Method:** It runs a recurrence in the degree from the value at `m = l`, kept in scaled form so high degrees do not overflow.

### complex_spherical_harmonic

- **In plain words:** Tells you the complex spherical harmonic of degree `l` and order `m` at a colatitude and an azimuth. Use it when you expand a field on a sphere.

- **Call:** `=ORTHOPOLY.COMPLEX_SPHERICAL_HARMONIC(l, m, theta, phi)`
- **With options:** `=ORTHOPOLY.COMPLEX_SPHERICAL_HARMONIC(l, m, theta, phi, phase)`. Leave the option arguments out for the default.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `l` | number | none (dimensionless) | Dimensionless integer degree l, 0..MAX_ORDER. |
| `m` | number | none (dimensionless) | Dimensionless integer order m, -l..l. |
| `theta` | number | radians | Colatitude theta in radians, in [0, pi]. |
| `phi` | number | radians | Azimuth phi in radians. |
| `phase` | number | none (dimensionless) | Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out. |

- **Result:** A range that spills into the cells below and to the right. One dimensionless row in field order: real part, imaginary part.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.COMPLEX_SPHERICAL_HARMONIC(2, 1, 0.5, 0.25)
```

```text
spills 1 rows:
-0.314933872335  -0.0804158200196
```

- **Method:** It multiplies the normalised Legendre function by `e^(i m phi)`.

### real_spherical_harmonic

- **In plain words:** Tells you the real spherical harmonic of degree `l` and order `m`: a cosine term for `m` above 0 and a sine term for `m` below 0.

- **Call:** `=ORTHOPOLY.REAL_SPHERICAL_HARMONIC(l, m, theta, phi)`
- **With options:** `=ORTHOPOLY.REAL_SPHERICAL_HARMONIC(l, m, theta, phi, phase)`. Leave the option arguments out for the default.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `l` | number | none (dimensionless) | Dimensionless integer degree l, 0..MAX_ORDER. |
| `m` | number | none (dimensionless) | Dimensionless integer order m, -l..l. |
| `theta` | number | radians | Colatitude theta in radians, in [0, pi]. |
| `phi` | number | radians | Azimuth phi in radians. |
| `phase` | number | none (dimensionless) | Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out. |

- **Result:** A single number. Dimensionless value.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.REAL_SPHERICAL_HARMONIC(2, 1, 0.5, 0.25)
```

```text
-0.445383753507
```

- **Method:** It takes the real or imaginary part of the complex harmonic, times the square root of 2 for `m` not 0.

### zernike_radial

- **In plain words:** Tells you the radial part of a Zernike term at the radius `rho`. Use it when you need the profile along the radius only.

- **Call:** `=ORTHOPOLY.ZERNIKE_RADIAL(n, m, rho)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer radial order n, 0..MAX_ORDER. |
| `m` | number | none (dimensionless) | Dimensionless integer azimuthal order m with |m| <= n and n - |m| even. |
| `rho` | number | none (dimensionless) | Dimensionless radius rho, in [0, 1]. |

- **Result:** A single number. Dimensionless value.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ZERNIKE_RADIAL(2, 0, 0.5)
```

```text
-0.5
```

- **Method:** It uses the explicit radial polynomial and the cosine or sine of `m` times the angle.

### zernike_radial_with_derivative

- **In plain words:** Tells you the radial part of a Zernike term and its slope with respect to `rho`.

- **Call:** `=ORTHOPOLY.ZERNIKE_RADIAL_WITH_DERIVATIVE(n, m, rho)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer radial order n, 0..MAX_ORDER. |
| `m` | number | none (dimensionless) | Dimensionless integer azimuthal order m with |m| <= n and n - |m| even. |
| `rho` | number | none (dimensionless) | Dimensionless radius rho, in [0, 1]. |

- **Result:** A range that spills into the cells below and to the right. One dimensionless row in field order: value, derivative.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ZERNIKE_RADIAL_WITH_DERIVATIVE(2, 0, 0.5)
```

```text
spills 1 rows:
-0.5  2
```

- **Method:** It uses the explicit radial polynomial and the cosine or sine of `m` times the angle.

### zernike

- **In plain words:** Tells you the value of one Zernike term at a point given by radius and angle. Use it for one term at one point.

- **Call:** `=ORTHOPOLY.ZERNIKE(n, m, rho, theta)`
- **With options:** `=ORTHOPOLY.ZERNIKE(n, m, rho, theta, norm)`. Leave the option arguments out for the default.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer radial order n, 0..MAX_ORDER. |
| `m` | number | none (dimensionless) | Dimensionless integer azimuthal order m with |m| <= n and n - |m| even. |
| `rho` | number | none (dimensionless) | Dimensionless radius rho, in [0, 1]. |
| `theta` | number | radians | Angle theta in radians. |
| `norm` | number | none (dimensionless) | Optional dimensionless code: 0 unit term, 1 orthonormal term (default). |

- **Result:** A single number. Dimensionless value.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ZERNIKE(2, 0, 1, 0.3, 0)
```

```text
1
```

- **Method:** It uses the explicit radial polynomial and the cosine or sine of `m` times the angle.

### zernike_with_gradient

- **In plain words:** Tells you one Zernike term and its slopes in `x` and `y` at a point of the unit disc.

- **Call:** `=ORTHOPOLY.ZERNIKE_WITH_GRADIENT(n, m, x, y)`
- **With options:** `=ORTHOPOLY.ZERNIKE_WITH_GRADIENT(n, m, x, y, norm)`. Leave the option arguments out for the default.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer radial order n, 0..MAX_ORDER. |
| `m` | number | none (dimensionless) | Dimensionless integer azimuthal order m with |m| <= n and n - |m| even. |
| `x` | number | none (dimensionless) | Dimensionless coordinate x, with x^2 + y^2 <= 1. |
| `y` | number | none (dimensionless) | Dimensionless coordinate y, with x^2 + y^2 <= 1. |
| `norm` | number | none (dimensionless) | Optional dimensionless code: 0 unit term, 1 orthonormal term (default). |

- **Result:** A range that spills into the cells below and to the right. One dimensionless row in field order: value, d/dx, d/dy.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ZERNIKE_WITH_GRADIENT(1, 1, 0.5, 0.25, 0)
```

```text
spills 1 rows:
0.5  1  0
```

- **Method:** It uses the explicit radial polynomial and the cosine or sine of `m` times the angle.

### zernike_wavefront

- **In plain words:** Tells you the value of a wavefront that is a sum of Zernike terms with your coefficients. Use it to evaluate a measured or designed wavefront at a point.

- **Call:** `=ORTHOPOLY.ZERNIKE_WAVEFRONT(coeffs, rho, theta)`
- **With options:** `=ORTHOPOLY.ZERNIKE_WAVEFRONT(coeffs, rho, theta, order, norm)`. Leave the option arguments out for the default.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `coeffs` | range of cells | none (dimensionless) | Range of Zernike coefficients, counted row by row, at least one cell. |
| `rho` | number | none (dimensionless) | Dimensionless radius rho, in [0, 1]. |
| `theta` | number | radians | Angle theta in radians. |
| `order` | number | none (dimensionless) | Optional dimensionless code: 0 OSA/ANSI order (default), 1 Noll order. |
| `norm` | number | none (dimensionless) | Optional dimensionless code: 0 unit term, 1 orthonormal term (default). |

- **Result:** A single number. Wavefront value in the unit of the coefficients.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ZERNIKE_WAVEFRONT({0.5; 0; 0}, 1, 0.3, 0, 0)
```

```text
0.5
```

- **Method:** It adds the Zernike terms with your coefficients.

### zernike_wavefront_with_gradient

- **In plain words:** Tells you the value of a wavefront and its slopes in `x` and `y` at a point of the unit disc.

- **Call:** `=ORTHOPOLY.ZERNIKE_WAVEFRONT_WITH_GRADIENT(coeffs, x, y)`
- **With options:** `=ORTHOPOLY.ZERNIKE_WAVEFRONT_WITH_GRADIENT(coeffs, x, y, order, norm)`. Leave the option arguments out for the default.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `coeffs` | range of cells | none (dimensionless) | Range of Zernike coefficients, counted row by row, at least one cell. |
| `x` | number | none (dimensionless) | Dimensionless coordinate x, with x^2 + y^2 <= 1. |
| `y` | number | none (dimensionless) | Dimensionless coordinate y, with x^2 + y^2 <= 1. |
| `order` | number | none (dimensionless) | Optional dimensionless code: 0 OSA/ANSI order (default), 1 Noll order. |
| `norm` | number | none (dimensionless) | Optional dimensionless code: 0 unit term, 1 orthonormal term (default). |

- **Result:** A range that spills into the cells below and to the right. One row in field order: value, d/dx, d/dy, in the unit of the coefficients.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ZERNIKE_WAVEFRONT_WITH_GRADIENT({0; 0; 2}, 0.5, 0, 0, 0)
```

```text
spills 1 rows:
1  2  0
```

- **Method:** It adds the Zernike terms and their slopes.

### zernike_fit

- **In plain words:** Finds the Zernike coefficients that best match wavefront values sampled at points of the unit disc, by least squares. Use it to describe a measurement with a few numbers.

- **Call:** `=ORTHOPOLY.ZERNIKE_FIT(xs, ys, values, ncoeffs)`
- **With options:** `=ORTHOPOLY.ZERNIKE_FIT(xs, ys, values, ncoeffs, order, norm)`. Leave the option arguments out for the default.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `xs` | range of cells | none (dimensionless) | Dimensionless range of sample coordinates x, counted row by row. |
| `ys` | range of cells | none (dimensionless) | Dimensionless range of sample coordinates y; same cell count as xs. |
| `values` | range of cells | none (dimensionless) | Range of sampled wavefront values; same cell count as xs. |
| `ncoeffs` | number | none (dimensionless) | Dimensionless integer number of coefficients to fit, at least 1. |
| `order` | number | none (dimensionless) | Optional dimensionless code: 0 OSA/ANSI order (default), 1 Noll order. |
| `norm` | number | none (dimensionless) | Optional dimensionless code: 0 unit term, 1 orthonormal term (default). |

- **Result:** A range that spills into the cells below and to the right. Column of ncoeffs fitted coefficients in the unit of the values.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ZERNIKE_FIT({0; 0.5; -0.5; 0; 0.25; -0.25}, {0; 0; 0; 0.5; 0.25; -0.25}, {0.5; 0.5; 0.5; 0.5; 0.5; 0.5}, 2, 0, 0)
```

```text
spills 2 rows:
0.5
-1.03336367373e-17
```

- **Method:** It solves the least-squares problem by a QR factorisation; the call makes its own work memory.

### zernike_rms

- **In plain words:** Tells you the root-mean-square size of the wavefront without its piston term (the first coefficient).

- **Call:** `=ORTHOPOLY.ZERNIKE_RMS(coeffs)`
- **With options:** `=ORTHOPOLY.ZERNIKE_RMS(coeffs, order, norm)`. Leave the option arguments out for the default.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `coeffs` | range of cells | none (dimensionless) | Range of Zernike coefficients, counted row by row, at least one cell. |
| `order` | number | none (dimensionless) | Optional dimensionless code: 0 OSA/ANSI order (default), 1 Noll order. |
| `norm` | number | none (dimensionless) | Optional dimensionless code: 0 unit term, 1 orthonormal term (default). |

- **Result:** A single number. Root mean square in the unit of the coefficients.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ZERNIKE_RMS({0.5; 0.1; 0.2}, 0, 0)
```

```text
0.111803398875
```

- **Method:** It adds the squares of the coefficients, each with its mean square over the disc, and takes the root.

### zernike_rms_total

- **In plain words:** Tells you the root-mean-square size of the whole wavefront, with the piston term.

- **Call:** `=ORTHOPOLY.ZERNIKE_RMS_TOTAL(coeffs)`
- **With options:** `=ORTHOPOLY.ZERNIKE_RMS_TOTAL(coeffs, order, norm)`. Leave the option arguments out for the default.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `coeffs` | range of cells | none (dimensionless) | Range of Zernike coefficients, counted row by row, at least one cell. |
| `order` | number | none (dimensionless) | Optional dimensionless code: 0 OSA/ANSI order (default), 1 Noll order. |
| `norm` | number | none (dimensionless) | Optional dimensionless code: 0 unit term, 1 orthonormal term (default). |

- **Result:** A single number. Root mean square in the unit of the coefficients.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ZERNIKE_RMS_TOTAL({0.5; 0.1; 0.2}, 0, 0)
```

```text
0.512347538298
```

- **Method:** It adds the squares of the coefficients, each with its mean square over the disc, and takes the root.

### zernike_osa_to_nm

- **In plain words:** Tells you the radial order `n` and the azimuthal order `m` of an OSA/ANSI index.

- **Call:** `=ORTHOPOLY.ZERNIKE_OSA_TO_NM(j)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `j` | number | none (dimensionless) | Dimensionless integer index j, 0 or more. |

- **Result:** A range that spills into the cells below and to the right. One dimensionless row in field order: n, m.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ZERNIKE_OSA_TO_NM(4)
```

```text
spills 1 rows:
2  0
```

- **Method:** It uses the closed form of the index scheme; no loop over terms.

### zernike_noll_to_nm

- **In plain words:** Tells you the radial order `n` and the azimuthal order `m` of a Noll index.

- **Call:** `=ORTHOPOLY.ZERNIKE_NOLL_TO_NM(j)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `j` | number | none (dimensionless) | Dimensionless integer Noll index j, 1 or more. |

- **Result:** A range that spills into the cells below and to the right. One dimensionless row in field order: n, m.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ZERNIKE_NOLL_TO_NM(4)
```

```text
spills 1 rows:
2  0
```

- **Method:** It uses the closed form of the index scheme; no loop over terms.

### zernike_nm_to_osa

- **In plain words:** Tells you the OSA/ANSI index of the orders `n` and `m`.

- **Call:** `=ORTHOPOLY.ZERNIKE_NM_TO_OSA(n, m)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer radial order n, 0..MAX_ORDER. |
| `m` | number | none (dimensionless) | Dimensionless integer azimuthal order m with |m| <= n and n - |m| even. |

- **Result:** A single number. Dimensionless integer index.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ZERNIKE_NM_TO_OSA(2, 0)
```

```text
4
```

- **Method:** It uses the closed form of the index scheme; no loop over terms.

### zernike_nm_to_noll

- **In plain words:** Tells you the Noll index of the orders `n` and `m`.

- **Call:** `=ORTHOPOLY.ZERNIKE_NM_TO_NOLL(n, m)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | number | none (dimensionless) | Dimensionless integer radial order n, 0..MAX_ORDER. |
| `m` | number | none (dimensionless) | Dimensionless integer azimuthal order m with |m| <= n and n - |m| even. |

- **Result:** A single number. Dimensionless integer index.
- **Errors:**
  - `#NUM!` when a number or code argument is not allowed: an order above the degree, `x` outside [-1, 1], `rho` outside [0, 1], a point outside the unit disc, an option code that is not listed, or a value that is not a whole number. The hover message names the argument.
  - `#VALUE!` when a degree is above `MAX_ORDER`, when a range is empty, or when two ranges that must have the same size differ in size. Give a degree in range and ranges of the same size.
- **Example:**

```excel
=ORTHOPOLY.ZERNIKE_NM_TO_NOLL(2, 0)
```

```text
4
```

- **Method:** It uses the closed form of the index scheme; no loop over terms.

## Uncertainty (optional)

Existing formulas do not change: every function above keeps its name, its arguments and its result. This section is for a user who has measured inputs with a standard deviation.

The same name cannot work with a standard deviation, because a cell holds one number. Each function with a real input has a second function with `_U` at the end. The arguments are the degree `n`, the real inputs in the order of the plain function, then one standard deviation for each real input in the same order. The degree is exact and has no standard deviation.

The plain formula, then the formula with a standard deviation of 0.01 for `x`:

```excel
=ORTHOPOLY.LEGENDRE_P(5, 0.3)
```

```text
0.34538625
```

```excel
=ORTHOPOLY.LEGENDRE_P_U(5, 0.3, 0.01)
```

```text
spills 1 rows:
0.34538625  0.001685625
```

The result has one row for each output, with three cells: value, std_dev, note. The value has the same bits as the plain result. The std_dev has the unit of its input. The note cell is empty, or it holds the near_limit text when the nominal value plus or minus 2 standard deviations of an input leaves its range. For example, `lambda` of `GEGENBAUER_C` must be greater than -0.5:

```excel
=ORTHOPOLY.GEGENBAUER_C_U(3, -0.49, 0.3, 0.01, 0)
```

```text
spills 1 rows:
0.136355436  0.000199092  near_limit: input lambda is within 2 standard deviations of its limit or a corner
```

An output that is not available has `#N/A` in the first two cells and the reason in the note cell. A `_WITH_DERIVATIVE_U` function gives two rows: the value, then the derivative.

An empty standard deviation cell counts as 0 (an exact input). A standard deviation that is negative, infinite or not a number gives `#NUM!`, and the hover message names the standard deviation. Text gives `#VALUE!`. The inputs are independent.

These functions have a `_U` form, in the add-in and in the XLL:

| Function | Arguments | Rows |
|---|---|---|
| `CHEBYSHEV_T_U` | degree, 1 input, 1 standard deviation | 1 row |
| `CHEBYSHEV_T_WITH_DERIVATIVE_U` | degree, 1 input, 1 standard deviation | 2 rows |
| `CHEBYSHEV_U_U` | degree, 1 input, 1 standard deviation | 1 row |
| `CHEBYSHEV_U_WITH_DERIVATIVE_U` | degree, 1 input, 1 standard deviation | 2 rows |
| `GEGENBAUER_C_U` | degree, 2 inputs, 2 standard deviations | 1 row |
| `GEGENBAUER_C_WITH_DERIVATIVE_U` | degree, 2 inputs, 2 standard deviations | 2 rows |
| `HERMITE_H_U` | degree, 1 input, 1 standard deviation | 1 row |
| `HERMITE_H_WITH_DERIVATIVE_U` | degree, 1 input, 1 standard deviation | 2 rows |
| `HERMITE_HE_U` | degree, 1 input, 1 standard deviation | 1 row |
| `HERMITE_HE_WITH_DERIVATIVE_U` | degree, 1 input, 1 standard deviation | 2 rows |
| `JACOBI_P_U` | degree, 3 inputs, 3 standard deviations | 1 row |
| `JACOBI_P_WITH_DERIVATIVE_U` | degree, 3 inputs, 3 standard deviations | 2 rows |
| `LAGUERRE_L_U` | degree, 1 input, 1 standard deviation | 1 row |
| `LAGUERRE_L_WITH_DERIVATIVE_U` | degree, 1 input, 1 standard deviation | 2 rows |
| `GEN_LAGUERRE_L_U` | degree, 2 inputs, 2 standard deviations | 1 row |
| `GEN_LAGUERRE_L_WITH_DERIVATIVE_U` | degree, 2 inputs, 2 standard deviations | 2 rows |
| `LEGENDRE_P_U` | degree, 1 input, 1 standard deviation | 1 row |
| `LEGENDRE_P_WITH_DERIVATIVE_U` | degree, 1 input, 1 standard deviation | 2 rows |

For the range functions (`_ALL`, the Gauss rules, the series) and for `RECURRENCE_COEFFICIENTS` there is no `_U` function. Functions that Excel does not have today (`Family::check`, `Family::support`, `Family::is_symmetric`) are not in scope.

## Errors

The wrapper raises a structured error with an ABI status, an argument name and a
reason. The add-in maps it to an Excel error cell:

| Wrapper error | Excel cell |
|---|---|
| status `INVALID_INPUT` (argument out of its range, a degree that is not an integer in `0..MAX_ORDER`) or the code `no_value` | `#NUM!` |
| every other status (`LENGTH_MISMATCH` for two ranges of different size, `EMPTY_SLICE`, `UNKNOWN_FAMILY`, `ORDER_TOO_LARGE`, `NO_CONVERGENCE`, and the rest) | `#VALUE!` |

The hover message of the error cell is `<argument>: <reason>`, for example
`n: must be an integer in 0..MAX_ORDER` or `weights: ranges differ in size`.
An error that is not from the wrapper is not mapped: Excel shows its own error.

## Number types

- The add-in has only double-precision functions (`f64`). It has no single-precision (`f32`) functions. An Excel cell holds a double-precision number.
- A degree or an index (`n`, `k`) must be a whole number from 0 to `MAX_ORDER`.
- `code` of the recurrence functions is a whole number that names a family: 0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H, 4 Hermite He, 5 Laguerre, 6 Gegenbauer, 7 Jacobi.

## Accuracy

The library is checked against reference values that were computed at 60 digits, and against a second source. The [validation report](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/validation-report.json) lists each routine that has reference rows, for the type `f64`. Its largest error against the 60-digit values is 3.58 (gen_laguerre_l); its largest derivative error is 5.317 (gen_laguerre_l_with_derivative). These are scaled errors, so do not compare them with absolute errors. A measured result is not a promise for each accepted input. Excel shows 15 digits at most. The add-in returns the same bits as the library.

Not in this language: chebyshev_t_u, chebyshev_t_propagate, chebyshev_t_with_derivative_u, chebyshev_t_with_derivative_propagate, chebyshev_u_with_derivative_u, chebyshev_u_with_derivative_propagate, gegenbauer_c_u, gegenbauer_c_propagate, gegenbauer_c_with_derivative_u, gegenbauer_c_with_derivative_propagate, hermite_h_u, hermite_h_propagate, hermite_h_with_derivative_u, hermite_h_with_derivative_propagate, hermite_he_u, hermite_he_propagate, hermite_he_with_derivative_u, hermite_he_with_derivative_propagate, jacobi_p_u, jacobi_p_propagate, jacobi_p_with_derivative_u, jacobi_p_with_derivative_propagate, laguerre_l_u, laguerre_l_propagate, laguerre_l_with_derivative_u, laguerre_l_with_derivative_propagate, gen_laguerre_l_u, gen_laguerre_l_propagate, gen_laguerre_l_with_derivative_u, gen_laguerre_l_with_derivative_propagate, legendre_p_u, legendre_p_propagate, legendre_p_with_derivative_u, legendre_p_with_derivative_propagate, recurrence_coefficients_u, recurrence_coefficients_propagate

## Release notes

- **Unreleased:** nothing yet.
- **0.1.1 (2026-12-08):** the version number of the repository is 0.1.1. The functions do not change.
- **0.1.0 (2026-12-08):** the first version. The Excel add-in has 45 functions `ORTHOPOLY.*`: polynomial values (with derivatives and lists of orders), recurrence coefficients, Gauss rules, series sums and rules for weighted points. The add-in and the XLL route are in this repository.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-orthopoly/blob/main/CHANGELOG.md).

## Help

To report a fault or ask a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-orthopoly/issues).

## Technical notes

The Office add-in is a thin layer over the WebAssembly module and JavaScript wrapper of [docs/wasm.md](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/wasm.md). It has no algorithm of its own. The XLL route has its own page: [docs/excel-xll.md](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel-xll.md).

### How it works

- `excel/src/functions.html` is the shared runtime page (the manifest sets
  `SharedRuntime` and `CustomFunctionsRuntime`; runtime lifetime `long`). It loads
  `excel/src/register.ts`.
- `register.ts` waits for `Office.onReady()`, fetches
  `ricemath_orthopoly_wasm.wasm` next to the page, loads it with
  `wasm/js/orthopoly.js`, gives it to `setEngine`, installs an error factory that
  makes `CustomFunctions.Error` values, and calls `CustomFunctions.associate`
  once for each id.
- `excel/src/functions.ts` holds one exported function per id. Its JSDoc block
  (`@customfunction`, `@param`, `@returns`) is the source of
  `excel/generated/functions.json`; `node excel/tools/addin.mjs functions-json`
  writes the file and `--check` fails when it is not current.
- The Rust bits: each function calls the `f64` side of the wrapper, which calls
  the WebAssembly module, which calls the C ABI of `capi/`, which calls the Rust
  function named in the table. The Node tests check that the add-in returns the
  same bits as the wrapper and as the fixture results.

### Manifest and checks

The `https://localhost:3000/` URLs in `excel/manifest.xml` are placeholders for the
sideload; replace them when the add-in is hosted. The online check
`office-addin-manifest validate` is an owner check; the gate runs only the offline
`node excel/tools/addin.mjs check-manifest`.

### Lint and tests

The gate (`tools/gate.sh`) runs these Excel steps:

- `node excel/tools/addin.mjs functions-json --check`
- `tsc -p excel/tsconfig.json --noEmit`, and `tsc --strict --noEmit` over `excel/tests/*.test.ts`
- `eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests`
  (typescript-eslint strict) and `prettier --config excel/package.json --check excel`
- `node excel/tools/addin.mjs check-manifest`
- `node --experimental-strip-types --test excel/tests/*.test.ts`, with
  `RICEMATH_ORTHOPOLY_WASM` naming the module and `RICEMATH_ORTHOPOLY_RESULTS` the
  fixture results; no Excel is needed
- `node excel/tools/addin.mjs build target/excel/dist`

The tools are not in the repository. Install them once on the host:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

A lint exception must be on one line, with a rule name and a reason after `--`:

```ts
// eslint-disable-next-line @typescript-eslint/no-non-null-assertion -- reason in words
```

The gate rejects every other `eslint-disable` form under `excel/`.

### The example program

[`excel/examples/example.ts`](https://github.com/ricemath/ricemath-orthopoly/blob/main/excel/examples/example.ts) loads the module named
by its first argument, gives it to `setEngine` and prints a small sheet: formulas
of five modules with their values (12 significant digits, as the General format
shows them), one spilled Gauss rule, and two error cells with their hover
messages. Run it with the module copied by the gate:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_orthopoly_wasm.wasm
```

`excel/tests/docs.test.ts` keeps the block below equal to the output.

<!-- expected output of excel/examples/example.ts -->
```text
Cell  Formula                                  Result
A1    =ORTHOPOLY.LEGENDRE_P(3, 0.3)            -0.3825
A2    =ORTHOPOLY.CHEBYSHEV_T(7, 0.3)           -0.8461632
A3    =ORTHOPOLY.HERMITE_H(4, 1.5)             -15
A4    =ORTHOPOLY.JACOBI_P(2, 0.5, 1.5, 0.25)   -0.703125
A5    =ORTHOPOLY.GAUSS_LEGENDRE(C1:C3, D1:D3)  spills 3 rows:
                                               -0.774596669241  0.555555555556
                                               0  0.888888888889
                                               0.774596669241  0.555555555556
A6    =ORTHOPOLY.LEGENDRE_P(-1, 0.3)           #NUM!  (hover: n: must be an integer in 0..MAX_ORDER)
A7    =ORTHOPOLY.GAUSS_LEGENDRE(C1:C2, D1:D3)  #VALUE!  (hover: weights: ranges differ in size)
```

The source:

```ts
// Print a small sheet of ORTHOPOLY formulas and their cells, as an Excel user sees them.
// Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/orthopoly.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import type { ExcelErrorCode } from "../src/engine.ts";
import * as f from "../src/functions.ts";

/** An Excel error cell: the code in the cell and the hover message. */
class CellError extends Error {
  code: ExcelErrorCode;
  constructor(code: ExcelErrorCode, message: string) {
    super(message);
    this.code = code;
  }
}

const path = process.argv[2];
if (!path) throw new Error("usage: example.ts <ricemath_orthopoly_wasm.wasm>");
setEngine(await load(await readFile(path)));
setErrorFactory((code: ExcelErrorCode, message: string): Error => new CellError(code, message));

/** Show a number as the General format shows it, with 12 significant digits. */
const show = (value: number): string => String(Number(value.toPrecision(12)));
const range = (n: number): number[][] => Array.from({ length: n }, (): number[] => [0]);

const rows: [string, string, () => number | number[][]][] = [
  ["A1", "=ORTHOPOLY.LEGENDRE_P(3, 0.3)", () => f.legendre_p(3, 0.3)],
  ["A2", "=ORTHOPOLY.CHEBYSHEV_T(7, 0.3)", () => f.chebyshev_t(7, 0.3)],
  ["A3", "=ORTHOPOLY.HERMITE_H(4, 1.5)", () => f.hermite_h(4, 1.5)],
  ["A4", "=ORTHOPOLY.JACOBI_P(2, 0.5, 1.5, 0.25)", () => f.jacobi_p(2, 0.5, 1.5, 0.25)],
  ["A5", "=ORTHOPOLY.GAUSS_LEGENDRE(C1:C3, D1:D3)", () => f.gauss_legendre(range(3), range(3))],
  ["A6", "=ORTHOPOLY.LEGENDRE_P(-1, 0.3)", () => f.legendre_p(-1, 0.3)],
  ["A7", "=ORTHOPOLY.GAUSS_LEGENDRE(C1:C2, D1:D3)", () => f.gauss_legendre(range(2), range(3))],
];

console.log("Cell  Formula                                  Result");
for (const [cell, formula, run] of rows) {
  const head = `${cell.padEnd(6)}${formula.padEnd(41)}`;
  try {
    const value = run();
    if (typeof value === "number") {
      console.log(`${head}${show(value)}`);
    } else {
      console.log(`${head}spills ${String(value.length)} rows:`);
      for (const row of value) console.log(`${" ".repeat(47)}${row.map(show).join("  ")}`);
    }
  } catch (error) {
    if (!(error instanceof CellError)) throw error;
    console.log(`${head}${error.code}  (hover: ${error.message})`);
  }
}
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
