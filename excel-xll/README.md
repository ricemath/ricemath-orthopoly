# Excel XLL functions

This native add-in calls the C library and registers worksheet functions under `ORTHOPOLY`.
See [installation and existing functions](../docs/excel-xll.md).

Degrees and indices must be integers from 0 to 1048576. Signed orders `m` can also be negative.
`phase`: 0 includes the Condon-Shortley phase, 1 omits it. `norm`: 0 is unit, 1 is orthonormal.
`order`: 0 is OSA, 1 is Noll. Angles are in radians; all quantities are dimensionless.
Family numbers are 0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H, 4 Hermite He,
5 Laguerre (a), 6 Gegenbauer (a), 7 Jacobi (a, b).

Coefficient and point arguments are numeric ranges of at most 65536 cells, flattened in row order.
Associated tables are capped at 65536 entries. Fit ranges must have equal lengths. `count` sets
its coefficient count; its internal workspace must fit 131072 doubles. No caller workspace is needed.
Invalid scalar domains, integer inputs, flags or excessive workspace yield `#NUM!`;
invalid ranges and lengths yield `#VALUE!`. Other C errors follow the existing XLL mapping.
Infinite support endpoints use the text `-Infinity` and `Infinity` because Excel cells require finite numbers.
Spilled results need an unobstructed output range. Calls do not modify input ranges.

| Excel name | Arguments | Result |
| --- | --- | --- |
| `ORTHOPOLY.ASSOC_LEGENDRE_P` | l, m, x, phase | value |
| `ORTHOPOLY.ASSOC_LEGENDRE_P_WITH_DTHETA` | l, m, theta, phase | row: value, derivative in theta |
| `ORTHOPOLY.ASSOC_LEGENDRE_P_ALL` | lmax, x, phase | column: triangular table, index l*(l+1)/2+m |
| `ORTHOPOLY.ASSOC_LEGENDRE_P_ORTHONORMAL` | l, m, x, phase | value |
| `ORTHOPOLY.ASSOC_LEGENDRE_P_ORTHONORMAL_WITH_DTHETA` | l, m, theta, phase | row: value, derivative in theta |
| `ORTHOPOLY.ASSOC_LEGENDRE_P_ORTHONORMAL_ALL` | lmax, x, phase | column: triangular table, index l*(l+1)/2+m |
| `ORTHOPOLY.ASSOC_LEGENDRE_P_SCHMIDT` | l, m, x, phase | value |
| `ORTHOPOLY.ASSOC_LEGENDRE_P_SCHMIDT_WITH_DTHETA` | l, m, theta, phase | row: value, derivative in theta |
| `ORTHOPOLY.ASSOC_LEGENDRE_P_SCHMIDT_ALL` | lmax, x, phase | column: triangular table, index l*(l+1)/2+m |
| `ORTHOPOLY.COMPLEX_SPHERICAL_HARMONIC` | l, m, theta, phi, phase | row: real, imaginary |
| `ORTHOPOLY.REAL_SPHERICAL_HARMONIC` | l, m, theta, phi, phase | value |
| `ORTHOPOLY.FAMILY_CHECK` | family, a, b | 1 if valid; otherwise Excel error |
| `ORTHOPOLY.FAMILY_IS_SYMMETRIC` | family, a, b | 1 if symmetric, otherwise 0 |
| `ORTHOPOLY.FAMILY_SUPPORT` | family, a, b | row: lower, upper; infinite endpoints are text |
| `ORTHOPOLY.VERSION` | none | version text |
| `ORTHOPOLY.MAX_ORDER` | none | maximum supported order |
| `ORTHOPOLY.ZERNIKE` | n, m, rho, theta, norm | value |
| `ORTHOPOLY.ZERNIKE_WITH_GRADIENT` | n, m, x, y, norm | row: value, dx, dy |
| `ORTHOPOLY.ZERNIKE_RADIAL` | n, m, rho | value |
| `ORTHOPOLY.ZERNIKE_RADIAL_WITH_DERIVATIVE` | n, m, rho | row: value, radial derivative |
| `ORTHOPOLY.ZERNIKE_WAVEFRONT` | coeffs, order, norm, rho, theta | value |
| `ORTHOPOLY.ZERNIKE_WAVEFRONT_WITH_GRADIENT` | coeffs, order, norm, x, y | row: value, dx, dy |
| `ORTHOPOLY.ZERNIKE_RMS` | coeffs, order, norm | RMS excluding piston |
| `ORTHOPOLY.ZERNIKE_RMS_TOTAL` | coeffs, order, norm | RMS including piston |
| `ORTHOPOLY.ZERNIKE_FIT` | order, norm, xs, ys, zs, count | column: fitted coefficients |
| `ORTHOPOLY.ZERNIKE_FIT_WORK_LEN` | count | required C workspace length |
| `ORTHOPOLY.ZERNIKE_OSA_TO_NM` | j | row: n, m |
| `ORTHOPOLY.ZERNIKE_NM_TO_OSA` | n, m | index |
| `ORTHOPOLY.ZERNIKE_NOLL_TO_NM` | j | row: n, m |
| `ORTHOPOLY.ZERNIKE_NM_TO_NOLL` | n, m | index |

## Validation

The native harness compares each adapter with its C call, including signed orders, phase and norm
flags, shape and error mapping. It replays the generated associated Legendre and Zernike fixtures.
The existing exact-bit replay also covers family calls; support helpers are pinned in
`tests/data/plain_api.txt`. The Rust `excel_xll_gaps` regression checks all 30 registrations,
documentation and the strictly smaller gap list.
