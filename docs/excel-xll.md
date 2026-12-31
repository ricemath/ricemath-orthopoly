# Excel XLL add-in

The XLL is a native Excel add-in made from the C library (see [c-api.md](c-api.md)). It registers one
worksheet function (UDF) for each numerical routine of the C library. The source is in
[`excel-xll/`](../excel-xll/): `src/xll.c` holds the UDFs, `src/udf_list.h` the list of UDFs and
`src/xll_abi.h` the Excel declarations.

The main page for Excel, with a section for every function (call, inputs, result, errors and an example), is [docs/excel.md](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md). This page keeps the install steps and the technical text of the XLL route.

## Install

- 64-bit Excel for Windows only. The XLL does not load in 32-bit Excel, Excel for Mac or Excel on the web.
- The add-in is never code-signed.
- Build it from this repository.

### Build

Building the add-in needs mingw-w64 (`x86_64-w64-mingw32-gcc`) and the Rust target
`x86_64-pc-windows-gnu`. Build the C library as a static library for `x86_64-pc-windows-gnu`, then link
`excel-xll/src/xll.c` with it. The output is `target/xll/ricemath_orthopoly.xll`. The XLL needs no other DLL of this project.

### Install and unblock

Do these steps by hand on a Windows computer with 64-bit Excel.

1. Copy `ricemath_orthopoly.xll` to a trusted folder, for example a folder that you list in
   File > Options > Trust Center > Trust Center Settings > Trusted Locations.
2. The add-in is never code-signed. When the file comes from a download, a mail or a network share,
   Windows marks it as blocked. Right-click the file, select Properties, tick **Unblock** on the General
   tab, and select OK.
3. In Excel, select File > Options > Add-ins. In the Manage box, select Excel Add-ins, then Go.
4. Select Browse, select `ricemath_orthopoly.xll`, and select OK. Make sure that the add-in is ticked.
5. Windows SmartScreen or Excel can warn that the add-in is not signed. Continue only when you built the
   file yourself or you trust its source.

## Which route

There are two routes from Excel to this library:

- The Office.js add-in (in `excel/`, where it exists) runs in Excel on the web, on Mac and on Windows. It
  needs a web server for its files.
- The XLL runs in Excel desktop for Windows only. It needs no web server, and it is faster on large sheets,
  because each call goes directly to native code.

Both routes use the same names `ORTHOPOLY.<ID>`. Load only one of them in Excel at a time.

## Functions

All arguments and results are dimensionless numbers. In the table:

- `n` and `k` are a degree or an index: a whole number from 0 to 1048576.
- `x` is the coordinate; `a` is the Gegenbauer `lambda` or the generalized Laguerre `alpha`; `alpha` and
  `beta` are the Jacobi parameters, or ranges of recurrence coefficients for the routines that take ranges.
- `range` is a range whose cell count sets how many degrees are returned (degrees 0 to count-1).
- `nodes`, `weights` and `work` are ranges whose cell count is the rule size `n`; the cell values are not
  read. For `STIELTJES` and `LANCZOS`, `nodes` and `weights` hold the discrete measure, `alpha` and `beta`
  set the output size `m`, and `work` has `2*m` cells.
- `coefficients` is a range of series coefficients.
- A result with more than one value is a dynamic array (a row, or a column for the `_ALL` functions).

`family` is the number of a parameter-free family (the `RM_ORTHOPOLY_FAMILY_` values of the C header):
0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H, 4 Hermite He, 5 Laguerre, 6 Gegenbauer,
7 Jacobi. The XLL passes the parameters 0 and 0 for families 6 and 7.

