# ricemath-orthopoly

Classical orthogonal polynomials in Rust for `f32` and `f64`: Legendre, Chebyshev, Hermite, Laguerre,
Gegenbauer and Jacobi values with first derivatives, the recurrence coefficients of each family, Gauss rules
(Gauss-Legendre, Gauss-Chebyshev, Gauss-Radau, Gauss-Lobatto, Golub-Welsch, Gauss-Hermite, Gauss-Laguerre,
Gauss-Gegenbauer, Gauss-Jacobi), Clenshaw series and the Stieltjes and Lanczos methods for discrete measures.
`no_std`, no allocation (the caller gives the slices), no unsafe code, results bit-identical on every
platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, Legendre and Chebyshev evaluation, the oracle fixtures of every
planned routine and the gate. The SkyBuild factory writes the other routines row by row (`PLAN.md`). Nothing
is on crates.io; the crate has `publish = false`.

Every routine is checked against an mpmath oracle at 60 digits, against scipy.special, and by properties (the
parity of the polynomials, the exactness of each Gauss rule on the moments of its weight, positive weights in
rising order, the direct sum of a series).

## Routines

The release row fills this table (routine, family, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
