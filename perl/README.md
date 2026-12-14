# Math::RiceMath::Orthopoly

This module calculates orthogonal polynomials: Legendre, Chebyshev, Hermite, Laguerre, Gegenbauer and Jacobi.
It also gives Gauss quadrature rules and recurrence coefficients.
It calls a native C library with FFI::Platypus.

## Install

```
cpanm Math::RiceMath::Orthopoly
```

The native C library is not part of the CPAN archive.
Download a prebuilt archive from https://github.com/ricemath/ricemath-orthopoly/releases.
Set `RICEMATH_ORTHOPOLY_LIB` to the path of the library file.

## Example

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(legendre_p);

printf "legendre_p(3, 0.5) = %.6f\n", legendre_p( 3, 0.5 );
```

See [docs/perl.md](https://github.com/ricemath/ricemath-orthopoly/blob/HEAD/docs/perl.md) for the full guide.

## Licence

MIT OR Apache-2.0.