| Excel name | Arguments | Result | C function |
| --- | --- | --- | --- |
| `ORTHOPOLY.CHEBYSHEV_SERIES` | coefficients, x | one number | `rm_orthopoly_chebyshev_series` |
| `ORTHOPOLY.CHEBYSHEV_T` | n, x | one number | `rm_orthopoly_chebyshev_t` |
| `ORTHOPOLY.CHEBYSHEV_T_ALL` | x, range | column: degrees 0 to count-1 | `rm_orthopoly_chebyshev_t_all` |
| `ORTHOPOLY.CHEBYSHEV_T_WITH_DERIVATIVE` | n, x | row: value, derivative | `rm_orthopoly_chebyshev_t_with_derivative` |
| `ORTHOPOLY.CHEBYSHEV_U` | n, x | one number | `rm_orthopoly_chebyshev_u` |
| `ORTHOPOLY.CHEBYSHEV_U_ALL` | x, range | column: degrees 0 to count-1 | `rm_orthopoly_chebyshev_u_all` |
| `ORTHOPOLY.CHEBYSHEV_U_WITH_DERIVATIVE` | n, x | row: value, derivative | `rm_orthopoly_chebyshev_u_with_derivative` |
| `ORTHOPOLY.GAUSS_CHEBYSHEV_T` | nodes, weights | row: n nodes, then n weights | `rm_orthopoly_gauss_chebyshev_t` |
| `ORTHOPOLY.GAUSS_CHEBYSHEV_U` | nodes, weights | row: n nodes, then n weights | `rm_orthopoly_gauss_chebyshev_u` |
| `ORTHOPOLY.GAUSS_FROM_RECURRENCE` | alpha, beta, nodes, weights, work | row: n nodes, then n weights | `rm_orthopoly_gauss_from_recurrence` |
| `ORTHOPOLY.GAUSS_GEGENBAUER` | a, nodes, weights, work | row: n nodes, then n weights | `rm_orthopoly_gauss_gegenbauer` |
| `ORTHOPOLY.GAUSS_GEN_LAGUERRE` | a, nodes, weights, work | row: n nodes, then n weights | `rm_orthopoly_gauss_gen_laguerre` |
| `ORTHOPOLY.GAUSS_HERMITE` | nodes, weights, work | row: n nodes, then n weights | `rm_orthopoly_gauss_hermite` |
| `ORTHOPOLY.GAUSS_HERMITE_E` | nodes, weights, work | row: n nodes, then n weights | `rm_orthopoly_gauss_hermite_e` |
| `ORTHOPOLY.GAUSS_JACOBI` | alpha, beta, nodes, weights, work | row: n nodes, then n weights | `rm_orthopoly_gauss_jacobi` |
| `ORTHOPOLY.GAUSS_LAGUERRE` | nodes, weights, work | row: n nodes, then n weights | `rm_orthopoly_gauss_laguerre` |
| `ORTHOPOLY.GAUSS_LEGENDRE` | nodes, weights | row: n nodes, then n weights | `rm_orthopoly_gauss_legendre` |
| `ORTHOPOLY.GAUSS_LOBATTO_LEGENDRE` | nodes, weights | row: n nodes, then n weights | `rm_orthopoly_gauss_lobatto_legendre` |
| `ORTHOPOLY.GAUSS_RADAU_LEGENDRE` | nodes, weights | row: n nodes, then n weights | `rm_orthopoly_gauss_radau_legendre` |
| `ORTHOPOLY.GEGENBAUER_C` | n, a, x | one number | `rm_orthopoly_gegenbauer_c` |
| `ORTHOPOLY.GEGENBAUER_C_ALL` | a, x, range | column: degrees 0 to count-1 | `rm_orthopoly_gegenbauer_c_all` |
| `ORTHOPOLY.GEGENBAUER_C_WITH_DERIVATIVE` | n, a, x | row: value, derivative | `rm_orthopoly_gegenbauer_c_with_derivative` |
| `ORTHOPOLY.GEN_LAGUERRE_L` | n, a, x | one number | `rm_orthopoly_gen_laguerre_l` |
| `ORTHOPOLY.GEN_LAGUERRE_L_ALL` | a, x, range | column: degrees 0 to count-1 | `rm_orthopoly_gen_laguerre_l_all` |
| `ORTHOPOLY.GEN_LAGUERRE_L_WITH_DERIVATIVE` | n, a, x | row: value, derivative | `rm_orthopoly_gen_laguerre_l_with_derivative` |
| `ORTHOPOLY.HERMITE_H` | n, x | one number | `rm_orthopoly_hermite_h` |
| `ORTHOPOLY.HERMITE_HE` | n, x | one number | `rm_orthopoly_hermite_he` |
| `ORTHOPOLY.HERMITE_HE_ALL` | x, range | column: degrees 0 to count-1 | `rm_orthopoly_hermite_he_all` |
| `ORTHOPOLY.HERMITE_HE_WITH_DERIVATIVE` | n, x | row: value, derivative | `rm_orthopoly_hermite_he_with_derivative` |
| `ORTHOPOLY.HERMITE_H_ALL` | x, range | column: degrees 0 to count-1 | `rm_orthopoly_hermite_h_all` |
| `ORTHOPOLY.HERMITE_H_WITH_DERIVATIVE` | n, x | row: value, derivative | `rm_orthopoly_hermite_h_with_derivative` |
| `ORTHOPOLY.JACOBI_P` | n, alpha, beta, x | one number | `rm_orthopoly_jacobi_p` |
| `ORTHOPOLY.JACOBI_P_ALL` | alpha, beta, x, range | column: degrees 0 to count-1 | `rm_orthopoly_jacobi_p_all` |
| `ORTHOPOLY.JACOBI_P_WITH_DERIVATIVE` | n, alpha, beta, x | row: value, derivative | `rm_orthopoly_jacobi_p_with_derivative` |
| `ORTHOPOLY.LAGUERRE_L` | n, x | one number | `rm_orthopoly_laguerre_l` |
| `ORTHOPOLY.LAGUERRE_L_ALL` | x, range | column: degrees 0 to count-1 | `rm_orthopoly_laguerre_l_all` |
| `ORTHOPOLY.LAGUERRE_L_WITH_DERIVATIVE` | n, x | row: value, derivative | `rm_orthopoly_laguerre_l_with_derivative` |
| `ORTHOPOLY.LANCZOS` | nodes, weights, alpha, beta, work | row: m alpha, then m beta | `rm_orthopoly_lanczos` |
| `ORTHOPOLY.LEGENDRE_P` | n, x | one number | `rm_orthopoly_legendre_p` |
| `ORTHOPOLY.LEGENDRE_P_ALL` | x, range | column: degrees 0 to count-1 | `rm_orthopoly_legendre_p_all` |
| `ORTHOPOLY.LEGENDRE_P_WITH_DERIVATIVE` | n, x | row: value, derivative | `rm_orthopoly_legendre_p_with_derivative` |
| `ORTHOPOLY.LEGENDRE_SERIES` | coefficients, x | one number | `rm_orthopoly_legendre_series` |
| `ORTHOPOLY.RECURRENCE_COEFFICIENTS` | family, k | row: alpha, beta | `rm_orthopoly_recurrence_coefficients` |
| `ORTHOPOLY.RECURRENCE_TABLE` | family, alpha, beta | row: n alpha, then n beta | `rm_orthopoly_recurrence_table` |
| `ORTHOPOLY.STIELTJES` | nodes, weights, alpha, beta, work | row: m alpha, then m beta | `rm_orthopoly_stieltjes` |

