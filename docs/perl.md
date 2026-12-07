# Perl binding: Math::RiceMath::Orthopoly

## Status

The dist `perl/` is not on CPAN and is not published. Build it from this repository.

## Why this route

The module binds the C library ([docs/c-api.md](c-api.md)) with FFI::Platypus, its only runtime
dependency. No C compiler is needed to load it. The results are the bits of the Rust core.

## Setup

1. Build the C library: `cargo build --release -p ricemath-orthopoly-capi`.
2. Install FFI::Platypus 2.00 or later (tests also use Test2::V0).
3. Set `RICEMATH_ORTHOPOLY_LIB` to the path of `libricemath_orthopoly_capi.so` before the module loads.
4. Run Perl with `-Iperl/lib`.

## API

Each function has an `_f32` twin for single precision. Positional arguments follow the Rust core.
Array references are filled in place: allocate outputs and scratch storage before the call.
A family is a name or an array reference of the name and its parameters, for example `['jacobi', 1, 2]`.

| Function (and f32 twin) | Result |
| --- | --- |
| `chebyshev_t(n, x)`, `chebyshev_t_f32` | number |
| `chebyshev_t_with_derivative(n, x)`, `chebyshev_t_with_derivative_f32` | hash ref `value`, `derivative` |
| `chebyshev_t_all(x, out)`, `chebyshev_t_all_f32` | undef (arrays filled in place) |
| `chebyshev_u(n, x)`, `chebyshev_u_f32` | number |
| `chebyshev_u_with_derivative(n, x)`, `chebyshev_u_with_derivative_f32` | hash ref `value`, `derivative` |
| `chebyshev_u_all(x, out)`, `chebyshev_u_all_f32` | undef (arrays filled in place) |
| `hermite_h(n, x)`, `hermite_h_f32` | number |
| `hermite_h_with_derivative(n, x)`, `hermite_h_with_derivative_f32` | hash ref `value`, `derivative` |
| `hermite_h_all(x, out)`, `hermite_h_all_f32` | undef (arrays filled in place) |
| `hermite_he(n, x)`, `hermite_he_f32` | number |
| `hermite_he_with_derivative(n, x)`, `hermite_he_with_derivative_f32` | hash ref `value`, `derivative` |
| `hermite_he_all(x, out)`, `hermite_he_all_f32` | undef (arrays filled in place) |
| `gegenbauer_c(n, lambda, x)`, `gegenbauer_c_f32` | number |
| `gegenbauer_c_with_derivative(n, lambda, x)`, `gegenbauer_c_with_derivative_f32` | hash ref `value`, `derivative` |
| `gegenbauer_c_all(lambda, x, out)`, `gegenbauer_c_all_f32` | undef (arrays filled in place) |
| `jacobi_p(n, alpha, beta, x)`, `jacobi_p_f32` | number |
| `jacobi_p_with_derivative(n, alpha, beta, x)`, `jacobi_p_with_derivative_f32` | hash ref `value`, `derivative` |
| `jacobi_p_all(alpha, beta, x, out)`, `jacobi_p_all_f32` | undef (arrays filled in place) |
| `gauss_chebyshev_t(nodes, weights)`, `gauss_chebyshev_t_f32` | undef (arrays filled in place) |
| `gauss_chebyshev_u(nodes, weights)`, `gauss_chebyshev_u_f32` | undef (arrays filled in place) |
| `gauss_from_recurrence(alpha, beta, nodes, weights, work)`, `gauss_from_recurrence_f32` | undef (arrays filled in place) |
| `stieltjes(nodes, weights, alpha, beta, work)`, `stieltjes_f32` | undef (arrays filled in place) |
| `lanczos(nodes, weights, alpha, beta, work)`, `lanczos_f32` | undef (arrays filled in place) |
| `laguerre_l(n, x)`, `laguerre_l_f32` | number |
| `laguerre_l_with_derivative(n, x)`, `laguerre_l_with_derivative_f32` | hash ref `value`, `derivative` |
| `laguerre_l_all(x, out)`, `laguerre_l_all_f32` | undef (arrays filled in place) |
| `gen_laguerre_l(n, alpha, x)`, `gen_laguerre_l_f32` | number |
| `gen_laguerre_l_with_derivative(n, alpha, x)`, `gen_laguerre_l_with_derivative_f32` | hash ref `value`, `derivative` |
| `gen_laguerre_l_all(alpha, x, out)`, `gen_laguerre_l_all_f32` | undef (arrays filled in place) |
| `legendre_p(n, x)`, `legendre_p_f32` | number |
| `legendre_p_with_derivative(n, x)`, `legendre_p_with_derivative_f32` | hash ref `value`, `derivative` |
| `legendre_p_all(x, out)`, `legendre_p_all_f32` | undef (arrays filled in place) |
| `gauss_legendre(nodes, weights)`, `gauss_legendre_f32` | undef (arrays filled in place) |
| `gauss_lobatto_legendre(nodes, weights)`, `gauss_lobatto_legendre_f32` | undef (arrays filled in place) |
| `gauss_radau_legendre(nodes, weights)`, `gauss_radau_legendre_f32` | undef (arrays filled in place) |
| `recurrence_coefficients(family, k)`, `recurrence_coefficients_f32` | hash ref `alpha`, `beta` |
| `recurrence_table(family, alpha, beta)`, `recurrence_table_f32` | undef (arrays filled in place) |
| `gauss_hermite(nodes, weights, work)`, `gauss_hermite_f32` | undef (arrays filled in place) |
| `gauss_hermite_e(nodes, weights, work)`, `gauss_hermite_e_f32` | undef (arrays filled in place) |
| `gauss_laguerre(nodes, weights, work)`, `gauss_laguerre_f32` | undef (arrays filled in place) |
| `gauss_gen_laguerre(alpha, nodes, weights, work)`, `gauss_gen_laguerre_f32` | undef (arrays filled in place) |
| `gauss_gegenbauer(lambda, nodes, weights, work)`, `gauss_gegenbauer_f32` | undef (arrays filled in place) |
| `gauss_jacobi(alpha, beta, nodes, weights, work)`, `gauss_jacobi_f32` | undef (arrays filled in place) |
| `chebyshev_series(coeffs, x)`, `chebyshev_series_f32` | number |
| `legendre_series(coeffs, x)`, `legendre_series_f32` | number |

