# Math::RiceMath::Orthopoly, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-orthopoly/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orthopoly/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orthopoly/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orthopoly/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orthopoly/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orthopoly/blob/main/cobol/README.md)

This library does two jobs with special families of curves called orthogonal polynomials. First, it gives you the values of those curves at any point. Second, it gives you short lists of points and factors, called Gauss rules, to find the area under a curve. Engineers, scientists and data analysts use it when they must integrate or fit a smooth curve and do not want to compute it at thousands of points. For example, suppose each computation of your curve takes a long time. A Gauss rule with 5 points lets you compute the curve only 5 times, multiply each result by its factor and add them. For a smooth curve, the sum is very close to the true area. The library works on small devices, makes no memory requests and gives the same result on every platform.

## Install

Install the native C library. Download a release from [GitHub releases](https://github.com/ricemath/ricemath-orthopoly/releases). Set `RICEMATH_ORTHOPOLY_LIB` to the library file path before the module loads. You can also install the library on your system and make it available to the dynamic loader.

Install the Perl module from [MetaCPAN](https://metacpan.org/pod/Math::RiceMath::Orthopoly):

```sh
cpanm Math::RiceMath::Orthopoly
```

To build from source, use a checkout of this repository:

1. Build the C library. You need a Rust toolchain: `cargo build --release -p ricemath-orthopoly-capi`.
2. Install `FFI::Platypus`, version 2.00 or later. It is the only runtime dependency. The tests also use `Test2::V0`.
3. Set `RICEMATH_ORTHOPOLY_LIB` to the library path. On Linux, use `target/release/libricemath_orthopoly_capi.so`. On macOS, use `libricemath_orthopoly_capi.dylib`. Set it before the module loads.
4. Run Perl with the module folder on the path: `perl -Iperl/lib your_program.pl`.

Supported versions and platforms:

- Perl 5.020 or later.
- Linux and macOS.
- The module needs no C compiler when it loads.

The import line names the functions that you want:

```perl
use Math::RiceMath::Orthopoly qw(legendre_p gauss_legendre);
```

## Quick start

This program gets one result. It computes the Legendre polynomial of order 3 at the point 0.5.

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(legendre_p);

printf "legendre_p(3, 0.5) = %.6f\n", legendre_p( 3, 0.5 );
```

```text
legendre_p(3, 0.5) = -0.437500
```

This program shows an error. The two arrays have different lengths, so the call throws an exception object. The `eval` block catches it.

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(gauss_legendre);

my $ok = eval { gauss_legendre( [ 0, 0, 0 ], [ 0, 0 ] ); 1 };
if ( !$ok ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::Orthopoly::Error::LengthMismatch') ) {
        printf "caught LengthMismatch on %s: found %d, expected %d\n",
            $error->field, $error->found, $error->expected;
    }
}
```

```text
caught LengthMismatch on weights: found 2, expected 3
```

This longer program uses five functions and catches one error.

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

## Functions

Each function has a twin with the suffix `_f32` for single precision. Arguments are positional. Array references are filled in place: you make the output arrays and the scratch arrays before the call.

Words to know:

- **polynomial**: A sum of powers of a number, such as 1 + 2x + 3x squared.
- **order**: The highest power in a polynomial; also the position of a polynomial in its family.
- **orthogonal polynomials**: A family of polynomials that do not overlap in a special sense, one for each order.
- **family**: A set of polynomials with one rule, for example the Legendre family.
- **weight**: A function that says how much each point counts in an integral; also the factor in a Gauss rule.
- **derivative**: The slope of a curve at a point.
- **recurrence**: A rule that gives each polynomial from the two before it.
- **monic**: A form of a polynomial where the highest power has the factor 1.
- **quadrature**: The calculation of an area under a curve by a sum of a few values.
- **Gauss rule**: A list of nodes and weights that gives a very good area for few points.
- **node**: A point where you compute your function in a Gauss rule.
- **Clenshaw summation**: A fast, stable way to add a series of polynomials.
- **Golub–Welsch method**: A way to find a Gauss rule from the eigenvalues of a small matrix.
- **Stieltjes procedure**: A way to find recurrence coefficients for a list of weighted points.
- **Lanczos method**: A second way to find these coefficients, which keeps more digits.
- **discrete measure**: A finite list of points, each with a mass.
- **NaN**: A value that means 'not a number'.
- **array reference**: a Perl value such as `\@list` or `[1, 2, 3]`. The functions that fill a list take one.
- **hash reference**: a Perl value such as `{ value => 1, derivative => 2 }`. Some functions return one.

The index below links each function to its section.

| Function | Call | Result |
| --- | --- | --- |
| [`legendre_p`](#legendre_p) | `legendre_p($n, $x)` | number |
| [`legendre_p_with_derivative`](#legendre_p_with_derivative) | `legendre_p_with_derivative($n, $x)` | hash ref `value`, `derivative` |
| [`legendre_p_all`](#legendre_p_all) | `legendre_p_all($x, $out)` | undef (arrays filled in place) |
| [`chebyshev_t`](#chebyshev_t) | `chebyshev_t($n, $x)` | number |
| [`chebyshev_t_with_derivative`](#chebyshev_t_with_derivative) | `chebyshev_t_with_derivative($n, $x)` | hash ref `value`, `derivative` |
| [`chebyshev_t_all`](#chebyshev_t_all) | `chebyshev_t_all($x, $out)` | undef (arrays filled in place) |
| [`chebyshev_u`](#chebyshev_u) | `chebyshev_u($n, $x)` | number |
| [`chebyshev_u_with_derivative`](#chebyshev_u_with_derivative) | `chebyshev_u_with_derivative($n, $x)` | hash ref `value`, `derivative` |
| [`chebyshev_u_all`](#chebyshev_u_all) | `chebyshev_u_all($x, $out)` | undef (arrays filled in place) |
| [`hermite_h`](#hermite_h) | `hermite_h($n, $x)` | number |
| [`hermite_h_with_derivative`](#hermite_h_with_derivative) | `hermite_h_with_derivative($n, $x)` | hash ref `value`, `derivative` |
| [`hermite_h_all`](#hermite_h_all) | `hermite_h_all($x, $out)` | undef (arrays filled in place) |
| [`hermite_he`](#hermite_he) | `hermite_he($n, $x)` | number |
| [`hermite_he_with_derivative`](#hermite_he_with_derivative) | `hermite_he_with_derivative($n, $x)` | hash ref `value`, `derivative` |
| [`hermite_he_all`](#hermite_he_all) | `hermite_he_all($x, $out)` | undef (arrays filled in place) |
| [`laguerre_l`](#laguerre_l) | `laguerre_l($n, $x)` | number |
| [`laguerre_l_with_derivative`](#laguerre_l_with_derivative) | `laguerre_l_with_derivative($n, $x)` | hash ref `value`, `derivative` |
| [`laguerre_l_all`](#laguerre_l_all) | `laguerre_l_all($x, $out)` | undef (arrays filled in place) |
| [`gen_laguerre_l`](#gen_laguerre_l) | `gen_laguerre_l($n, $alpha, $x)` | number |
| [`gen_laguerre_l_with_derivative`](#gen_laguerre_l_with_derivative) | `gen_laguerre_l_with_derivative($n, $alpha, $x)` | hash ref `value`, `derivative` |
| [`gen_laguerre_l_all`](#gen_laguerre_l_all) | `gen_laguerre_l_all($alpha, $x, $out)` | undef (arrays filled in place) |
| [`gegenbauer_c`](#gegenbauer_c) | `gegenbauer_c($n, $lambda, $x)` | number |
| [`gegenbauer_c_with_derivative`](#gegenbauer_c_with_derivative) | `gegenbauer_c_with_derivative($n, $lambda, $x)` | hash ref `value`, `derivative` |
| [`gegenbauer_c_all`](#gegenbauer_c_all) | `gegenbauer_c_all($lambda, $x, $out)` | undef (arrays filled in place) |
| [`jacobi_p`](#jacobi_p) | `jacobi_p($n, $alpha, $beta, $x)` | number |
| [`jacobi_p_with_derivative`](#jacobi_p_with_derivative) | `jacobi_p_with_derivative($n, $alpha, $beta, $x)` | hash ref `value`, `derivative` |
| [`jacobi_p_all`](#jacobi_p_all) | `jacobi_p_all($alpha, $beta, $x, $out)` | undef (arrays filled in place) |
| [`recurrence_coefficients`](#recurrence_coefficients) | `recurrence_coefficients($family, $k)` | hash ref `alpha`, `beta` |
| [`recurrence_coefficients_u`](#recurrence_coefficients_u) | `recurrence_coefficients_u($family, $k)` | hash ref `alpha`, `beta`, each with `value`, `std_dev`, `gradient` |
| [`recurrence_coefficients_propagate`](#recurrence_coefficients_propagate) | `recurrence_coefficients_propagate($family, $k, $values, $std_devs, $corr)` | hash ref `alpha`, `beta`, each with `value`, `std_dev`, `gradient` |
| [`recurrence_table`](#recurrence_table) | `recurrence_table($family, $alpha, $beta)` | undef (arrays filled in place) |
| [`gauss_legendre`](#gauss_legendre) | `gauss_legendre($nodes, $weights)` | undef (arrays filled in place) |
| [`gauss_chebyshev_t`](#gauss_chebyshev_t) | `gauss_chebyshev_t($nodes, $weights)` | undef (arrays filled in place) |
| [`gauss_chebyshev_u`](#gauss_chebyshev_u) | `gauss_chebyshev_u($nodes, $weights)` | undef (arrays filled in place) |
| [`gauss_lobatto_legendre`](#gauss_lobatto_legendre) | `gauss_lobatto_legendre($nodes, $weights)` | undef (arrays filled in place) |
| [`gauss_radau_legendre`](#gauss_radau_legendre) | `gauss_radau_legendre($nodes, $weights)` | undef (arrays filled in place) |
| [`gauss_hermite`](#gauss_hermite) | `gauss_hermite($nodes, $weights, $work)` | undef (arrays filled in place) |
| [`gauss_hermite_e`](#gauss_hermite_e) | `gauss_hermite_e($nodes, $weights, $work)` | undef (arrays filled in place) |
| [`gauss_laguerre`](#gauss_laguerre) | `gauss_laguerre($nodes, $weights, $work)` | undef (arrays filled in place) |
| [`gauss_gen_laguerre`](#gauss_gen_laguerre) | `gauss_gen_laguerre($alpha, $nodes, $weights, $work)` | undef (arrays filled in place) |
| [`gauss_gegenbauer`](#gauss_gegenbauer) | `gauss_gegenbauer($lambda, $nodes, $weights, $work)` | undef (arrays filled in place) |
| [`gauss_jacobi`](#gauss_jacobi) | `gauss_jacobi($alpha, $beta, $nodes, $weights, $work)` | undef (arrays filled in place) |
| [`gauss_from_recurrence`](#gauss_from_recurrence) | `gauss_from_recurrence($alpha, $beta, $nodes, $weights, $work)` | undef (arrays filled in place) |
| [`chebyshev_series`](#chebyshev_series) | `chebyshev_series($coeffs, $x)` | number |
| [`legendre_series`](#legendre_series) | `legendre_series($coeffs, $x)` | number |
| [`stieltjes`](#stieltjes) | `stieltjes($nodes, $weights, $alpha, $beta, $work)` | undef (arrays filled in place) |
| [`lanczos`](#lanczos) | `lanczos($nodes, $weights, $alpha, $beta, $work)` | undef (arrays filled in place) |

Not in this language: Family::check, Family::support, Family::is_symmetric

### `legendre_p`

- **In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

- **Call:** `legendre_p($n, $x)`. It returns the number. Single precision: `legendre_p_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | none | the order of the polynomial. | It must be 0 or more and at most 1,048,576. |
| `x` | number | none | the point where you want the value. | It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |

- **Result:** A number (a Perl number, double precision). It has no unit.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `OrderTooLarge`: `n` is above 1,048,576. Use a smaller order or a shorter array.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(legendre_p);

my $r = legendre_p(3, 0.5);
printf "legendre_p = %.6f\n", $r;
```

```text
legendre_p = -0.437500
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `legendre_p_with_derivative`

- **In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `legendre_p_with_derivative($n, $x)`. It returns a hash reference. Single precision: `legendre_p_with_derivative_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | none | the order of the polynomial. | It must be 0 or more and at most 1,048,576. |
| `x` | number | none | the point where you want the value. | It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |

- **Result:** A hash reference with two numbers: `value` (the polynomial) and `derivative` (its slope at `x`).

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `OrderTooLarge`: `n` is above 1,048,576. Use a smaller order or a shorter array.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(legendre_p_with_derivative);

my $r = legendre_p_with_derivative(3, 0.5);
printf "value = %.6f, derivative = %.6f\n", $r->{value}, $r->{derivative};
```

```text
value = -0.437500, derivative = 0.375000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `legendre_p_all`

- **In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `legendre_p_all($x, $out)`. It fills the array references in place and returns `undef`. Single precision: `legendre_p_all_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | none | the point where you want the values. | It must be finite (not NaN and not infinite). |
| `out` | array reference of numbers | none | the list (array reference) that receives the values. | The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577. |

- **Result:** Nothing: the function returns `undef`. On success, `$out->[$k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `out` is empty. Give an array with at least one entry.
  - `OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above 1,048,576). Use a smaller order or a shorter array.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(legendre_p_all);

my @out = (0) x 4;
legendre_p_all(0.5, \@out);
printf "%s = %s\n", 'out', join q{ }, map { sprintf '%.6f', $_ } @out;
```

```text
out = 1.000000 0.500000 -0.125000 -0.437500
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_t`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

- **Call:** `chebyshev_t($n, $x)`. It returns the number. Single precision: `chebyshev_t_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | none | the order of the polynomial. | It must be 0 or more and at most 1,048,576. |
| `x` | number | none | the point where you want the value. | It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |

- **Result:** A number (a Perl number, double precision). It has no unit.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `OrderTooLarge`: `n` is above 1,048,576. Use a smaller order or a shorter array.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(chebyshev_t);

my $r = chebyshev_t(3, 0.5);
printf "chebyshev_t = %.6f\n", $r;
```

```text
chebyshev_t = -1.000000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_t_with_derivative`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `chebyshev_t_with_derivative($n, $x)`. It returns a hash reference. Single precision: `chebyshev_t_with_derivative_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | none | the order of the polynomial. | It must be 0 or more and at most 1,048,576. |
| `x` | number | none | the point where you want the value. | It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |

- **Result:** A hash reference with two numbers: `value` (the polynomial) and `derivative` (its slope at `x`).

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `OrderTooLarge`: `n` is above 1,048,576. Use a smaller order or a shorter array.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(chebyshev_t_with_derivative);

my $r = chebyshev_t_with_derivative(3, 0.5);
printf "value = %.6f, derivative = %.6f\n", $r->{value}, $r->{derivative};
```

```text
value = -1.000000, derivative = 0.000000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_t_all`

- **In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `chebyshev_t_all($x, $out)`. It fills the array references in place and returns `undef`. Single precision: `chebyshev_t_all_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | none | the point where you want the values. | It must be finite (not NaN and not infinite). |
| `out` | array reference of numbers | none | the list (array reference) that receives the values. | The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577. |

- **Result:** Nothing: the function returns `undef`. On success, `$out->[$k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `out` is empty. Give an array with at least one entry.
  - `OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above 1,048,576). Use a smaller order or a shorter array.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(chebyshev_t_all);

my @out = (0) x 4;
chebyshev_t_all(0.5, \@out);
printf "%s = %s\n", 'out', join q{ }, map { sprintf '%.6f', $_ } @out;
```

```text
out = 1.000000 0.500000 -0.500000 -1.000000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_u`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

- **Call:** `chebyshev_u($n, $x)`. It returns the number. Single precision: `chebyshev_u_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | none | the order of the polynomial. | It must be 0 or more and at most 1,048,576. |
| `x` | number | none | the point where you want the value. | It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |

- **Result:** A number (a Perl number, double precision). It has no unit.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `OrderTooLarge`: `n` is above 1,048,576. Use a smaller order or a shorter array.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(chebyshev_u);

my $r = chebyshev_u(3, 0.5);
printf "chebyshev_u = %.6f\n", $r;
```

```text
chebyshev_u = -1.000000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_u_with_derivative`

- **In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `chebyshev_u_with_derivative($n, $x)`. It returns a hash reference. Single precision: `chebyshev_u_with_derivative_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | none | the order of the polynomial. | It must be 0 or more and at most 1,048,576. |
| `x` | number | none | the point where you want the value. | It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |

- **Result:** A hash reference with two numbers: `value` (the polynomial) and `derivative` (its slope at `x`).

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `OrderTooLarge`: `n` is above 1,048,576. Use a smaller order or a shorter array.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(chebyshev_u_with_derivative);

my $r = chebyshev_u_with_derivative(3, 0.5);
printf "value = %.6f, derivative = %.6f\n", $r->{value}, $r->{derivative};
```

```text
value = -1.000000, derivative = 2.000000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `chebyshev_u_all`

- **In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `chebyshev_u_all($x, $out)`. It fills the array references in place and returns `undef`. Single precision: `chebyshev_u_all_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | none | the point where you want the values. | It must be finite (not NaN and not infinite). |
| `out` | array reference of numbers | none | the list (array reference) that receives the values. | The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577. |

- **Result:** Nothing: the function returns `undef`. On success, `$out->[$k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `out` is empty. Give an array with at least one entry.
  - `OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above 1,048,576). Use a smaller order or a shorter array.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(chebyshev_u_all);

my @out = (0) x 4;
chebyshev_u_all(0.5, \@out);
printf "%s = %s\n", 'out', join q{ }, map { sprintf '%.6f', $_ } @out;
```

```text
out = 1.000000 1.000000 0.000000 -1.000000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_h`

- **In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

- **Call:** `hermite_h($n, $x)`. It returns the number. Single precision: `hermite_h_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | none | the order of the polynomial. | It must be 0 or more and at most 1,048,576. |
| `x` | number | none | the point where you want the value. | It must be finite (not NaN and not infinite). Any finite number is allowed. |

- **Result:** A number (a Perl number, double precision). It has no unit.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `OrderTooLarge`: `n` is above 1,048,576. Use a smaller order or a shorter array.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(hermite_h);

my $r = hermite_h(3, 0.5);
printf "hermite_h = %.6f\n", $r;
```

```text
hermite_h = -5.000000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_h_with_derivative`

- **In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `hermite_h_with_derivative($n, $x)`. It returns a hash reference. Single precision: `hermite_h_with_derivative_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | none | the order of the polynomial. | It must be 0 or more and at most 1,048,576. |
| `x` | number | none | the point where you want the value. | It must be finite (not NaN and not infinite). Any finite number is allowed. |

- **Result:** A hash reference with two numbers: `value` (the polynomial) and `derivative` (its slope at `x`).

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `OrderTooLarge`: `n` is above 1,048,576. Use a smaller order or a shorter array.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(hermite_h_with_derivative);

my $r = hermite_h_with_derivative(3, 0.5);
printf "value = %.6f, derivative = %.6f\n", $r->{value}, $r->{derivative};
```

```text
value = -5.000000, derivative = -6.000000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_h_all`

- **In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `hermite_h_all($x, $out)`. It fills the array references in place and returns `undef`. Single precision: `hermite_h_all_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | none | the point where you want the values. | It must be finite (not NaN and not infinite). |
| `out` | array reference of numbers | none | the list (array reference) that receives the values. | The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577. |

- **Result:** Nothing: the function returns `undef`. On success, `$out->[$k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `out` is empty. Give an array with at least one entry.
  - `OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above 1,048,576). Use a smaller order or a shorter array.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(hermite_h_all);

my @out = (0) x 4;
hermite_h_all(0.5, \@out);
printf "%s = %s\n", 'out', join q{ }, map { sprintf '%.6f', $_ } @out;
```

```text
out = 1.000000 1.000000 -1.000000 -5.000000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_he`

- **In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

- **Call:** `hermite_he($n, $x)`. It returns the number. Single precision: `hermite_he_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | none | the order of the polynomial. | It must be 0 or more and at most 1,048,576. |
| `x` | number | none | the point where you want the value. | It must be finite (not NaN and not infinite). Any finite number is allowed. |

- **Result:** A number (a Perl number, double precision). It has no unit.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `OrderTooLarge`: `n` is above 1,048,576. Use a smaller order or a shorter array.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(hermite_he);

my $r = hermite_he(3, 0.5);
printf "hermite_he = %.6f\n", $r;
```

```text
hermite_he = -1.375000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_he_with_derivative`

- **In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `hermite_he_with_derivative($n, $x)`. It returns a hash reference. Single precision: `hermite_he_with_derivative_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | none | the order of the polynomial. | It must be 0 or more and at most 1,048,576. |
| `x` | number | none | the point where you want the value. | It must be finite (not NaN and not infinite). Any finite number is allowed. |

- **Result:** A hash reference with two numbers: `value` (the polynomial) and `derivative` (its slope at `x`).

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `OrderTooLarge`: `n` is above 1,048,576. Use a smaller order or a shorter array.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(hermite_he_with_derivative);

my $r = hermite_he_with_derivative(3, 0.5);
printf "value = %.6f, derivative = %.6f\n", $r->{value}, $r->{derivative};
```

```text
value = -1.375000, derivative = -2.250000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `hermite_he_all`

- **In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `hermite_he_all($x, $out)`. It fills the array references in place and returns `undef`. Single precision: `hermite_he_all_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | none | the point where you want the values. | It must be finite (not NaN and not infinite). |
| `out` | array reference of numbers | none | the list (array reference) that receives the values. | The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577. |

- **Result:** Nothing: the function returns `undef`. On success, `$out->[$k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `out` is empty. Give an array with at least one entry.
  - `OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above 1,048,576). Use a smaller order or a shorter array.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(hermite_he_all);

my @out = (0) x 4;
hermite_he_all(0.5, \@out);
printf "%s = %s\n", 'out', join q{ }, map { sprintf '%.6f', $_ } @out;
```

```text
out = 1.000000 0.500000 -0.750000 -1.375000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerre_l`

- **In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

- **Call:** `laguerre_l($n, $x)`. It returns the number. Single precision: `laguerre_l_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | none | the order of the polynomial. | It must be 0 or more and at most 1,048,576. |
| `x` | number | none | the point where you want the value. | It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family. |

- **Result:** A number (a Perl number, double precision). It has no unit.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `OrderTooLarge`: `n` is above 1,048,576. Use a smaller order or a shorter array.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(laguerre_l);

my $r = laguerre_l(3, 1.0);
printf "laguerre_l = %.6f\n", $r;
```

```text
laguerre_l = -0.666667
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerre_l_with_derivative`

- **In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `laguerre_l_with_derivative($n, $x)`. It returns a hash reference. Single precision: `laguerre_l_with_derivative_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | none | the order of the polynomial. | It must be 0 or more and at most 1,048,576. |
| `x` | number | none | the point where you want the value. | It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family. |

- **Result:** A hash reference with two numbers: `value` (the polynomial) and `derivative` (its slope at `x`).

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `OrderTooLarge`: `n` is above 1,048,576. Use a smaller order or a shorter array.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(laguerre_l_with_derivative);

my $r = laguerre_l_with_derivative(3, 1.0);
printf "value = %.6f, derivative = %.6f\n", $r->{value}, $r->{derivative};
```

```text
value = -0.666667, derivative = -0.500000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `laguerre_l_all`

- **In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `laguerre_l_all($x, $out)`. It fills the array references in place and returns `undef`. Single precision: `laguerre_l_all_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | none | the point where you want the values. | It must be finite (not NaN and not infinite). |
| `out` | array reference of numbers | none | the list (array reference) that receives the values. | The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577. |

- **Result:** Nothing: the function returns `undef`. On success, `$out->[$k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `out` is empty. Give an array with at least one entry.
  - `OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above 1,048,576). Use a smaller order or a shorter array.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(laguerre_l_all);

my @out = (0) x 4;
laguerre_l_all(1.0, \@out);
printf "%s = %s\n", 'out', join q{ }, map { sprintf '%.6f', $_ } @out;
```

```text
out = 1.000000 0.000000 -0.500000 -0.666667
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gen_laguerre_l`

- **In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

- **Call:** `gen_laguerre_l($n, $alpha, $x)`. It returns the number. Single precision: `gen_laguerre_l_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | none | the order of the polynomial. | It must be 0 or more and at most 1,048,576. |
| `alpha` | number | none | the shape parameter. | It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial. |
| `x` | number | none | the point where you want the value. | It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family. |

- **Result:** A number (a Perl number, double precision). It has no unit.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `OrderTooLarge`: `n` is above 1,048,576. Use a smaller order or a shorter array.
  - `InvalidInput`: `alpha` is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(gen_laguerre_l);

my $r = gen_laguerre_l(3, 0.5, 1.0);
printf "gen_laguerre_l = %.6f\n", $r;
```

```text
gen_laguerre_l = -0.604167
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gen_laguerre_l_with_derivative`

- **In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `gen_laguerre_l_with_derivative($n, $alpha, $x)`. It returns a hash reference. Single precision: `gen_laguerre_l_with_derivative_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | none | the order of the polynomial. | It must be 0 or more and at most 1,048,576. |
| `alpha` | number | none | the shape parameter. | It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial. |
| `x` | number | none | the point where you want the value. | It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family. |

- **Result:** A hash reference with two numbers: `value` (the polynomial) and `derivative` (its slope at `x`).

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `OrderTooLarge`: `n` is above 1,048,576. Use a smaller order or a shorter array.
  - `InvalidInput`: `alpha` is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(gen_laguerre_l_with_derivative);

my $r = gen_laguerre_l_with_derivative(3, 0.5, 1.0);
printf "value = %.6f, derivative = %.6f\n", $r->{value}, $r->{derivative};
```

```text
value = -0.604167, derivative = -1.375000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gen_laguerre_l_all`

- **In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `gen_laguerre_l_all($alpha, $x, $out)`. It fills the array references in place and returns `undef`. Single precision: `gen_laguerre_l_all_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | none | the point where you want the values. | It must be finite (not NaN and not infinite). |
| `alpha` | number | none | the shape parameter. | It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial. |
| `out` | array reference of numbers | none | the list (array reference) that receives the values. | The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577. |

- **Result:** Nothing: the function returns `undef`. On success, `$out->[$k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `out` is empty. Give an array with at least one entry.
  - `OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above 1,048,576). Use a smaller order or a shorter array.
  - `InvalidInput`: `alpha` is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(gen_laguerre_l_all);

my @out = (0) x 4;
gen_laguerre_l_all(0.5, 1.0, \@out);
printf "%s = %s\n", 'out', join q{ }, map { sprintf '%.6f', $_ } @out;
```

```text
out = 1.000000 0.500000 -0.125000 -0.604167
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauer_c`

- **In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

- **Call:** `gegenbauer_c($n, $lambda, $x)`. It returns the number. Single precision: `gegenbauer_c_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | none | the order of the polynomial. | It must be 0 or more and at most 1,048,576. |
| `lambda` | number | none | the shape parameter. | It must be finite, greater than -1/2 and not 0. |
| `x` | number | none | the point where you want the value. | It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |

- **Result:** A number (a Perl number, double precision). It has no unit.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `OrderTooLarge`: `n` is above 1,048,576. Use a smaller order or a shorter array.
  - `InvalidInput`: `lambda` is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(gegenbauer_c);

my $r = gegenbauer_c(3, 1.5, 0.5);
printf "gegenbauer_c = %.6f\n", $r;
```

```text
gegenbauer_c = -1.562500
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauer_c_with_derivative`

- **In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `gegenbauer_c_with_derivative($n, $lambda, $x)`. It returns a hash reference. Single precision: `gegenbauer_c_with_derivative_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | none | the order of the polynomial. | It must be 0 or more and at most 1,048,576. |
| `lambda` | number | none | the shape parameter. | It must be finite, greater than -1/2 and not 0. |
| `x` | number | none | the point where you want the value. | It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |

- **Result:** A hash reference with two numbers: `value` (the polynomial) and `derivative` (its slope at `x`).

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `OrderTooLarge`: `n` is above 1,048,576. Use a smaller order or a shorter array.
  - `InvalidInput`: `lambda` is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(gegenbauer_c_with_derivative);

my $r = gegenbauer_c_with_derivative(3, 1.5, 0.5);
printf "value = %.6f, derivative = %.6f\n", $r->{value}, $r->{derivative};
```

```text
value = -1.562500, derivative = 5.625000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `gegenbauer_c_all`

- **In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `gegenbauer_c_all($lambda, $x, $out)`. It fills the array references in place and returns `undef`. Single precision: `gegenbauer_c_all_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | none | the point where you want the values. | It must be finite (not NaN and not infinite). |
| `lambda` | number | none | the shape parameter. | It must be finite, greater than -1/2 and not 0. |
| `out` | array reference of numbers | none | the list (array reference) that receives the values. | The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577. |

- **Result:** Nothing: the function returns `undef`. On success, `$out->[$k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `out` is empty. Give an array with at least one entry.
  - `OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above 1,048,576). Use a smaller order or a shorter array.
  - `InvalidInput`: `lambda` is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(gegenbauer_c_all);

my @out = (0) x 4;
gegenbauer_c_all(1.5, 0.5, \@out);
printf "%s = %s\n", 'out', join q{ }, map { sprintf '%.6f', $_ } @out;
```

```text
out = 1.000000 1.500000 0.375000 -1.562500
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobi_p`

- **In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

- **Call:** `jacobi_p($n, $alpha, $beta, $x)`. It returns the number. Single precision: `jacobi_p_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | none | the order of the polynomial. | It must be 0 or more and at most 1,048,576. |
| `alpha` | number | none | the first shape parameter. | It must be finite and greater than -1. |
| `beta` | number | none | the second shape parameter. | It must be finite and greater than -1. |
| `x` | number | none | the point where you want the value. | It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |

- **Result:** A number (a Perl number, double precision). It has no unit.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `OrderTooLarge`: `n` is above 1,048,576. Use a smaller order or a shorter array.
  - `InvalidInput`: `alpha` is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.
  - `InvalidInput`: `beta` is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(jacobi_p);

my $r = jacobi_p(3, 1, 2, 0.5);
printf "jacobi_p = %.6f\n", $r;
```

```text
jacobi_p = -0.812500
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobi_p_with_derivative`

- **In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

- **Call:** `jacobi_p_with_derivative($n, $alpha, $beta, $x)`. It returns a hash reference. Single precision: `jacobi_p_with_derivative_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | none | the order of the polynomial. | It must be 0 or more and at most 1,048,576. |
| `alpha` | number | none | the first shape parameter. | It must be finite and greater than -1. |
| `beta` | number | none | the second shape parameter. | It must be finite and greater than -1. |
| `x` | number | none | the point where you want the value. | It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family. |

- **Result:** A hash reference with two numbers: `value` (the polynomial) and `derivative` (its slope at `x`).

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `OrderTooLarge`: `n` is above 1,048,576. Use a smaller order or a shorter array.
  - `InvalidInput`: `alpha` is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.
  - `InvalidInput`: `beta` is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(jacobi_p_with_derivative);

my $r = jacobi_p_with_derivative(3, 1, 2, 0.5);
printf "value = %.6f, derivative = %.6f\n", $r->{value}, $r->{derivative};
```

```text
value = -0.812500, derivative = 0.875000
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `jacobi_p_all`

- **In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

- **Call:** `jacobi_p_all($alpha, $beta, $x, $out)`. It fills the array references in place and returns `undef`. Single precision: `jacobi_p_all_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | none | the point where you want the values. | It must be finite (not NaN and not infinite). |
| `alpha` | number | none | the first shape parameter. | It must be finite and greater than -1. |
| `beta` | number | none | the second shape parameter. | It must be finite and greater than -1. |
| `out` | array reference of numbers | none | the list (array reference) that receives the values. | The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577. |

- **Result:** Nothing: the function returns `undef`. On success, `$out->[$k]` holds the value for order `k`. On failure, `out` stays unchanged.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `out` is empty. Give an array with at least one entry.
  - `OrderTooLarge`: `out` has more than 1,048,577 entries (the order is above 1,048,576). Use a smaller order or a shorter array.
  - `InvalidInput`: `alpha` is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.
  - `InvalidInput`: `beta` is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(jacobi_p_all);

my @out = (0) x 4;
jacobi_p_all(1, 2, 0.5, \@out);
printf "%s = %s\n", 'out', join q{ }, map { sprintf '%.6f', $_ } @out;
```

```text
out = 1.000000 0.750000 -0.187500 -0.812500
```

- **Method:** Each order comes from the two orders before it by the three-term recurrence.

### `recurrence_coefficients`

- **In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

- **Call:** `recurrence_coefficients($family, $k)`. It returns a hash reference. Single precision: `recurrence_coefficients_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | string, or array reference | none | the family: a name (`legendre`, `chebyshev_t`, `chebyshev_u`, `hermite_h`, `hermite_he`, `laguerre`, `gegenbauer`, `jacobi`) or an array reference such as `['jacobi', 1, 2]` | Laguerre and Jacobi need `alpha`, and Jacobi needs `beta`, each finite and greater than -1. Gegenbauer needs `lambda`, finite, greater than -1/2 and not 0. An unknown name gives `UnknownFamily`. |
| `k` | integer | none | the step. | It must be 0 or more and at most 1,048,576. |

- **Result:** A hash reference with two numbers: `alpha` and `beta`. They are the pair for step `k`, in the monic form.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `OrderTooLarge`: `k` is above 1,048,576. Use a smaller order or a shorter array.
  - `InvalidInput`: A shape parameter of `family` is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(recurrence_coefficients);

my $r = recurrence_coefficients(['jacobi', 1, 2], 2);
printf "alpha = %.6f, beta = %.6f\n", $r->{alpha}, $r->{beta};
```

```text
alpha = 0.047619, beta = 0.204082
```

- **Method:** It uses closed formulas for each family.

### `recurrence_coefficients_u`

- **In plain words:** Tells you the two recurrence numbers `alpha_k` and `beta_k` of `recurrence_coefficients` for family parameters with an uncertainty, together with the uncertainty of each result. Use it when a parameter of the family is a measured number.

- **Call:** `recurrence_coefficients_u($family, $k)`. The family is a name or an array reference such as `['jacobi', {value => 1, std_dev => 0.01}, 2]`; each parameter is a number or a hash reference with `value` and `std_dev`. It returns a hash reference with `alpha` and `beta`, each with `value`, `std_dev` and `gradient` (the partial derivatives for the parameters a and b). Single precision: `recurrence_coefficients_u_f32`.

### `recurrence_coefficients_propagate`

- **In plain words:** Tells you `alpha_k` and `beta_k` with their uncertainty and the full gradient. Use it when the two family parameters are correlated or when you need the partial derivatives.

- **Call:** `recurrence_coefficients_propagate($family, $k, \@values, \@std_devs, \@corr)`. The family is a name. `@values` and `@std_devs` hold the parameters a and b. `@corr` is a 2 by 2 array reference, or `undef` for independent inputs. It returns the same hash reference as `recurrence_coefficients_u`. Single precision: `recurrence_coefficients_propagate_f32`.

### `recurrence_table`

- **In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

- **Call:** `recurrence_table($family, $alpha, $beta)`. It fills the array references in place and returns `undef`. Single precision: `recurrence_table_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `family` | string, or array reference | none | the family: a name (`legendre`, `chebyshev_t`, `chebyshev_u`, `hermite_h`, `hermite_he`, `laguerre`, `gegenbauer`, `jacobi`) or an array reference such as `['jacobi', 1, 2]` | Laguerre and Jacobi need `alpha`, and Jacobi needs `beta`, each finite and greater than -1. Gegenbauer needs `lambda`, finite, greater than -1/2 and not 0. An unknown name gives `UnknownFamily`. |
| `alpha` | array reference of numbers | none | the list that receives the first number of each pair. | It must have 1 or more entries, and at most 1,048,577. |
| `beta` | array reference of numbers | none | the list that receives the second number of each pair. | It must have the same length as `alpha`. |

- **Result:** Nothing: the function returns `undef`. On success, `$alpha->[$k]` and `$beta->[$k]` hold the pair for step `k`.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `alpha` is empty. Give an array with at least one entry.
  - `InvalidInput`: `alpha` has more than 1,048,577 entries. Give finite numbers inside the limits of the inputs.
  - `LengthMismatch`: `beta` and `alpha` have different lengths. Make the arrays the same length.
  - `InvalidInput`: A shape parameter of `family` is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(recurrence_table);

my @alpha = (0) x 3;
my @beta = (0) x 3;
recurrence_table('legendre', \@alpha, \@beta);
printf "%s = %s\n", 'alpha', join q{ }, map { sprintf '%.6f', $_ } @alpha;
printf "%s = %s\n", 'beta', join q{ }, map { sprintf '%.6f', $_ } @beta;
```

```text
alpha = 0.000000 0.000000 0.000000
beta = 2.000000 0.333333 0.266667
```

- **Method:** It uses closed formulas for each family.

### `gauss_legendre`

- **In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

- **Call:** `gauss_legendre($nodes, $weights)`. It fills the array references in place and returns `undef`. Single precision: `gauss_legendre_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nodes` | array reference of numbers | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. |
| `weights` | array reference of numbers | none | the list that receives the weights. | It must have the same length as `nodes`. |

- **Result:** Nothing: the function returns `undef`. On success, `nodes` and `weights` hold the rule.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `nodes` is empty. Give an array with at least one entry.
  - `InvalidInput`: `nodes` has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.
  - `LengthMismatch`: `weights` has a different length than `nodes`. Make the arrays the same length.
  - `NoConvergence`: The method does not converge. Use other input. The method did not finish in its limit of steps.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(gauss_legendre);

my @nodes = (0) x 3;
my @weights = (0) x 3;
gauss_legendre(\@nodes, \@weights);
printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;
```

```text
nodes = -0.774597 0.000000 0.774597
weights = 0.555556 0.888889 0.555556
```

- **Method:** It refines each node with Newton steps on the Legendre polynomial.

### `gauss_chebyshev_t`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

- **Call:** `gauss_chebyshev_t($nodes, $weights)`. It fills the array references in place and returns `undef`. Single precision: `gauss_chebyshev_t_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nodes` | array reference of numbers | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. |
| `weights` | array reference of numbers | none | the list that receives the weights. | It must have the same length as `nodes`. |

- **Result:** Nothing: the function returns `undef`. On success, `nodes` and `weights` hold the rule.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `nodes` is empty. Give an array with at least one entry.
  - `InvalidInput`: `nodes` has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.
  - `LengthMismatch`: `weights` has a different length than `nodes`. Make the arrays the same length.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(gauss_chebyshev_t);

my @nodes = (0) x 4;
my @weights = (0) x 4;
gauss_chebyshev_t(\@nodes, \@weights);
printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;
```

```text
nodes = -0.923880 -0.382683 0.382683 0.923880
weights = 0.785398 0.785398 0.785398 0.785398
```

- **Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### `gauss_chebyshev_u`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

- **Call:** `gauss_chebyshev_u($nodes, $weights)`. It fills the array references in place and returns `undef`. Single precision: `gauss_chebyshev_u_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nodes` | array reference of numbers | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. |
| `weights` | array reference of numbers | none | the list that receives the weights. | It must have the same length as `nodes`. |

- **Result:** Nothing: the function returns `undef`. On success, `nodes` and `weights` hold the rule.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `nodes` is empty. Give an array with at least one entry.
  - `InvalidInput`: `nodes` has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.
  - `LengthMismatch`: `weights` has a different length than `nodes`. Make the arrays the same length.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(gauss_chebyshev_u);

my @nodes = (0) x 4;
my @weights = (0) x 4;
gauss_chebyshev_u(\@nodes, \@weights);
printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;
```

```text
nodes = -0.809017 -0.309017 0.309017 0.809017
weights = 0.217079 0.568319 0.568319 0.217079
```

- **Method:** It writes the nodes and weights from closed formulas with the cosine and sine functions.

### `gauss_lobatto_legendre`

- **In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

- **Call:** `gauss_lobatto_legendre($nodes, $weights)`. It fills the array references in place and returns `undef`. Single precision: `gauss_lobatto_legendre_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nodes` | array reference of numbers | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. It needs at least 2 nodes. |
| `weights` | array reference of numbers | none | the list that receives the weights. | It must have the same length as `nodes`. |

- **Result:** Nothing: the function returns `undef`. On success, `nodes` and `weights` hold the rule.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `nodes` is empty. Give an array with at least one entry.
  - `InvalidInput`: `nodes` has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.
  - `LengthMismatch`: `weights` has a different length than `nodes`. Make the arrays the same length.
  - `InvalidInput`: `nodes` has exactly 1 entry. Give finite numbers inside the limits of the inputs.
  - `NoConvergence`: The Newton steps do not converge in 64 steps. Then the outputs may be partly written. Use other input. The method did not finish in its limit of steps.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(gauss_lobatto_legendre);

my @nodes = (0) x 4;
my @weights = (0) x 4;
gauss_lobatto_legendre(\@nodes, \@weights);
printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;
```

```text
nodes = -1.000000 -0.447214 0.447214 1.000000
weights = 0.166667 0.833333 0.833333 0.166667
```

- **Method:** It finds the inner nodes with Newton steps on the slope of a Legendre polynomial.

### `gauss_radau_legendre`

- **In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

- **Call:** `gauss_radau_legendre($nodes, $weights)`. It fills the array references in place and returns `undef`. Single precision: `gauss_radau_legendre_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nodes` | array reference of numbers | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. One node is allowed. |
| `weights` | array reference of numbers | none | the list that receives the weights. | It must have the same length as `nodes`. |

- **Result:** Nothing: the function returns `undef`. On success, `nodes` and `weights` hold the rule.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `nodes` is empty. Give an array with at least one entry.
  - `InvalidInput`: `nodes` has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.
  - `LengthMismatch`: `weights` has a different length than `nodes`. Make the arrays the same length.
  - `NoConvergence`: The Newton steps do not converge in 64 steps. Then the outputs may be partly written. Use other input. The method did not finish in its limit of steps.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(gauss_radau_legendre);

my @nodes = (0) x 4;
my @weights = (0) x 4;
gauss_radau_legendre(\@nodes, \@weights);
printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;
```

```text
nodes = -1.000000 -0.575319 0.181066 0.822824
weights = 0.125000 0.657689 0.776387 0.440924
```

- **Method:** It finds the other nodes with Newton steps on a mix of two Legendre polynomials.

### `gauss_hermite`

- **In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

- **Call:** `gauss_hermite($nodes, $weights, $work)`. It fills the array references in place and returns `undef`. Single precision: `gauss_hermite_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nodes` | array reference of numbers | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. |
| `weights` | array reference of numbers | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `work` | array reference of numbers | none | scratch space that the function overwrites. | It must have the same length as `nodes`. |

- **Result:** Nothing: the function returns `undef`. On success, `nodes` and `weights` hold the rule.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `nodes` is empty. Give an array with at least one entry.
  - `InvalidInput`: `nodes` has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.
  - `LengthMismatch`: `weights` or `work` has a different length than `nodes`. Make the arrays the same length.
  - `NoConvergence`: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Use other input. The method did not finish in its limit of steps.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(gauss_hermite);

my @nodes = (0) x 4;
my @weights = (0) x 4;
my @work = (0) x 4;
gauss_hermite(\@nodes, \@weights, \@work);
printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;
```

```text
nodes = -1.650680 -0.524648 0.524648 1.650680
weights = 0.081313 0.804914 0.804914 0.081313
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_hermite_e`

- **In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

- **Call:** `gauss_hermite_e($nodes, $weights, $work)`. It fills the array references in place and returns `undef`. Single precision: `gauss_hermite_e_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nodes` | array reference of numbers | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. |
| `weights` | array reference of numbers | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `work` | array reference of numbers | none | scratch space that the function overwrites. | It must have the same length as `nodes`. |

- **Result:** Nothing: the function returns `undef`. On success, `nodes` and `weights` hold the rule.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `nodes` is empty. Give an array with at least one entry.
  - `InvalidInput`: `nodes` has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.
  - `LengthMismatch`: `weights` or `work` has a different length than `nodes`. Make the arrays the same length.
  - `NoConvergence`: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Use other input. The method did not finish in its limit of steps.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(gauss_hermite_e);

my @nodes = (0) x 4;
my @weights = (0) x 4;
my @work = (0) x 4;
gauss_hermite_e(\@nodes, \@weights, \@work);
printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;
```

```text
nodes = -2.334414 -0.741964 0.741964 2.334414
weights = 0.114994 1.138320 1.138320 0.114994
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_laguerre`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

- **Call:** `gauss_laguerre($nodes, $weights, $work)`. It fills the array references in place and returns `undef`. Single precision: `gauss_laguerre_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nodes` | array reference of numbers | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. |
| `weights` | array reference of numbers | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `work` | array reference of numbers | none | scratch space that the function overwrites. | It must have the same length as `nodes`. |

- **Result:** Nothing: the function returns `undef`. On success, `nodes` and `weights` hold the rule.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `nodes` is empty. Give an array with at least one entry.
  - `InvalidInput`: `nodes` has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.
  - `LengthMismatch`: `weights` or `work` has a different length than `nodes`. Make the arrays the same length.
  - `NoConvergence`: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Use other input. The method did not finish in its limit of steps.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(gauss_laguerre);

my @nodes = (0) x 4;
my @weights = (0) x 4;
my @work = (0) x 4;
gauss_laguerre(\@nodes, \@weights, \@work);
printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;
```

```text
nodes = 0.322548 1.745761 4.536620 9.395071
weights = 0.603154 0.357419 0.038888 0.000539
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_gen_laguerre`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

- **Call:** `gauss_gen_laguerre($alpha, $nodes, $weights, $work)`. It fills the array references in place and returns `undef`. Single precision: `gauss_gen_laguerre_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | number | none | the shape parameter. | It must be finite and greater than -1. |
| `nodes` | array reference of numbers | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. |
| `weights` | array reference of numbers | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `work` | array reference of numbers | none | scratch space that the function overwrites. | It must have the same length as `nodes`. |

- **Result:** Nothing: the function returns `undef`. On success, `nodes` and `weights` hold the rule.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `nodes` is empty. Give an array with at least one entry.
  - `InvalidInput`: `nodes` has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.
  - `LengthMismatch`: `weights` or `work` has a different length than `nodes`. Make the arrays the same length.
  - `InvalidInput`: `alpha` is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.
  - `NoConvergence`: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Use other input. The method did not finish in its limit of steps.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(gauss_gen_laguerre);

my @nodes = (0) x 4;
my @weights = (0) x 4;
my @work = (0) x 4;
gauss_gen_laguerre(0.5, \@nodes, \@weights, \@work);
printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;
```

```text
nodes = 0.523526 2.156649 5.137388 10.182438
weights = 0.453009 0.381617 0.050795 0.000807
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_gegenbauer`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

- **Call:** `gauss_gegenbauer($lambda, $nodes, $weights, $work)`. It fills the array references in place and returns `undef`. Single precision: `gauss_gegenbauer_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lambda` | number | none | the shape parameter. | It must be finite, greater than -1/2 and not 0. |
| `nodes` | array reference of numbers | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. |
| `weights` | array reference of numbers | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `work` | array reference of numbers | none | scratch space that the function overwrites. | It must have the same length as `nodes`. |

- **Result:** Nothing: the function returns `undef`. On success, `nodes` and `weights` hold the rule.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `nodes` is empty. Give an array with at least one entry.
  - `InvalidInput`: `nodes` has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.
  - `LengthMismatch`: `weights` or `work` has a different length than `nodes`. Make the arrays the same length.
  - `InvalidInput`: `lambda` is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.
  - `NoConvergence`: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Use other input. The method did not finish in its limit of steps.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(gauss_gegenbauer);

my @nodes = (0) x 4;
my @weights = (0) x 4;
my @work = (0) x 4;
gauss_gegenbauer(1.5, \@nodes, \@weights, \@work);
printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;
```

```text
nodes = -0.765055 -0.285232 0.285232 0.765055
weights = 0.156950 0.509717 0.509717 0.156950
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_jacobi`

- **In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

- **Call:** `gauss_jacobi($alpha, $beta, $nodes, $weights, $work)`. It fills the array references in place and returns `undef`. Single precision: `gauss_jacobi_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | number | none | the first shape parameter. | It must be finite and greater than -1. |
| `beta` | number | none | the second shape parameter. | It must be finite and greater than -1. |
| `nodes` | array reference of numbers | none | the list that receives the nodes. | The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. |
| `weights` | array reference of numbers | none | the list that receives the weights. | It must have the same length as `nodes`. |
| `work` | array reference of numbers | none | scratch space that the function overwrites. | It must have the same length as `nodes`. |

- **Result:** Nothing: the function returns `undef`. On success, `nodes` and `weights` hold the rule.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `nodes` is empty. Give an array with at least one entry.
  - `InvalidInput`: `nodes` has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.
  - `LengthMismatch`: `weights` or `work` has a different length than `nodes`. Make the arrays the same length.
  - `InvalidInput`: `alpha` or `beta` is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.
  - `NoConvergence`: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Use other input. The method did not finish in its limit of steps.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(gauss_jacobi);

my @nodes = (0) x 4;
my @weights = (0) x 4;
my @work = (0) x 4;
gauss_jacobi(1, 2, \@nodes, \@weights, \@work);
printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;
```

```text
nodes = -0.650779 -0.156370 0.373489 0.797296
weights = 0.086663 0.441233 0.590153 0.215284
```

- **Method:** It builds the recurrence coefficients of the family and then finds the nodes with the Golub–Welsch method.

### `gauss_from_recurrence`

- **In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

- **Call:** `gauss_from_recurrence($alpha, $beta, $nodes, $weights, $work)`. It fills the array references in place and returns `undef`. Single precision: `gauss_from_recurrence_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | array reference of numbers | unit of your variable | the first number of each recurrence pair. | Each entry must be finite. |
| `beta` | array reference of numbers | Entry 0 is the total mass; it sets the unit of the weights | the second number of each recurrence pair. | Each entry must be finite and greater than 0. Give the monic form, not the orthonormal form. |
| `nodes` | array reference of numbers | none | lists that the caller makes. | All five lists must have the same length, from 1 to 1,048,576. The nodes come out sorted. |
| `weights` | array reference of numbers | none | lists that the caller makes. | All five lists must have the same length, from 1 to 1,048,576. The nodes come out sorted. |
| `work` | array reference of numbers | none | lists that the caller makes. | All five lists must have the same length, from 1 to 1,048,576. The nodes come out sorted. |

- **Result:** Nothing: the function returns `undef`. On success, `nodes` and `weights` hold the rule.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `alpha` (the first list) is empty. Give an array with at least one entry.
  - `OrderTooLarge`: The length is above 1,048,576. Use a smaller order or a shorter array.
  - `LengthMismatch`: The five lists have different lengths. Make the arrays the same length.
  - `InvalidInput`: An entry of `alpha` is NaN or infinite, or an entry of `beta` is NaN, infinite or not above 0. Give finite numbers inside the limits of the inputs.
  - `NoConvergence`: The method uses more than 30 times the length of QL sweeps, a value overflows, or a node or weight cannot be stored. Use other input. The method did not finish in its limit of steps.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(gauss_from_recurrence recurrence_table);

my @alpha = (0) x 3;
my @beta = (0) x 3;
recurrence_table('legendre', \@alpha, \@beta);
my @nodes = (0) x 3;
my @weights = (0) x 3;
my @work = (0) x 3;
gauss_from_recurrence(\@alpha, \@beta, \@nodes, \@weights, \@work);
printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;
```

```text
nodes = -0.774597 0.000000 0.774597
weights = 0.555556 0.888889 0.555556
```

- **Method:** It finds the nodes as the eigenvalues of a small matrix that the coefficients make (Golub–Welsch method).

### `chebyshev_series`

- **In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

- **Call:** `chebyshev_series($coeffs, $x)`. It returns the number. Single precision: `chebyshev_series_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coeffs` | array reference of numbers | unit of the curve | the factor of each polynomial; entry `k` goes with order `k`. | It must have 1 or more entries. Each entry must be finite. |
| `x` | number | none | the point. | It must be finite. The accuracy limits hold for `x` from -1 to 1. |

- **Result:** A number (double precision). It has the unit of the curve.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `coeffs` is empty. Give an array with at least one entry.
  - `InvalidInput`: `coeffs` has more than 1,048,577 entries. Give finite numbers inside the limits of the inputs.
  - `InvalidInput`: An entry of `coeffs` is NaN or infinite. Give finite numbers inside the limits of the inputs.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(chebyshev_series);

my $r = chebyshev_series([1, 2, 3], 0.5);
printf "chebyshev_series = %.6f\n", $r;
```

```text
chebyshev_series = 0.500000
```

- **Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### `legendre_series`

- **In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

- **Call:** `legendre_series($coeffs, $x)`. It returns the number. Single precision: `legendre_series_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coeffs` | array reference of numbers | unit of the curve | the factor of each polynomial; entry `k` goes with order `k`. | It must have 1 or more entries. Each entry must be finite. |
| `x` | number | none | the point. | It must be finite. The accuracy limits hold for `x` from -1 to 1. |

- **Result:** A number (double precision). It has the unit of the curve.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `coeffs` is empty. Give an array with at least one entry.
  - `InvalidInput`: `coeffs` has more than 1,048,577 entries. Give finite numbers inside the limits of the inputs.
  - `InvalidInput`: An entry of `coeffs` is NaN or infinite. Give finite numbers inside the limits of the inputs.
  - `InvalidInput`: `x` is NaN or infinite. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(legendre_series);

my $r = legendre_series([1, 2, 3], 0.5);
printf "legendre_series = %.6f\n", $r;
```

```text
legendre_series = 1.625000
```

- **Method:** It uses Clenshaw summation, which adds the terms from the last one back to the first, with no list in memory.

### `stieltjes`

- **In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

- **Call:** `stieltjes($nodes, $weights, $alpha, $beta, $work)`. It fills the array references in place and returns `undef`. Single precision: `stieltjes_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nodes` | array reference of numbers | the points, `N` of them, in the unit of your variable | the points, `N` of them, in the unit of your variable. | Each must be finite. `N` is from 1 to 1,048,576. |
| `weights` | array reference of numbers | none | the mass of each point, `N` of them. | Each must be finite and greater than 0. |
| `alpha` | array reference of numbers | none | array references that receive the coefficients. | They must have the same length, from 1 up to `N`. |
| `beta` | array reference of numbers | none | array references that receive the coefficients. | They must have the same length, from 1 up to `N`. |
| `work` | array reference of numbers | none | scratch space of exactly 2 times `N` entries. | - |

- **Result:** Nothing: the function returns `undef`. On success, `alpha` and `beta` hold the coefficients. `$beta->[0]` is the total mass.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `nodes` is empty. Give an array with at least one entry.
  - `InvalidInput`: `nodes` has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.
  - `LengthMismatch`: `weights`, `alpha`, `beta` or `work` has a wrong length. Make the arrays the same length.
  - `InvalidInput`: A node is NaN or infinite, or a weight is NaN, infinite or not above 0. Give finite numbers inside the limits of the inputs.
  - `InvalidInput`: A residual norm is not above 0 or is not finite. This happens when there are too few different points. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(stieltjes);

my @nodes = (0.0, 1.0, 2.0, 3.0);
my @weights = (1.0, 1.0, 1.0, 1.0);
my @alpha = (0) x 2;
my @beta = (0) x 2;
my @work = (0) x 8;
stieltjes(\@nodes, \@weights, \@alpha, \@beta, \@work);
printf "%s = %s\n", 'alpha', join q{ }, map { sprintf '%.6f', $_ } @alpha;
printf "%s = %s\n", 'beta', join q{ }, map { sprintf '%.6f', $_ } @beta;
```

```text
alpha = 1.500000 1.500000
beta = 4.000000 1.250000
```

- **Method:** It builds each polynomial from the two before it and measures its size with the weights (the discrete Stieltjes procedure).

### `lanczos`

- **In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

- **Call:** `lanczos($nodes, $weights, $alpha, $beta, $work)`. It fills the array references in place and returns `undef`. Single precision: `lanczos_f32`, with the same arguments and the limits of single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nodes` | array reference of numbers | the points, `N` of them, in the unit of your variable | the points, `N` of them, in the unit of your variable. | Each must be finite. `N` is from 1 to 1,048,576. |
| `weights` | array reference of numbers | none | the mass of each point, `N` of them. | Each must be finite and greater than 0. |
| `alpha` | array reference of numbers | none | array references that receive the coefficients. | They must have the same length, from 1 up to `N`. |
| `beta` | array reference of numbers | none | array references that receive the coefficients. | They must have the same length, from 1 up to `N`. |
| `work` | array reference of numbers | none | scratch space of exactly 2 times `N` entries. | - |

- **Result:** Nothing: the function returns `undef`. On success, `alpha` and `beta` hold the coefficients. `$beta->[0]` is the total mass.

- **Errors:** the function throws an exception object (see [Errors](#errors)). The cases are:

  - `EmptySlice`: `nodes` is empty. Give an array with at least one entry.
  - `InvalidInput`: `nodes` has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.
  - `LengthMismatch`: `weights`, `alpha`, `beta` or `work` has a wrong length. Make the arrays the same length.
  - `InvalidInput`: A node is NaN or infinite, or a weight is NaN, infinite or not above 0. Give finite numbers inside the limits of the inputs.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(lanczos);

my @nodes = (0.0, 1.0, 2.0, 3.0);
my @weights = (1.0, 1.0, 1.0, 1.0);
my @alpha = (0) x 2;
my @beta = (0) x 2;
my @work = (0) x 8;
lanczos(\@nodes, \@weights, \@alpha, \@beta, \@work);
printf "%s = %s\n", 'alpha', join q{ }, map { sprintf '%.6f', $_ } @alpha;
printf "%s = %s\n", 'beta', join q{ }, map { sprintf '%.6f', $_ } @beta;
```

```text
alpha = 1.500000 1.500000
beta = 4.000000 1.250000
```

- **Method:** It turns the problem into a matrix and reduces it with plane rotations (the Lanczos method).

## Errors

A failure throws an object. Its class is a subclass of `Math::RiceMath::Orthopoly::Error`. The object turns into its message text when you print it.

Classes:

- `InvalidInput`: an input is not allowed (for example NaN, or a value outside its range).
- `OrderTooLarge`: an order or a length is above the limit, 1,048,576 for an order.
- `LengthMismatch`: two arrays must have the same length and do not.
- `EmptySlice`: an array has no entry.
- `NoConvergence`: the method did not finish in its limit of steps.
- `NullPointer`, `Panic` and `UnknownError`: faults inside the C library. You should not see them.
- `UnknownFamily`: the name of a family is not known.
- `LibraryNotFound`: the C library did not load. The message names both places that the module looked in.

Fields (call each as a method; a field that does not apply is `undef`):

- `status`: the status number of the C library.
- `kind_name`: the class name without the prefix, for example `LengthMismatch`.
- `field`: the name of the input that has the fault.
- `reason`: a short text that says why the input is wrong.
- `value`: the value that was found.
- `limit`: the limit that was broken.
- `max`: for `OrderTooLarge`, the same as `limit`.
- `found` and `expected`: for `LengthMismatch`, the length that you gave and the length that the function needs.

The module tests the lengths of the arrays before it calls the C library.

To catch an error, use `eval` and test the class with `isa`. The second quick start program shows this.

## Number types

- The functions take and return Perl numbers. A Perl number is a double precision number (`f64`, about 16 digits).
- A function with the suffix `_f32` works in single precision (`f32`, about 7 digits). It still takes and returns Perl numbers, but the C library rounds them to single precision.
- An order or a length is a whole number from 0 to 1,048,576.
- NaN (not a number) and infinity are not allowed as input.

## Accuracy

The library was compared with two other sources: values from the mpmath package at 60 digits, and values from the scipy package in double precision (or a second formula where scipy has no routine). A third check tests properties that the results must have. The Perl module gives the same bits as the C library, because it calls it. The [validation report](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/validation-report.json) holds all numbers.

Each error in the report is scaled: it is the error divided by a size that fits the routine (the machine epsilon times a magnitude for values, the scale of the nodes or the weight for Gauss rules). You cannot compare these numbers with plain absolute errors.

- `f64`: 17,735 value and coefficient rows compared. Largest scaled error against mpmath: 3.58 (`gen_laguerre_l_with_derivative`). Largest against scipy: 1.0 (`gauss_chebyshev_u`).
- `f32`: 17,627 value and coefficient rows compared. Largest scaled error against mpmath: 2.878 (`gen_laguerre_l_with_derivative`). Largest against scipy: 1.066 (`gauss_chebyshev_u`).

Inside the Hermite zeros, values that overflow have no accuracy promise.

Not in this language: chebyshev_t_u, chebyshev_t_propagate, chebyshev_t_with_derivative_u, chebyshev_t_with_derivative_propagate, chebyshev_u_with_derivative_u, chebyshev_u_with_derivative_propagate, gegenbauer_c_u, gegenbauer_c_propagate, gegenbauer_c_with_derivative_u, gegenbauer_c_with_derivative_propagate, hermite_h_u, hermite_h_propagate, hermite_h_with_derivative_u, hermite_h_with_derivative_propagate, hermite_he_u, hermite_he_propagate, hermite_he_with_derivative_u, hermite_he_with_derivative_propagate, jacobi_p_u, jacobi_p_propagate, jacobi_p_with_derivative_u, jacobi_p_with_derivative_propagate, laguerre_l_u, laguerre_l_propagate, laguerre_l_with_derivative_u, laguerre_l_with_derivative_propagate, gen_laguerre_l_u, gen_laguerre_l_propagate, gen_laguerre_l_with_derivative_u, gen_laguerre_l_with_derivative_propagate, legendre_p_u, legendre_p_propagate, legendre_p_with_derivative_u, legendre_p_with_derivative_propagate

## Release notes

The Perl module is on CPAN as Math::RiceMath::Orthopoly: install it with `cpanm Math::RiceMath::Orthopoly`. The source is also in this repository. The newest entries come first.

- Rust crate 0.1.1 (2026-12-08): the version number is 0.1.1, the same as in the Python and JavaScript packages. The functions do not change. The Perl module has the version 0.1.1.
- Rust crate 0.1.0 (2026-12-08): the first release of the core. It has 45 functions for `f32` and `f64`: polynomial values, recurrence coefficients, Gauss rules, series sums, `stieltjes` and `lanczos`. The Perl module gives all of them, except the three methods of the `Family` type. The repository also holds the pages for Go, MATLAB and Octave, and Excel.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-orthopoly/blob/main/CHANGELOG.md).

## Help

To ask a question or report a fault, use the [issues page](https://github.com/ricemath/ricemath-orthopoly/issues).

## Technical notes

The module binds the C library (see [the C page](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md)) with FFI::Platypus, its only runtime dependency. It needs no C compiler to load. The results are the bits of the Rust core.

The module is table driven. One table in `perl/lib/Math/RiceMath/Orthopoly.pm` lists each function, its C name and its argument names. The code installs each function and its `_f32` twin from that table. Before each call it checks the lengths of the arrays and adds the length arguments that the C function needs. A family is turned into a code and two parameters. After the call it reads the status and the detail record, and throws the error object when the status is not 0.

Checks that the gate runs for the Perl dist:

- `perl -c` and `podchecker`.
- `perlcritic` at severity 3 with `perl/.perlcriticrc`.
- `perltidy` with `perl/.perltidyrc`, with no change allowed.
- `prove -I perl/lib -r perl/t`. The tests replay a transcript of results through the module and compare status, bits and detail fields with the Rust core. A document test runs every `perl` example block of this page and compares its output with the `text` block after it.

Write a lint exception only in this form:

```perl
## no critic (Policy::Name) -- reason
```

## Measured inputs

A real input can be a measured value: a hash reference `{ value => ..., std_dev => ... }`. You can mix measured inputs with plain numbers in the original argument order. The order `n` stays a plain number. The call with the same name then returns `value`, `std_dev` and `gradient`. A pair function returns `value` and `derivative`, each with these keys.

The plain call does not change: it has the same arguments, return type, result bits and errors as before, and it needs no new dependency.

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(legendre_p);

my $plain = legendre_p( 2, 0.5 );
my $r     = legendre_p( 2, { value => 0.5, std_dev => 0.1 } );
printf "plain %.4f\n", $plain;
printf "value %.4f std_dev %.4f gradient %.4f\n", $r->{value}, $r->{std_dev}, $r->{gradient}[0];
```

```text
plain -0.1250
value -0.1250 std_dev 0.1500 gradient 1.5000
```

The inputs are independent: the call assumes that the errors of different inputs are not related. A `std_dev` of 0 means an exact input. A negative, infinite or NaN `std_dev` throws an error. A RiceMath `Uncertain` object throws an error because it would lose the correlation.

If the interval of two standard deviations around an input leaves its valid range, the call still returns the full result and warns with `near_limit` and the input name. Near a seam of the function the result for an output can be `undef`, with the reason in `unavailable`.

For related inputs, use the `gradient`. The variance is the sum over all pairs of `gradient[i] * gradient[j] * covariance[i][j]`. The gradient order is the parameters, then `x`.

```perl
use strict;
use warnings;
use Math::RiceMath::Orthopoly qw(gen_laguerre_l);

my $r = gen_laguerre_l( 1, { value => 1, std_dev => 0.5 }, { value => 0.5, std_dev => 0.5 } );
my ( $g1, $g2 ) = @{ $r->{gradient} };
my $var = 0.25 * $g1**2 + 0.25 * $g2**2 + 2 * $g1 * $g2 * 1 * 0.5 * 0.5;
$var = 0 if $var < 0;
printf "independent %.4f\n", $r->{std_dev};
printf "correlated %.4f\n", sqrt $var;
```

```text
independent 0.7071
correlated 0.0000
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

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