## Errors

- `#NUM!`: a degree or index that is negative, not a whole number or larger than 1048576; a family number
  that is not a whole number from 0 to 1000; and the C statuses 1 (invalid input, for example a NaN or an
  infinite coordinate), 2 (order too large) and 5 (no convergence).
- `#VALUE!`: an argument that is not a range where a range is needed; an empty range; ranges of different
  sizes; a range of more than 65536 cells for the rule and series functions; and every other C status.

## The declarations

`excel-xll/src/xll_abi.h` declares only the parts of the Excel C API that the XLL uses: the `XLOPER12`
operand, the type and error codes, and the numbers of `xlfRegister`, `xlCoerce`, `xlFree` and `xlGetName`.
It is our own text, written from Microsoft's public reference of the Excel C API. No file of the Microsoft
Excel SDK (for example `xlcall.h` or `xlcall.cpp`) is in the tree, and the build fetches none, so the
licence of the repository covers the declarations. `_Static_assert` checks pin the Win64 layout: an
`XLOPER12` has 32 bytes and its type field is at offset 24. The XLL finds the Excel callback
`MdCallBack12` in the host process with `GetProcAddress`.

## Example

In Excel, `=ORTHOPOLY.LEGENDRE_P(5, 0.3)` gives the Legendre polynomial of degree 5 at 0.3. The harness
calls three UDFs of different modules and one case with an error, and prints each result with 12
significant digits. The output is the block below.

<!-- expected output of the XLL harness example -->
```text
=ORTHOPOLY.LEGENDRE_P(5, 0.3) -> 0.34538625
=ORTHOPOLY.HERMITE_H(4, 0.7) -> -7.6784
=ORTHOPOLY.JACOBI_P(3, 0.5, 0.25, 0.3) -> -0.548221679687
=ORTHOPOLY.LEGENDRE_P(-1, 0.3) -> #NUM!
```

## Uncertainty (optional)

Existing formulas do not change: every function above keeps its name, its arguments and its result. This
section is for a user who has measured inputs with a standard deviation.

The same name cannot work with a standard deviation, because a cell holds one number. Each function that
takes a real input has a second function with `_U` at the end. The arguments are the degree `n`, the real
inputs in the order of the plain function, then one standard deviation for each real input in the same
order. The degree is exact and has no standard deviation.

