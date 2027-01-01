# Excel Office.js add-in

The worksheet functions run over the WebAssembly wrapper in the `ORTHOPOLY` namespace.
See the [Excel page](../docs/excel.md) for installation and the full function reference.

| Formula                                     | Result                                                            |
| ------------------------------------------- | ----------------------------------------------------------------- |
| `ORTHOPOLY.FAMILY_CHECK(code, a, b)`        | 1 when the family parameters are valid; an Excel error otherwise. |
| `ORTHOPOLY.FAMILY_IS_SYMMETRIC(code, a, b)` | 1 for a symmetric weight, 0 otherwise; parameters are unchecked.  |

Family codes are 0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H,
4 Hermite He, 5 Laguerre, 6 Gegenbauer and 7 Jacobi. Optional parameters default
to zero: `a` is alpha for Laguerre and Jacobi or lambda for Gegenbauer; `b` is
beta for Jacobi. Call `FAMILY_CHECK` before the symmetry query to validate them.

`family_support` has no numeric worksheet function because Excel cells cannot
represent the infinite support endpoints of Hermite and Laguerre families.
`zernike_fit_work_len` has no worksheet function because `ZERNIKE_FIT` allocates
its own WebAssembly scratch buffer; the sheet cannot supply that buffer.
These exceptions are recorded in [language coverage](../docs/language-coverage.md).
