# Math::RiceMath::Orthopoly

Calculate Legendre, Chebyshev, Hermite, Laguerre, Gegenbauer and Jacobi polynomials, Gauss rules and recurrence coefficients through FFI::Platypus.
Install with `cpanm Math::RiceMath::Orthopoly`. Download the native C library from https://github.com/ricemath/ricemath-orthopoly/releases.
Set `RICEMATH_ORTHOPOLY_LIB` to the library file path before you load the module.

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(legendre_p);
printf "legendre_p(3, 0.5) = %.6f\n", legendre_p( 3, 0.5 );
```

See [docs/perl.md](https://github.com/ricemath/ricemath-orthopoly/blob/HEAD/docs/perl.md). Licence: MIT OR Apache-2.0.

## Family queries, associated Legendre functions and Zernike polynomials

These 29 functions use double precision. Phase is 0 for Condon–Shortley and 1 to omit it.
Zernike order is 0 for OSA (zero-based) or 1 for Noll (one-based); norm is 0 for unit or 1 for orthonormal.
Angles are in radians. Array arguments are references; output and scratch arrays are caller-owned.
Families use the existing name or `[name, a, b]` representation. Errors throw the existing typed exceptions.
The separate `_f32` forms remain outside this addition.

| Function and positional arguments | Result |
| --- | --- |
| `assoc_legendre_p(l, m, x, phase)` | Returns a scalar value. |
| `assoc_legendre_p_all(lmax, x, phase, out)` | Fills out in place, at l * (l + 1) / 2 + m; length must be (lmax + 1) * (lmax + 2) / 2. |
| `assoc_legendre_p_orthonormal(l, m, x, phase)` | Returns a scalar value. |
| `assoc_legendre_p_orthonormal_all(lmax, x, phase, out)` | Fills out in place, at l * (l + 1) / 2 + m; length must be (lmax + 1) * (lmax + 2) / 2. |
| `assoc_legendre_p_orthonormal_with_dtheta(l, m, theta, phase)` | Returns { value, dtheta }. |
| `assoc_legendre_p_schmidt(l, m, x, phase)` | Returns a scalar value. |
| `assoc_legendre_p_schmidt_all(lmax, x, phase, out)` | Fills out in place, at l * (l + 1) / 2 + m; length must be (lmax + 1) * (lmax + 2) / 2. |
| `assoc_legendre_p_schmidt_with_dtheta(l, m, theta, phase)` | Returns { value, dtheta }. |
| `assoc_legendre_p_with_dtheta(l, m, theta, phase)` | Returns { value, dtheta }. |
| `complex_spherical_harmonic(l, m, theta, phi, phase)` | Returns { re, im }; m is signed. |
| `family_check(family)` | Returns undef on valid parameters, or throws an exception. |
| `family_is_symmetric(family)` | Returns 1 or 0. Does not check parameters. |
| `family_support(family)` | Returns { lo, hi }, possibly infinite. Does not check parameters. |
| `max_order()` | Returns the C library maximum polynomial order. |
| `real_spherical_harmonic(l, m, theta, phi, phase)` | Returns a scalar value. |
| `zernike(n, m, rho, theta, norm)` | Returns a scalar value. |
| `zernike_fit(order, norm, xs, ys, values, coeffs, work)` | Fills coeffs in place. xs, ys and values must have equal lengths. Supply work with zernike_fit_work_len(scalar @coeffs) elements. |
| `zernike_fit_work_len(ncoeffs)` | Returns the required scratch length for ncoeffs. |
| `zernike_nm_to_noll(n, m)` | Returns a scalar value. |
| `zernike_nm_to_osa(n, m)` | Returns a scalar value. |
| `zernike_noll_to_nm(j)` | Returns { n, m }, where m is signed. |
| `zernike_osa_to_nm(j)` | Returns { n, m }, where m is signed. |
| `zernike_radial(n, m, rho)` | Returns a scalar value. |
| `zernike_radial_with_derivative(n, m, rho)` | Returns { value, derivative }, with the derivative in rho. |
| `zernike_rms(coeffs, order, norm)` | Returns RMS excluding piston. |
| `zernike_rms_total(coeffs, order, norm)` | Returns RMS including piston. |
| `zernike_wavefront(coeffs, order, norm, rho, theta)` | Returns a scalar value. |
| `zernike_wavefront_with_gradient(coeffs, order, norm, x, y)` | Returns { value, dx, dy } in Cartesian coordinates. |
| `zernike_with_gradient(n, m, x, y, norm)` | Returns { value, dx, dy } in Cartesian coordinates. |