| Plain formula | Formula with standard deviations |
|---|---|
| `=ORTHOPOLY.LEGENDRE_P(5, 0.3)` | `=ORTHOPOLY.LEGENDRE_P_U(5, 0.3, 0.01)` |
| `=ORTHOPOLY.JACOBI_P(3, 0.5, 0.25, 0.3)` | `=ORTHOPOLY.JACOBI_P_U(3, 0.5, 0.25, 0.3, 0.01, 0.01, 0.01)` |

The result is a row for each output with three cells: value, std_dev, note. The value has the same bits as the
plain result. The std_dev has the unit of its input. The note cell is empty, or it holds the text of the
near_limit warning when the nominal value plus or minus 2 standard deviations of an input leaves its range.
An output that is not available has `#N/A` in the first two cells and the reason in the note cell. A
`_WITH_DERIVATIVE_U` function gives two rows: the value, then the derivative.

An empty standard deviation cell counts as 0 (an exact input). A standard deviation that is negative,
infinite or NaN gives `#NUM!`; text gives `#VALUE!`. An XLL cannot attach text to an error cell, so the
reason of a refused call is not shown. The inputs are independent.

| Id | Arguments | Result |
|---|---|---|
| `ORTHOPOLY.CHEBYSHEV_T_U` | 1 degree, 1 input, 1 standard deviation | 1 row |
| `ORTHOPOLY.CHEBYSHEV_T_WITH_DERIVATIVE_U` | 1 degree, 1 input, 1 standard deviation | 2 rows |
| `ORTHOPOLY.CHEBYSHEV_U_U` | 1 degree, 1 input, 1 standard deviation | 1 row |
| `ORTHOPOLY.CHEBYSHEV_U_WITH_DERIVATIVE_U` | 1 degree, 1 input, 1 standard deviation | 2 rows |
| `ORTHOPOLY.LEGENDRE_P_U` | 1 degree, 1 input, 1 standard deviation | 1 row |
| `ORTHOPOLY.LEGENDRE_P_WITH_DERIVATIVE_U` | 1 degree, 1 input, 1 standard deviation | 2 rows |
| `ORTHOPOLY.HERMITE_H_U` | 1 degree, 1 input, 1 standard deviation | 1 row |
| `ORTHOPOLY.HERMITE_H_WITH_DERIVATIVE_U` | 1 degree, 1 input, 1 standard deviation | 2 rows |
| `ORTHOPOLY.HERMITE_HE_U` | 1 degree, 1 input, 1 standard deviation | 1 row |
| `ORTHOPOLY.HERMITE_HE_WITH_DERIVATIVE_U` | 1 degree, 1 input, 1 standard deviation | 2 rows |
| `ORTHOPOLY.LAGUERRE_L_U` | 1 degree, 1 input, 1 standard deviation | 1 row |
| `ORTHOPOLY.LAGUERRE_L_WITH_DERIVATIVE_U` | 1 degree, 1 input, 1 standard deviation | 2 rows |
| `ORTHOPOLY.GEGENBAUER_C_U` | 1 degree, 2 inputs, 2 standard deviations | 1 row |
| `ORTHOPOLY.GEGENBAUER_C_WITH_DERIVATIVE_U` | 1 degree, 2 inputs, 2 standard deviations | 2 rows |
| `ORTHOPOLY.GEN_LAGUERRE_L_U` | 1 degree, 2 inputs, 2 standard deviations | 1 row |
| `ORTHOPOLY.GEN_LAGUERRE_L_WITH_DERIVATIVE_U` | 1 degree, 2 inputs, 2 standard deviations | 2 rows |
| `ORTHOPOLY.JACOBI_P_U` | 1 degree, 3 inputs, 3 standard deviations | 1 row |
| `ORTHOPOLY.JACOBI_P_WITH_DERIVATIVE_U` | 1 degree, 3 inputs, 3 standard deviations | 2 rows |
| `ORTHOPOLY.RECURRENCE_COEFFICIENTS_U` | family, k, a, b, 2 standard deviations | 2 rows: alpha, beta |

`ORTHOPOLY.RECURRENCE_COEFFICIENTS_U(family, k, a, b, std_a, std_b)` is the XLL form of `recurrence_coefficients_u` and `recurrence_coefficients_propagate`: it gives two rows (alpha, then beta), each with value, std_dev and note. A parameter that the family does not use is exact (give 0 and an empty standard deviation). A negative or non-finite standard deviation, a bad family number or a bad index gives `#NUM!`; text in a standard deviation cell gives `#VALUE!`.