## Errors

A failure throws an object of a subclass of `Math::RiceMath::Orthopoly::Error`: InvalidInput,
OrderTooLarge, LengthMismatch, EmptySlice, NoConvergence, NullPointer, Panic, UnknownError,
UnknownFamily or LibraryNotFound. Catch it with `eval` and test it with `->isa`. The accessors are
`status`, `kind_name`, `field`, `reason`, `value`, `limit`, `max`, `found` and `expected`. Wrong array
lengths are rejected before the C call.

## Lint and tests

The gate runs these Perl steps: `perl -c` and `podchecker`, `perlcritic` at severity 3 with
`perl/.perlcriticrc`, `perltidy` with `perl/.perltidyrc` (no change allowed), and `prove -I perl/lib -r perl/t`.
Write a lint exception only as:

```perl
## no critic (Policy::Name) -- reason
```

## Example

```perl
#!/usr/bin/perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(
    legendre_p chebyshev_t_with_derivative hermite_he_all gauss_legendre
    recurrence_coefficients
);

my $legendre = legendre_p( 3, 0.5 );
printf "legendre_p(3, 0.5) = %.6f\n", $legendre;

my $pair = chebyshev_t_with_derivative( 4, 0.5 );
printf "chebyshev_t_with_derivative(4, 0.5) = %.6f, %.6f\n", $pair->{value}, $pair->{derivative};

my @hermite = (0) x 4;
hermite_he_all( 2.0, \@hermite );
printf "hermite_he_all(2, 4) = %s\n", join q{ }, map { sprintf '%.1f', $_ } @hermite;

my @nodes   = (0) x 3;
my @weights = (0) x 3;
gauss_legendre( \@nodes, \@weights );
printf "gauss_legendre weight sum = %.6f\n", $weights[0] + $weights[1] + $weights[2];

my $coef = recurrence_coefficients( 'legendre', 2 );
printf "recurrence_coefficients(legendre, 2) beta = %.6f\n", $coef->{beta};

my $ok = eval { gauss_legendre( [ 0, 0, 0 ], [ 0, 0 ] ); 1 };
if ( !$ok ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::Orthopoly::Error::LengthMismatch') ) {
        printf "caught LengthMismatch on %s: found %d, expected %d\n",
            $error->field, $error->found, $error->expected;
    }
}
```

<!-- expected output of perl/examples/example.pl -->

```text
legendre_p(3, 0.5) = -0.437500
chebyshev_t_with_derivative(4, 0.5) = -0.500000, -4.000000
hermite_he_all(2, 4) = 1.0 2.0 3.0 2.0
gauss_legendre weight sum = 2.000000
recurrence_coefficients(legendre, 2) beta = 0.266667
caught LengthMismatch on weights: found 2, expected 3
```