The harness checks every `_U` function, including the recurrence rows, against `tests/data/uncertain_reference.tsv`.

## Technical notes

### Lint and tests

The gate runs these steps on `excel-xll/`:

- gcc (mingw-w64) with `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion
  -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef
  -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer`.
- clang-tidy with `excel-xll/.clang-tidy` (warnings are errors), and cppcheck with `--platform=win64` and
  `--error-exitcode=1`.
- The harness `excel-xll/tests/harness.c` under wine. It plays the part of Excel: it loads the XLL, answers
  the callbacks, checks the registration of every UDF, calls every UDF, replays every fixture row through the
  UDFs (`excel-xll/tests/replay.c`) and checks this document (`excel-xll/tests/docs.c`).

The wine prefix is `target/xll/wine`, so the run does not change your own wine setup. The gate sets
`WINEDEBUG=-all` and `WINEDLLOVERRIDES="mscoree,mshtml="`, so wine does not ask to install Mono or Gecko.

A lint exception is written only on the line that needs it: `// NOLINT(<check>) -- <reason>` for
clang-tidy, and `// cppcheck-suppress <id> -- <reason>` for cppcheck (the gate passes `--inline-suppr`).

## Extended functions

See [the XLL function reference](../excel-xll/README.md) for arguments, flags and limits.

- `ORTHOPOLY.ASSOC_LEGENDRE_P`: value.
- `ORTHOPOLY.ASSOC_LEGENDRE_P_WITH_DTHETA`: row: value, derivative in theta.
- `ORTHOPOLY.ASSOC_LEGENDRE_P_ALL`: column: triangular table, index l*(l+1)/2+m.
- `ORTHOPOLY.ASSOC_LEGENDRE_P_ORTHONORMAL`: value.
- `ORTHOPOLY.ASSOC_LEGENDRE_P_ORTHONORMAL_WITH_DTHETA`: row: value, derivative in theta.
- `ORTHOPOLY.ASSOC_LEGENDRE_P_ORTHONORMAL_ALL`: column: triangular table, index l*(l+1)/2+m.
- `ORTHOPOLY.ASSOC_LEGENDRE_P_SCHMIDT`: value.
- `ORTHOPOLY.ASSOC_LEGENDRE_P_SCHMIDT_WITH_DTHETA`: row: value, derivative in theta.
- `ORTHOPOLY.ASSOC_LEGENDRE_P_SCHMIDT_ALL`: column: triangular table, index l*(l+1)/2+m.
- `ORTHOPOLY.COMPLEX_SPHERICAL_HARMONIC`: row: real, imaginary.
- `ORTHOPOLY.REAL_SPHERICAL_HARMONIC`: value.
- `ORTHOPOLY.FAMILY_CHECK`: 1 if valid; otherwise Excel error.
- `ORTHOPOLY.FAMILY_IS_SYMMETRIC`: 1 if symmetric, otherwise 0.
- `ORTHOPOLY.FAMILY_SUPPORT`: row: lower, upper; infinite endpoints are text.
- `ORTHOPOLY.VERSION`: version text.
- `ORTHOPOLY.MAX_ORDER`: maximum supported order.
- `ORTHOPOLY.ZERNIKE`: value.
- `ORTHOPOLY.ZERNIKE_WITH_GRADIENT`: row: value, dx, dy.
- `ORTHOPOLY.ZERNIKE_RADIAL`: value.
- `ORTHOPOLY.ZERNIKE_RADIAL_WITH_DERIVATIVE`: row: value, radial derivative.
- `ORTHOPOLY.ZERNIKE_WAVEFRONT`: value.
- `ORTHOPOLY.ZERNIKE_WAVEFRONT_WITH_GRADIENT`: row: value, dx, dy.
- `ORTHOPOLY.ZERNIKE_RMS`: RMS excluding piston.
- `ORTHOPOLY.ZERNIKE_RMS_TOTAL`: RMS including piston.
- `ORTHOPOLY.ZERNIKE_FIT`: column: fitted coefficients.
- `ORTHOPOLY.ZERNIKE_FIT_WORK_LEN`: required C workspace length.
- `ORTHOPOLY.ZERNIKE_OSA_TO_NM`: row: n, m.
- `ORTHOPOLY.ZERNIKE_NM_TO_OSA`: index.
- `ORTHOPOLY.ZERNIKE_NOLL_TO_NM`: row: n, m.
- `ORTHOPOLY.ZERNIKE_NM_TO_NOLL`: index.
