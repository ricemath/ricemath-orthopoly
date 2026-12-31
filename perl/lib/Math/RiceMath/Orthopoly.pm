package Math::RiceMath::Orthopoly;

use strict;
use warnings;

use Exporter 'import';

our $VERSION = 'v0.1.2';
our @EXPORT_OK;
use Math::RiceMath::Orthopoly::Special qw(
    assoc_legendre_p
    assoc_legendre_p_all
    assoc_legendre_p_orthonormal
    assoc_legendre_p_orthonormal_all
    assoc_legendre_p_orthonormal_with_dtheta
    assoc_legendre_p_schmidt
    assoc_legendre_p_schmidt_all
    assoc_legendre_p_schmidt_with_dtheta
    assoc_legendre_p_with_dtheta
    complex_spherical_harmonic
    family_check
    family_is_symmetric
    family_support
    max_order
    real_spherical_harmonic
    zernike
    zernike_fit
    zernike_fit_work_len
    zernike_nm_to_noll
    zernike_nm_to_osa
    zernike_noll_to_nm
    zernike_osa_to_nm
    zernike_radial
    zernike_radial_with_derivative
    zernike_rms
    zernike_rms_total
    zernike_wavefront
    zernike_wavefront_with_gradient
    zernike_with_gradient
);
push @EXPORT_OK, @Math::RiceMath::Orthopoly::Special::EXPORT_OK;
use Math::RiceMath::Orthopoly::FFI      ();
use Math::RiceMath::Orthopoly::Measured ();
my $error_class = 'Math::RiceMath::Orthopoly::Error';
my $ffi         = Math::RiceMath::Orthopoly::FFI::load();
my @table;
my %family_code = (
    legendre    => 0,
    chebyshev_t => 1,
    chebyshev_u => 2,
    hermite_h   => 3,
    hermite_he  => 4,
    laguerre    => 5,
    gegenbauer  => 6,
    jacobi      => 7
);

for my $family (
    qw(chebyshev_t chebyshev_u hermite_h hermite_he gegenbauer_c jacobi_p
    laguerre_l gen_laguerre_l legendre_p)
    )
{
    my @params
        = $family eq 'gegenbauer_c'   ? ('lambda')
        : $family eq 'gen_laguerre_l' ? ('alpha')
        : $family eq 'jacobi_p'       ? qw(alpha beta)
        :                               ();
    push @table, map {
        [   "$family$_", "rm_orthopoly_$family$_",
            [ ( $_ eq '_all' ? () : 'n' ), @params, 'x', ( $_ eq '_all' ? 'out' : () ) ]
        ]
    } q{}, '_with_derivative', '_all';
}
push @table,
    map { [ $_, "rm_orthopoly_$_", [qw(nodes weights)] ] } qw(gauss_chebyshev_t gauss_chebyshev_u);
push @table,
    [
    'gauss_from_recurrence', 'rm_orthopoly_gauss_from_recurrence',
    [qw(alpha beta nodes weights work)]
    ];
push @table,
    map { [ $_, "rm_orthopoly_$_", [qw(nodes weights alpha beta work)] ] } qw(stieltjes lanczos);
my %rules = (
    gauss_legendre          => [qw(nodes weights)],
    gauss_lobatto_legendre  => [qw(nodes weights)],
    gauss_radau_legendre    => [qw(nodes weights)],
    gauss_hermite           => [qw(nodes weights work)],
    gauss_hermite_e         => [qw(nodes weights work)],
    gauss_laguerre          => [qw(nodes weights work)],
    gauss_gen_laguerre      => [qw(alpha nodes weights work)],
    gauss_gegenbauer        => [qw(lambda nodes weights work)],
    gauss_jacobi            => [qw(alpha beta nodes weights work)],
    recurrence_coefficients => [qw(family k)],
    recurrence_table        => [qw(family alpha beta)],
    chebyshev_series        => [qw(coeffs x)],
    legendre_series         => [qw(coeffs x)],
);
push @table, map { [ $_, "rm_orthopoly_$_", $rules{$_} ] } sort keys %rules;

sub _family {
    my ($family) = @_;
    my ( $name, @param ) = ref $family eq 'ARRAY' ? @{$family} : ($family);
    return ( $family_code{ $name // q{} } // -1, $param[0] // 0, $param[1] // 0 );
}

sub _prepare {
    my ( $args, $list, $mode ) = @_;
    if ( exists $args->{family} ) { splice @{$list}, 0, 1, _family( $args->{family} ) }
    if ( exists $args->{out} )    { push @{$list}, _length( 'out', $args->{out} ) }
    if ( exists $args->{coeffs} ) { splice @{$list}, 1, 0, _length( 'coeffs', $args->{coeffs} ) }
    if ( $mode eq 'table' ) {
        my $len = _length( 'alpha', $args->{alpha} );
        _length( 'beta', $args->{beta}, $len );
        push @{$list}, $len;
    }
    return if !exists $args->{nodes};
    my $n = _length( 'nodes', $args->{nodes} );
    _length( 'weights', $args->{weights}, $n );
    if ( $mode eq 'discrete' ) {
        my $m = _length( 'alpha', $args->{alpha} );
        _length( 'beta', $args->{beta}, $m );
        _length( 'work', $args->{work}, 2 * $n );
        splice @{$list}, 2, 0, $n;
        splice @{$list}, 5, 0, $m;
        return;
    }
    if    ( $mode eq 'recurrence' ) { _length( $_,     $args->{$_},   $n ) for qw(alpha beta work) }
    elsif ( exists $args->{work} )  { _length( 'work', $args->{work}, $n ) }
    push @{$list}, $n;
    return;
}

sub _length {
    my ( $name, $array, $expected ) = @_;
    if ( ref $array ne 'ARRAY' ) {
        $error_class->throw(
            status => 1,
            field  => $name,
            reason => 'must be an array reference'
        );
    }
    if ( defined $expected && @{$array} != $expected ) {
        $error_class->throw(
            status => 3,
            field  => $name,
            value  => scalar @{$array},
            limit  => $expected
        );
    }
    return scalar @{$array};
}

sub _call {
    my ( $function, $names, $mode, @args ) = @_;
    if ( @args != @{$names} ) {
        $error_class->throw(
            status => 3,
            field  => 'arguments',
            value  => scalar @args,
            limit  => scalar @{$names}
        );
    }
    my %args;
    @args{ @{$names} } = @args;
    _prepare( \%args, \@args, $mode );
    my ( $value, $derivative ) = ( 0, 0 );
    my $pair = $mode eq 'pair'   || $mode eq 'coef';
    my $one  = $mode eq 'scalar' || $mode eq 'series';
    push @args, \$value if $one || $pair;
    push @args, \$derivative if $pair;
    my $detail = Math::RiceMath::Orthopoly::FFI::Detail->new();
    my $status = $function->call( @args, $detail );

    if ($status) {
        my %data = ( status => $status );
        $data{field}  = ( split /\0/xms, $detail->name )[0]   if $status >= 1 && $status <= 4;
        $data{reason} = ( split /\0/xms, $detail->reason )[0] if $status == 1 || $status == 5;
        @data{qw(value limit)} = ( $detail->value, $detail->limit )
            if $status == 2 || $status == 3;
        $error_class->throw(%data);
    }
    return { value => $value, derivative => $derivative } if $mode eq 'pair';
    return { alpha => $value, beta       => $derivative } if $mode eq 'coef';
    return $one ? $value : undef;
}

sub _mode {
    my ($name) = @_;
    return
          $name =~ /_with_derivative\z/xms        ? 'pair'
        : $name =~ /_all\z/xms                    ? 'array'
        : $name =~ /\A(?:stieltjes|lanczos)\z/xms ? 'discrete'
        : $name eq 'gauss_from_recurrence'        ? 'recurrence'
        : $name eq 'recurrence_coefficients'      ? 'coef'
        : $name eq 'recurrence_table'             ? 'table'
        : $name =~ /_series\z/xms                 ? 'series'
        : $name =~ /\Agauss_/xms                  ? 'arrays'
        :                                           'scalar';
}

sub _types {
    my ( $mode, $real, $names ) = @_;
    my $arrays = $mode =~ /\A(?:discrete|recurrence|table)\z/xms;
    my @types  = map {
              $_ eq 'n' || $_ eq 'k'                                ? 'size_t'
            : $_ eq 'family'                                        ? ( 'sint32', $real, $real )
            : /\A(?:nodes|weights|work|out|coeffs)\z/xms || $arrays ? "$real\[\]"
            : $real
    } @{$names};
    push @types, 'size_t' if $mode =~ /\A(?:array|arrays|recurrence|table)\z/xms;
    if ( $mode eq 'discrete' ) {
        splice @types, 2, 0, 'size_t';
        splice @types, 5, 0, 'size_t';
    }
    splice @types, 1, 0, 'size_t' if $mode eq 'series';
    my $outputs
        = $mode eq 'pair' || $mode eq 'coef' ? 2 : $mode =~ /\A(?:scalar|series)\z/xms ? 1 : 0;
    return ( @types, ("$real*") x $outputs );
}

sub _install {
    for my $row (@table) {
        my ( $name, $cname, $names ) = @{$row};
        for my $suffix ( q{}, '_f32' ) {
            my $real     = $suffix ? 'float' : 'double';
            my $mode     = _mode($name);
            my @types    = _types( $mode, $real, $names );
            my $function = $ffi->function( "$cname$suffix", [ @types, 'detail*' ], 'sint32' );
            push @EXPORT_OK, "$name$suffix";
            ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install only names from the fixed public function table.
            no strict 'refs';
            if ( $mode eq 'scalar' || $mode eq 'pair' ) {
                my $propagate = "rm_orthopoly_${name}_propagate$suffix";
                *{"$name$suffix"} = sub {
                    ## Look for measured records only when an argument is not a plain value.
                    for my $arg (@_) {
                        return Math::RiceMath::Orthopoly::Measured::call(
                            [ $ffi, $propagate, $names, $mode, $real ], @_ )
                            if ref $arg;
                    }
                    return _call( $function, $names, $mode, @_ );
                };
                next;
            }
            *{"$name$suffix"} = sub { return _call( $function, $names, $mode, @_ ) };
        }
    }

    return;
}
_install();

# Recurrence coefficients with uncertain family parameters (a and b). A parameter is a number or
# { value, std_dev }; a parameter that the family does not use is exact zero.
sub _recurrence_u {
    my ( $real,  $family, $k ) = @_;
    my ( $name,  @param ) = ref $family eq 'ARRAY' ? @{$family} : ($family);
    my ( @value, @sd );
    for my $i ( 0, 1 ) {
        ## no critic (Subroutines::ProtectPrivateSubs) -- Same distribution; the helper stays private.
        my ( $v, $s )
            = Math::RiceMath::Orthopoly::Measured::_split( $i ? 'b' : 'a', $param[$i] // 0 );
        push @value, $v;
        push @sd,    $s;
    }
    my ($code) = _family($name);
    return Math::RiceMath::Orthopoly::Measured::recurrence( $ffi, $real,
        { code => $code, k => $k, values => \@value, sds => \@sd } );
}

sub _recurrence_propagate {
    my ( $real, $args ) = @_;
    my ( $name, $k, $values, $sds, $corr ) = @{$args};
    _length( 'value',   $values, 2 );
    _length( 'std_dev', $sds,    2 );
    my ($code) = _family($name);
    return Math::RiceMath::Orthopoly::Measured::recurrence( $ffi, $real,
        { code => $code, k => $k, values => $values, sds => $sds, corr => $corr } );
}

for my $suffix ( q{}, '_f32' ) {
    my $real = $suffix ? 'float' : 'double';
    push @EXPORT_OK, "recurrence_coefficients_u$suffix", "recurrence_coefficients_propagate$suffix";
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install only the two fixed public names.
    no strict 'refs';
    *{"recurrence_coefficients_u$suffix"} = sub { return _recurrence_u( $real, @_ ) };
    *{"recurrence_coefficients_propagate$suffix"}
        = sub { return _recurrence_propagate( $real, [@_] ) };
}
1;

__END__

=head1 NAME

Math::RiceMath::Orthopoly - orthogonal polynomial values, recurrence coefficients and Gauss rules from a verified Rust core

=head1 VERSION

This document describes version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(legendre_p gauss_legendre);

    # One value: the Legendre polynomial of order 3 at the point 0.5.
    printf "legendre_p(3, 0.5) = %.6f\n", legendre_p( 3, 0.5 );

    # A Gauss rule with 4 nodes. The weights add up to 2.
    my @nodes   = (0) x 4;
    my @weights = (0) x 4;
    gauss_legendre( \@nodes, \@weights );
    my $sum = 0;
    $sum += $_ for @weights;
    printf "sum of weights = %.6f\n", $sum;

This program prints C<legendre_p(3, 0.5) = -0.437500> and C<sum of weights = 2.000000>.

=head1 DESCRIPTION

This module calculates orthogonal polynomials. It gives the value of a polynomial at a point.
It gives the recurrence coefficients of a family.
It gives Gauss rules: lists of nodes and weights that find the area under a curve.
It sums series of Chebyshev and Legendre polynomials.

The module calls the verified Rust core.
It does this through the C<ricemath-orthopoly-capi> C shared library, with L<FFI::Platypus>.
Prebuilt binaries are at L<https://github.com/ricemath/ricemath-orthopoly/releases>.
You can also set C<RICEMATH_ORTHOPOLY_LIB> to the path of the library file.
Set it before the module loads.

The classical polynomial, recurrence, series and quadrature functions have twins
with the suffix C<_f32> for single precision.
The family queries, associated Legendre functions, spherical harmonics and Zernike
functions documented below use double precision.
Arguments are positional.
Array references are filled in place.
You make the output arrays and the scratch arrays before the call.

A family is a name or an array reference.
The names are C<legendre>, C<chebyshev_t>, C<chebyshev_u>, C<hermite_h>, C<hermite_he>, C<laguerre>, C<gegenbauer> and C<jacobi>.
An array reference holds the name and its parameters, for example C<['jacobi', 1, 2]>.
An unknown name throws C<UnknownFamily>.

=head1 INSTALLATION

Install the prebuilt C<ricemath-orthopoly-capi> shared library.
Download it from L<https://github.com/ricemath/ricemath-orthopoly/releases>.
You can also set C<RICEMATH_ORTHOPOLY_LIB> to the library file path.
Then install the module:

    cpanm Math::RiceMath::Orthopoly

The module needs Perl 5.20 or later.
It needs L<FFI::Platypus> version 2.00 or later.
It needs no C compiler when it loads.

=head1 EXPORTS

The module exports nothing by default.
Name the functions that you want in the import line.
Every function in C<@EXPORT_OK> is a public function:

    use Math::RiceMath::Orthopoly qw(legendre_p gauss_legendre);

=head1 FUNCTIONS

Every function below is in C<@EXPORT_OK>. Each has a C<_f32> twin.

=head2 legendre_p

In plain words: Tells you the value of the Legendre polynomial of order C<< n >> at the point C<< x >>. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

Call: C<< legendre_p($n, $x) >>. It returns the number. Single precision: C<< legendre_p_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< n >>: type integer. Meaning: the order of the polynomial. Limits: It must be 0 or more and at most 1,048,576.

C<< x >>: type number. Meaning: the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take C<< x >> from -1 to 1 for this family.

Result: A number (a Perl number, double precision). It has no unit.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< OrderTooLarge >>: C<< n >> is above 1,048,576. Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(legendre_p);

    my $r = legendre_p(3, 0.5);
    printf "legendre_p = %.6f\n", $r;

Output:

    legendre_p = -0.437500

=head2 legendre_p_f32

The single precision twin of C<< legendre_p >>. It takes the same arguments and has the limits of single precision.

=head2 legendre_p_with_derivative

In plain words: Tells you the value of the Legendre polynomial and its slope at the point C<< x >>. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Call: C<< legendre_p_with_derivative($n, $x) >>. It returns a hash reference. Single precision: C<< legendre_p_with_derivative_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< n >>: type integer. Meaning: the order of the polynomial. Limits: It must be 0 or more and at most 1,048,576.

C<< x >>: type number. Meaning: the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take C<< x >> from -1 to 1 for this family.

Result: A hash reference with two numbers: C<< value >> (the polynomial) and C<< derivative >> (its slope at C<< x >>).

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< OrderTooLarge >>: C<< n >> is above 1,048,576. Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(legendre_p_with_derivative);

    my $r = legendre_p_with_derivative(3, 0.5);
    printf "value = %.6f, derivative = %.6f\n", $r->{value}, $r->{derivative};

Output:

    value = -0.437500, derivative = 0.375000

=head2 legendre_p_with_derivative_f32

The single precision twin of C<< legendre_p_with_derivative >>. It takes the same arguments and has the limits of single precision.

=head2 legendre_p_all

In plain words: Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point C<< x >>. Use it when you need many orders at one point.

Call: C<< legendre_p_all($x, $out) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< legendre_p_all_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< x >>: type number. Meaning: the point where you want the values. Limits: It must be finite (not NaN and not infinite).

C<< out >>: type array reference of numbers. Meaning: the list (array reference) that receives the values. Limits: The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

Result: Nothing: the function returns C<< undef >>. On success, C<< $out->[$k] >> holds the value for order C<< k >>. On failure, C<< out >> stays unchanged.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< out >> is empty. Give an array with at least one entry.

Case: C<< OrderTooLarge >>: C<< out >> has more than 1,048,577 entries (the order is above 1,048,576). Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(legendre_p_all);

    my @out = (0) x 4;
    legendre_p_all(0.5, \@out);
    printf "%s = %s\n", 'out', join q{ }, map { sprintf '%.6f', $_ } @out;

Output:

    out = 1.000000 0.500000 -0.125000 -0.437500

=head2 legendre_p_all_f32

The single precision twin of C<< legendre_p_all >>. It takes the same arguments and has the limits of single precision.

=head2 chebyshev_t

In plain words: Tells you the value of the Chebyshev polynomial of the first kind of order C<< n >> at the point C<< x >>. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

Call: C<< chebyshev_t($n, $x) >>. It returns the number. Single precision: C<< chebyshev_t_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< n >>: type integer. Meaning: the order of the polynomial. Limits: It must be 0 or more and at most 1,048,576.

C<< x >>: type number. Meaning: the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take C<< x >> from -1 to 1 for this family.

Result: A number (a Perl number, double precision). It has no unit.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< OrderTooLarge >>: C<< n >> is above 1,048,576. Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(chebyshev_t);

    my $r = chebyshev_t(3, 0.5);
    printf "chebyshev_t = %.6f\n", $r;

Output:

    chebyshev_t = -1.000000

=head2 chebyshev_t_f32

The single precision twin of C<< chebyshev_t >>. It takes the same arguments and has the limits of single precision.

=head2 chebyshev_t_with_derivative

In plain words: Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point C<< x >>. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Call: C<< chebyshev_t_with_derivative($n, $x) >>. It returns a hash reference. Single precision: C<< chebyshev_t_with_derivative_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< n >>: type integer. Meaning: the order of the polynomial. Limits: It must be 0 or more and at most 1,048,576.

C<< x >>: type number. Meaning: the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take C<< x >> from -1 to 1 for this family.

Result: A hash reference with two numbers: C<< value >> (the polynomial) and C<< derivative >> (its slope at C<< x >>).

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< OrderTooLarge >>: C<< n >> is above 1,048,576. Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(chebyshev_t_with_derivative);

    my $r = chebyshev_t_with_derivative(3, 0.5);
    printf "value = %.6f, derivative = %.6f\n", $r->{value}, $r->{derivative};

Output:

    value = -1.000000, derivative = 0.000000

=head2 chebyshev_t_with_derivative_f32

The single precision twin of C<< chebyshev_t_with_derivative >>. It takes the same arguments and has the limits of single precision.

=head2 chebyshev_t_all

In plain words: Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point C<< x >>. Use it when you need many orders at one point.

Call: C<< chebyshev_t_all($x, $out) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< chebyshev_t_all_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< x >>: type number. Meaning: the point where you want the values. Limits: It must be finite (not NaN and not infinite).

C<< out >>: type array reference of numbers. Meaning: the list (array reference) that receives the values. Limits: The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

Result: Nothing: the function returns C<< undef >>. On success, C<< $out->[$k] >> holds the value for order C<< k >>. On failure, C<< out >> stays unchanged.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< out >> is empty. Give an array with at least one entry.

Case: C<< OrderTooLarge >>: C<< out >> has more than 1,048,577 entries (the order is above 1,048,576). Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(chebyshev_t_all);

    my @out = (0) x 4;
    chebyshev_t_all(0.5, \@out);
    printf "%s = %s\n", 'out', join q{ }, map { sprintf '%.6f', $_ } @out;

Output:

    out = 1.000000 0.500000 -0.500000 -1.000000

=head2 chebyshev_t_all_f32

The single precision twin of C<< chebyshev_t_all >>. It takes the same arguments and has the limits of single precision.

=head2 chebyshev_u

In plain words: Tells you the value of the Chebyshev polynomial of the second kind of order C<< n >> at the point C<< x >>. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

Call: C<< chebyshev_u($n, $x) >>. It returns the number. Single precision: C<< chebyshev_u_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< n >>: type integer. Meaning: the order of the polynomial. Limits: It must be 0 or more and at most 1,048,576.

C<< x >>: type number. Meaning: the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take C<< x >> from -1 to 1 for this family.

Result: A number (a Perl number, double precision). It has no unit.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< OrderTooLarge >>: C<< n >> is above 1,048,576. Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(chebyshev_u);

    my $r = chebyshev_u(3, 0.5);
    printf "chebyshev_u = %.6f\n", $r;

Output:

    chebyshev_u = -1.000000

=head2 chebyshev_u_f32

The single precision twin of C<< chebyshev_u >>. It takes the same arguments and has the limits of single precision.

=head2 chebyshev_u_with_derivative

In plain words: Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point C<< x >>. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Call: C<< chebyshev_u_with_derivative($n, $x) >>. It returns a hash reference. Single precision: C<< chebyshev_u_with_derivative_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< n >>: type integer. Meaning: the order of the polynomial. Limits: It must be 0 or more and at most 1,048,576.

C<< x >>: type number. Meaning: the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take C<< x >> from -1 to 1 for this family.

Result: A hash reference with two numbers: C<< value >> (the polynomial) and C<< derivative >> (its slope at C<< x >>).

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< OrderTooLarge >>: C<< n >> is above 1,048,576. Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(chebyshev_u_with_derivative);

    my $r = chebyshev_u_with_derivative(3, 0.5);
    printf "value = %.6f, derivative = %.6f\n", $r->{value}, $r->{derivative};

Output:

    value = -1.000000, derivative = 2.000000

=head2 chebyshev_u_with_derivative_f32

The single precision twin of C<< chebyshev_u_with_derivative >>. It takes the same arguments and has the limits of single precision.

=head2 chebyshev_u_all

In plain words: Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point C<< x >>. Use it when you need many orders at one point.

Call: C<< chebyshev_u_all($x, $out) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< chebyshev_u_all_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< x >>: type number. Meaning: the point where you want the values. Limits: It must be finite (not NaN and not infinite).

C<< out >>: type array reference of numbers. Meaning: the list (array reference) that receives the values. Limits: The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

Result: Nothing: the function returns C<< undef >>. On success, C<< $out->[$k] >> holds the value for order C<< k >>. On failure, C<< out >> stays unchanged.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< out >> is empty. Give an array with at least one entry.

Case: C<< OrderTooLarge >>: C<< out >> has more than 1,048,577 entries (the order is above 1,048,576). Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(chebyshev_u_all);

    my @out = (0) x 4;
    chebyshev_u_all(0.5, \@out);
    printf "%s = %s\n", 'out', join q{ }, map { sprintf '%.6f', $_ } @out;

Output:

    out = 1.000000 1.000000 0.000000 -1.000000

=head2 chebyshev_u_all_f32

The single precision twin of C<< chebyshev_u_all >>. It takes the same arguments and has the limits of single precision.

=head2 hermite_h

In plain words: Tells you the value of the Hermite polynomial in the physicists' form of order C<< n >> at the point C<< x >>. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

Call: C<< hermite_h($n, $x) >>. It returns the number. Single precision: C<< hermite_h_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< n >>: type integer. Meaning: the order of the polynomial. Limits: It must be 0 or more and at most 1,048,576.

C<< x >>: type number. Meaning: the point where you want the value. Limits: It must be finite (not NaN and not infinite). Any finite number is allowed.

Result: A number (a Perl number, double precision). It has no unit.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< OrderTooLarge >>: C<< n >> is above 1,048,576. Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(hermite_h);

    my $r = hermite_h(3, 0.5);
    printf "hermite_h = %.6f\n", $r;

Output:

    hermite_h = -5.000000

=head2 hermite_h_f32

The single precision twin of C<< hermite_h >>. It takes the same arguments and has the limits of single precision.

=head2 hermite_h_with_derivative

In plain words: Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point C<< x >>. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Call: C<< hermite_h_with_derivative($n, $x) >>. It returns a hash reference. Single precision: C<< hermite_h_with_derivative_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< n >>: type integer. Meaning: the order of the polynomial. Limits: It must be 0 or more and at most 1,048,576.

C<< x >>: type number. Meaning: the point where you want the value. Limits: It must be finite (not NaN and not infinite). Any finite number is allowed.

Result: A hash reference with two numbers: C<< value >> (the polynomial) and C<< derivative >> (its slope at C<< x >>).

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< OrderTooLarge >>: C<< n >> is above 1,048,576. Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(hermite_h_with_derivative);

    my $r = hermite_h_with_derivative(3, 0.5);
    printf "value = %.6f, derivative = %.6f\n", $r->{value}, $r->{derivative};

Output:

    value = -5.000000, derivative = -6.000000

=head2 hermite_h_with_derivative_f32

The single precision twin of C<< hermite_h_with_derivative >>. It takes the same arguments and has the limits of single precision.

=head2 hermite_h_all

In plain words: Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point C<< x >>. Use it when you need many orders at one point.

Call: C<< hermite_h_all($x, $out) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< hermite_h_all_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< x >>: type number. Meaning: the point where you want the values. Limits: It must be finite (not NaN and not infinite).

C<< out >>: type array reference of numbers. Meaning: the list (array reference) that receives the values. Limits: The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

Result: Nothing: the function returns C<< undef >>. On success, C<< $out->[$k] >> holds the value for order C<< k >>. On failure, C<< out >> stays unchanged.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< out >> is empty. Give an array with at least one entry.

Case: C<< OrderTooLarge >>: C<< out >> has more than 1,048,577 entries (the order is above 1,048,576). Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(hermite_h_all);

    my @out = (0) x 4;
    hermite_h_all(0.5, \@out);
    printf "%s = %s\n", 'out', join q{ }, map { sprintf '%.6f', $_ } @out;

Output:

    out = 1.000000 1.000000 -1.000000 -5.000000

=head2 hermite_h_all_f32

The single precision twin of C<< hermite_h_all >>. It takes the same arguments and has the limits of single precision.

=head2 hermite_he

In plain words: Tells you the value of the Hermite polynomial in the probabilists' form of order C<< n >> at the point C<< x >>. Use it when you need one value, because it fits problems with the bell curve of statistics.

Call: C<< hermite_he($n, $x) >>. It returns the number. Single precision: C<< hermite_he_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< n >>: type integer. Meaning: the order of the polynomial. Limits: It must be 0 or more and at most 1,048,576.

C<< x >>: type number. Meaning: the point where you want the value. Limits: It must be finite (not NaN and not infinite). Any finite number is allowed.

Result: A number (a Perl number, double precision). It has no unit.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< OrderTooLarge >>: C<< n >> is above 1,048,576. Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(hermite_he);

    my $r = hermite_he(3, 0.5);
    printf "hermite_he = %.6f\n", $r;

Output:

    hermite_he = -1.375000

=head2 hermite_he_f32

The single precision twin of C<< hermite_he >>. It takes the same arguments and has the limits of single precision.

=head2 hermite_he_with_derivative

In plain words: Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point C<< x >>. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Call: C<< hermite_he_with_derivative($n, $x) >>. It returns a hash reference. Single precision: C<< hermite_he_with_derivative_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< n >>: type integer. Meaning: the order of the polynomial. Limits: It must be 0 or more and at most 1,048,576.

C<< x >>: type number. Meaning: the point where you want the value. Limits: It must be finite (not NaN and not infinite). Any finite number is allowed.

Result: A hash reference with two numbers: C<< value >> (the polynomial) and C<< derivative >> (its slope at C<< x >>).

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< OrderTooLarge >>: C<< n >> is above 1,048,576. Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(hermite_he_with_derivative);

    my $r = hermite_he_with_derivative(3, 0.5);
    printf "value = %.6f, derivative = %.6f\n", $r->{value}, $r->{derivative};

Output:

    value = -1.375000, derivative = -2.250000

=head2 hermite_he_with_derivative_f32

The single precision twin of C<< hermite_he_with_derivative >>. It takes the same arguments and has the limits of single precision.

=head2 hermite_he_all

In plain words: Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point C<< x >>. Use it when you need many orders at one point.

Call: C<< hermite_he_all($x, $out) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< hermite_he_all_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< x >>: type number. Meaning: the point where you want the values. Limits: It must be finite (not NaN and not infinite).

C<< out >>: type array reference of numbers. Meaning: the list (array reference) that receives the values. Limits: The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

Result: Nothing: the function returns C<< undef >>. On success, C<< $out->[$k] >> holds the value for order C<< k >>. On failure, C<< out >> stays unchanged.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< out >> is empty. Give an array with at least one entry.

Case: C<< OrderTooLarge >>: C<< out >> has more than 1,048,577 entries (the order is above 1,048,576). Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(hermite_he_all);

    my @out = (0) x 4;
    hermite_he_all(0.5, \@out);
    printf "%s = %s\n", 'out', join q{ }, map { sprintf '%.6f', $_ } @out;

Output:

    out = 1.000000 0.500000 -0.750000 -1.375000

=head2 hermite_he_all_f32

The single precision twin of C<< hermite_he_all >>. It takes the same arguments and has the limits of single precision.

=head2 laguerre_l

In plain words: Tells you the value of the Laguerre polynomial of order C<< n >> at the point C<< x >>. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

Call: C<< laguerre_l($n, $x) >>. It returns the number. Single precision: C<< laguerre_l_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< n >>: type integer. Meaning: the order of the polynomial. Limits: It must be 0 or more and at most 1,048,576.

C<< x >>: type number. Meaning: the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take C<< x >> of 0 or more for this family.

Result: A number (a Perl number, double precision). It has no unit.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< OrderTooLarge >>: C<< n >> is above 1,048,576. Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(laguerre_l);

    my $r = laguerre_l(3, 1.0);
    printf "laguerre_l = %.6f\n", $r;

Output:

    laguerre_l = -0.666667

=head2 laguerre_l_f32

The single precision twin of C<< laguerre_l >>. It takes the same arguments and has the limits of single precision.

=head2 laguerre_l_with_derivative

In plain words: Tells you the value of the Laguerre polynomial and its slope at the point C<< x >>. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Call: C<< laguerre_l_with_derivative($n, $x) >>. It returns a hash reference. Single precision: C<< laguerre_l_with_derivative_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< n >>: type integer. Meaning: the order of the polynomial. Limits: It must be 0 or more and at most 1,048,576.

C<< x >>: type number. Meaning: the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take C<< x >> of 0 or more for this family.

Result: A hash reference with two numbers: C<< value >> (the polynomial) and C<< derivative >> (its slope at C<< x >>).

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< OrderTooLarge >>: C<< n >> is above 1,048,576. Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(laguerre_l_with_derivative);

    my $r = laguerre_l_with_derivative(3, 1.0);
    printf "value = %.6f, derivative = %.6f\n", $r->{value}, $r->{derivative};

Output:

    value = -0.666667, derivative = -0.500000

=head2 laguerre_l_with_derivative_f32

The single precision twin of C<< laguerre_l_with_derivative >>. It takes the same arguments and has the limits of single precision.

=head2 laguerre_l_all

In plain words: Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point C<< x >>. Use it when you need many orders at one point.

Call: C<< laguerre_l_all($x, $out) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< laguerre_l_all_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< x >>: type number. Meaning: the point where you want the values. Limits: It must be finite (not NaN and not infinite).

C<< out >>: type array reference of numbers. Meaning: the list (array reference) that receives the values. Limits: The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

Result: Nothing: the function returns C<< undef >>. On success, C<< $out->[$k] >> holds the value for order C<< k >>. On failure, C<< out >> stays unchanged.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< out >> is empty. Give an array with at least one entry.

Case: C<< OrderTooLarge >>: C<< out >> has more than 1,048,577 entries (the order is above 1,048,576). Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(laguerre_l_all);

    my @out = (0) x 4;
    laguerre_l_all(1.0, \@out);
    printf "%s = %s\n", 'out', join q{ }, map { sprintf '%.6f', $_ } @out;

Output:

    out = 1.000000 0.000000 -0.500000 -0.666667

=head2 laguerre_l_all_f32

The single precision twin of C<< laguerre_l_all >>. It takes the same arguments and has the limits of single precision.

=head2 gen_laguerre_l

In plain words: Tells you the value of the generalized Laguerre polynomial of order C<< n >> at the point C<< x >>. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with C<< alpha >>.

Call: C<< gen_laguerre_l($n, $alpha, $x) >>. It returns the number. Single precision: C<< gen_laguerre_l_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< n >>: type integer. Meaning: the order of the polynomial. Limits: It must be 0 or more and at most 1,048,576.

C<< alpha >>: type number. Meaning: the shape parameter. Limits: It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial.

C<< x >>: type number. Meaning: the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take C<< x >> of 0 or more for this family.

Result: A number (a Perl number, double precision). It has no unit.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< OrderTooLarge >>: C<< n >> is above 1,048,576. Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< alpha >> is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(gen_laguerre_l);

    my $r = gen_laguerre_l(3, 0.5, 1.0);
    printf "gen_laguerre_l = %.6f\n", $r;

Output:

    gen_laguerre_l = -0.604167

=head2 gen_laguerre_l_f32

The single precision twin of C<< gen_laguerre_l >>. It takes the same arguments and has the limits of single precision.

=head2 gen_laguerre_l_with_derivative

In plain words: Tells you the value of the generalized Laguerre polynomial and its slope at the point C<< x >>. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Call: C<< gen_laguerre_l_with_derivative($n, $alpha, $x) >>. It returns a hash reference. Single precision: C<< gen_laguerre_l_with_derivative_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< n >>: type integer. Meaning: the order of the polynomial. Limits: It must be 0 or more and at most 1,048,576.

C<< alpha >>: type number. Meaning: the shape parameter. Limits: It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial.

C<< x >>: type number. Meaning: the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take C<< x >> of 0 or more for this family.

Result: A hash reference with two numbers: C<< value >> (the polynomial) and C<< derivative >> (its slope at C<< x >>).

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< OrderTooLarge >>: C<< n >> is above 1,048,576. Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< alpha >> is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(gen_laguerre_l_with_derivative);

    my $r = gen_laguerre_l_with_derivative(3, 0.5, 1.0);
    printf "value = %.6f, derivative = %.6f\n", $r->{value}, $r->{derivative};

Output:

    value = -0.604167, derivative = -1.375000

=head2 gen_laguerre_l_with_derivative_f32

The single precision twin of C<< gen_laguerre_l_with_derivative >>. It takes the same arguments and has the limits of single precision.

=head2 gen_laguerre_l_all

In plain words: Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point C<< x >>. Use it when you need many orders at one point.

Call: C<< gen_laguerre_l_all($alpha, $x, $out) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< gen_laguerre_l_all_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< x >>: type number. Meaning: the point where you want the values. Limits: It must be finite (not NaN and not infinite).

C<< alpha >>: type number. Meaning: the shape parameter. Limits: It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial.

C<< out >>: type array reference of numbers. Meaning: the list (array reference) that receives the values. Limits: The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

Result: Nothing: the function returns C<< undef >>. On success, C<< $out->[$k] >> holds the value for order C<< k >>. On failure, C<< out >> stays unchanged.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< out >> is empty. Give an array with at least one entry.

Case: C<< OrderTooLarge >>: C<< out >> has more than 1,048,577 entries (the order is above 1,048,576). Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< alpha >> is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(gen_laguerre_l_all);

    my @out = (0) x 4;
    gen_laguerre_l_all(0.5, 1.0, \@out);
    printf "%s = %s\n", 'out', join q{ }, map { sprintf '%.6f', $_ } @out;

Output:

    out = 1.000000 0.500000 -0.125000 -0.604167

=head2 gen_laguerre_l_all_f32

The single precision twin of C<< gen_laguerre_l_all >>. It takes the same arguments and has the limits of single precision.

=head2 gegenbauer_c

In plain words: Tells you the value of the Gegenbauer polynomial of order C<< n >> at the point C<< x >>. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with C<< lambda >>.

Call: C<< gegenbauer_c($n, $lambda, $x) >>. It returns the number. Single precision: C<< gegenbauer_c_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< n >>: type integer. Meaning: the order of the polynomial. Limits: It must be 0 or more and at most 1,048,576.

C<< lambda >>: type number. Meaning: the shape parameter. Limits: It must be finite, greater than -1/2 and not 0.

C<< x >>: type number. Meaning: the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take C<< x >> from -1 to 1 for this family.

Result: A number (a Perl number, double precision). It has no unit.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< OrderTooLarge >>: C<< n >> is above 1,048,576. Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< lambda >> is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(gegenbauer_c);

    my $r = gegenbauer_c(3, 1.5, 0.5);
    printf "gegenbauer_c = %.6f\n", $r;

Output:

    gegenbauer_c = -1.562500

=head2 gegenbauer_c_f32

The single precision twin of C<< gegenbauer_c >>. It takes the same arguments and has the limits of single precision.

=head2 gegenbauer_c_with_derivative

In plain words: Tells you the value of the Gegenbauer polynomial and its slope at the point C<< x >>. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Call: C<< gegenbauer_c_with_derivative($n, $lambda, $x) >>. It returns a hash reference. Single precision: C<< gegenbauer_c_with_derivative_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< n >>: type integer. Meaning: the order of the polynomial. Limits: It must be 0 or more and at most 1,048,576.

C<< lambda >>: type number. Meaning: the shape parameter. Limits: It must be finite, greater than -1/2 and not 0.

C<< x >>: type number. Meaning: the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take C<< x >> from -1 to 1 for this family.

Result: A hash reference with two numbers: C<< value >> (the polynomial) and C<< derivative >> (its slope at C<< x >>).

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< OrderTooLarge >>: C<< n >> is above 1,048,576. Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< lambda >> is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(gegenbauer_c_with_derivative);

    my $r = gegenbauer_c_with_derivative(3, 1.5, 0.5);
    printf "value = %.6f, derivative = %.6f\n", $r->{value}, $r->{derivative};

Output:

    value = -1.562500, derivative = 5.625000

=head2 gegenbauer_c_with_derivative_f32

The single precision twin of C<< gegenbauer_c_with_derivative >>. It takes the same arguments and has the limits of single precision.

=head2 gegenbauer_c_all

In plain words: Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point C<< x >>. Use it when you need many orders at one point.

Call: C<< gegenbauer_c_all($lambda, $x, $out) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< gegenbauer_c_all_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< x >>: type number. Meaning: the point where you want the values. Limits: It must be finite (not NaN and not infinite).

C<< lambda >>: type number. Meaning: the shape parameter. Limits: It must be finite, greater than -1/2 and not 0.

C<< out >>: type array reference of numbers. Meaning: the list (array reference) that receives the values. Limits: The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

Result: Nothing: the function returns C<< undef >>. On success, C<< $out->[$k] >> holds the value for order C<< k >>. On failure, C<< out >> stays unchanged.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< out >> is empty. Give an array with at least one entry.

Case: C<< OrderTooLarge >>: C<< out >> has more than 1,048,577 entries (the order is above 1,048,576). Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< lambda >> is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(gegenbauer_c_all);

    my @out = (0) x 4;
    gegenbauer_c_all(1.5, 0.5, \@out);
    printf "%s = %s\n", 'out', join q{ }, map { sprintf '%.6f', $_ } @out;

Output:

    out = 1.000000 1.500000 0.375000 -1.562500

=head2 gegenbauer_c_all_f32

The single precision twin of C<< gegenbauer_c_all >>. It takes the same arguments and has the limits of single precision.

=head2 jacobi_p

In plain words: Tells you the value of the Jacobi polynomial of order C<< n >> at the point C<< x >>. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

Call: C<< jacobi_p($n, $alpha, $beta, $x) >>. It returns the number. Single precision: C<< jacobi_p_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< n >>: type integer. Meaning: the order of the polynomial. Limits: It must be 0 or more and at most 1,048,576.

C<< alpha >>: type number. Meaning: the first shape parameter. Limits: It must be finite and greater than -1.

C<< beta >>: type number. Meaning: the second shape parameter. Limits: It must be finite and greater than -1.

C<< x >>: type number. Meaning: the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take C<< x >> from -1 to 1 for this family.

Result: A number (a Perl number, double precision). It has no unit.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< OrderTooLarge >>: C<< n >> is above 1,048,576. Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< alpha >> is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.

Case: C<< InvalidInput >>: C<< beta >> is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(jacobi_p);

    my $r = jacobi_p(3, 1, 2, 0.5);
    printf "jacobi_p = %.6f\n", $r;

Output:

    jacobi_p = -0.812500

=head2 jacobi_p_f32

The single precision twin of C<< jacobi_p >>. It takes the same arguments and has the limits of single precision.

=head2 jacobi_p_with_derivative

In plain words: Tells you the value of the Jacobi polynomial and its slope at the point C<< x >>. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

Call: C<< jacobi_p_with_derivative($n, $alpha, $beta, $x) >>. It returns a hash reference. Single precision: C<< jacobi_p_with_derivative_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< n >>: type integer. Meaning: the order of the polynomial. Limits: It must be 0 or more and at most 1,048,576.

C<< alpha >>: type number. Meaning: the first shape parameter. Limits: It must be finite and greater than -1.

C<< beta >>: type number. Meaning: the second shape parameter. Limits: It must be finite and greater than -1.

C<< x >>: type number. Meaning: the point where you want the value. Limits: It must be finite (not NaN and not infinite). Most uses take C<< x >> from -1 to 1 for this family.

Result: A hash reference with two numbers: C<< value >> (the polynomial) and C<< derivative >> (its slope at C<< x >>).

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< OrderTooLarge >>: C<< n >> is above 1,048,576. Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< alpha >> is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.

Case: C<< InvalidInput >>: C<< beta >> is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(jacobi_p_with_derivative);

    my $r = jacobi_p_with_derivative(3, 1, 2, 0.5);
    printf "value = %.6f, derivative = %.6f\n", $r->{value}, $r->{derivative};

Output:

    value = -0.812500, derivative = 0.875000

=head2 jacobi_p_with_derivative_f32

The single precision twin of C<< jacobi_p_with_derivative >>. It takes the same arguments and has the limits of single precision.

=head2 jacobi_p_all

In plain words: Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point C<< x >>. Use it when you need many orders at one point.

Call: C<< jacobi_p_all($alpha, $beta, $x, $out) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< jacobi_p_all_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< x >>: type number. Meaning: the point where you want the values. Limits: It must be finite (not NaN and not infinite).

C<< alpha >>: type number. Meaning: the first shape parameter. Limits: It must be finite and greater than -1.

C<< beta >>: type number. Meaning: the second shape parameter. Limits: It must be finite and greater than -1.

C<< out >>: type array reference of numbers. Meaning: the list (array reference) that receives the values. Limits: The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

Result: Nothing: the function returns C<< undef >>. On success, C<< $out->[$k] >> holds the value for order C<< k >>. On failure, C<< out >> stays unchanged.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< out >> is empty. Give an array with at least one entry.

Case: C<< OrderTooLarge >>: C<< out >> has more than 1,048,577 entries (the order is above 1,048,576). Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: C<< alpha >> is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.

Case: C<< InvalidInput >>: C<< beta >> is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(jacobi_p_all);

    my @out = (0) x 4;
    jacobi_p_all(1, 2, 0.5, \@out);
    printf "%s = %s\n", 'out', join q{ }, map { sprintf '%.6f', $_ } @out;

Output:

    out = 1.000000 0.750000 -0.187500 -0.812500

=head2 jacobi_p_all_f32

The single precision twin of C<< jacobi_p_all >>. It takes the same arguments and has the limits of single precision.

=head2 recurrence_coefficients

In plain words: Tells you the two numbers that link order C<< k >> of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

Call: C<< recurrence_coefficients($family, $k) >>. It returns a hash reference. Single precision: C<< recurrence_coefficients_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< family >>: type string, or array reference. Meaning: the family: a name (C<< legendre >>, C<< chebyshev_t >>, C<< chebyshev_u >>, C<< hermite_h >>, C<< hermite_he >>, C<< laguerre >>, C<< gegenbauer >>, C<< jacobi >>) or an array reference such as C<< ['jacobi', 1, 2] >> Limits: Laguerre and Jacobi need C<< alpha >>, and Jacobi needs C<< beta >>, each finite and greater than -1. Gegenbauer needs C<< lambda >>, finite, greater than -1/2 and not 0. An unknown name gives C<< UnknownFamily >>.

C<< k >>: type integer. Meaning: the step. Limits: It must be 0 or more and at most 1,048,576.

Result: A hash reference with two numbers: C<< alpha >> and C<< beta >>. They are the pair for step C<< k >>, in the monic form.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< OrderTooLarge >>: C<< k >> is above 1,048,576. Use a smaller order or a shorter array.

Case: C<< InvalidInput >>: A shape parameter of C<< family >> is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(recurrence_coefficients);

    my $r = recurrence_coefficients(['jacobi', 1, 2], 2);
    printf "alpha = %.6f, beta = %.6f\n", $r->{alpha}, $r->{beta};

Output:

    alpha = 0.047619, beta = 0.204082

=head2 recurrence_coefficients_f32

The single precision twin of C<< recurrence_coefficients >>. It takes the same arguments and has the limits of single precision.

=head2 recurrence_coefficients_u

In plain words: Gives the recurrence coefficients alpha and beta of a family when the family parameters are uncertain.

Call: C<< recurrence_coefficients_u($family, $k) >>. The family is a name or an array reference such as C<< ['jacobi', {value => 1, std_dev => 0.01}, 2] >>; each parameter is a number or a hash reference with C<< value >> and C<< std_dev >>. It returns a hash reference with C<< alpha >> and C<< beta >>, each with C<< value >>, C<< std_dev >> and C<< gradient >> (the partial derivatives for the parameters a and b). Single precision: C<< recurrence_coefficients_u_f32 >>.

=head2 recurrence_coefficients_u_f32

The single precision twin of C<< recurrence_coefficients_u >>.

=head2 recurrence_coefficients_propagate

In plain words: Same as C<< recurrence_coefficients_u >>, with arrays and an optional correlation matrix.

Call: C<< recurrence_coefficients_propagate($family, $k, \@values, \@std_devs, \@corr) >>. The family is a name. C<< @values >> and C<< @std_devs >> hold the parameters a and b. C<< @corr >> is a 2 by 2 array reference, or undef for independent inputs. It returns the same hash reference as C<< recurrence_coefficients_u >>. Single precision: C<< recurrence_coefficients_propagate_f32 >>.

=head2 recurrence_coefficients_propagate_f32

The single precision twin of C<< recurrence_coefficients_propagate >>.

=head2 recurrence_table

In plain words: Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed C<< gauss_from_recurrence >>.

Call: C<< recurrence_table($family, $alpha, $beta) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< recurrence_table_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< family >>: type string, or array reference. Meaning: the family: a name (C<< legendre >>, C<< chebyshev_t >>, C<< chebyshev_u >>, C<< hermite_h >>, C<< hermite_he >>, C<< laguerre >>, C<< gegenbauer >>, C<< jacobi >>) or an array reference such as C<< ['jacobi', 1, 2] >> Limits: Laguerre and Jacobi need C<< alpha >>, and Jacobi needs C<< beta >>, each finite and greater than -1. Gegenbauer needs C<< lambda >>, finite, greater than -1/2 and not 0. An unknown name gives C<< UnknownFamily >>.

C<< alpha >>: type array reference of numbers. Meaning: the list that receives the first number of each pair. Limits: It must have 1 or more entries, and at most 1,048,577.

C<< beta >>: type array reference of numbers. Meaning: the list that receives the second number of each pair. Limits: It must have the same length as C<< alpha >>.

Result: Nothing: the function returns C<< undef >>. On success, C<< $alpha->[$k] >> and C<< $beta->[$k] >> hold the pair for step C<< k >>.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< alpha >> is empty. Give an array with at least one entry.

Case: C<< InvalidInput >>: C<< alpha >> has more than 1,048,577 entries. Give finite numbers inside the limits of the inputs.

Case: C<< LengthMismatch >>: C<< beta >> and C<< alpha >> have different lengths. Make the arrays the same length.

Case: C<< InvalidInput >>: A shape parameter of C<< family >> is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(recurrence_table);

    my @alpha = (0) x 3;
    my @beta = (0) x 3;
    recurrence_table('legendre', \@alpha, \@beta);
    printf "%s = %s\n", 'alpha', join q{ }, map { sprintf '%.6f', $_ } @alpha;
    printf "%s = %s\n", 'beta', join q{ }, map { sprintf '%.6f', $_ } @beta;

Output:

    alpha = 0.000000 0.000000 0.000000
    beta = 2.000000 0.333333 0.266667

=head2 recurrence_table_f32

The single precision twin of C<< recurrence_table >>. It takes the same arguments and has the limits of single precision.

=head2 gauss_legendre

In plain words: Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

Call: C<< gauss_legendre($nodes, $weights) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< gauss_legendre_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< nodes >>: type array reference of numbers. Meaning: the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.

C<< weights >>: type array reference of numbers. Meaning: the list that receives the weights. Limits: It must have the same length as C<< nodes >>.

Result: Nothing: the function returns C<< undef >>. On success, C<< nodes >> and C<< weights >> hold the rule.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< nodes >> is empty. Give an array with at least one entry.

Case: C<< InvalidInput >>: C<< nodes >> has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.

Case: C<< LengthMismatch >>: C<< weights >> has a different length than C<< nodes >>. Make the arrays the same length.

Case: C<< NoConvergence >>: The method does not converge. Use other input. The method did not finish in its limit of steps.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(gauss_legendre);

    my @nodes = (0) x 3;
    my @weights = (0) x 3;
    gauss_legendre(\@nodes, \@weights);
    printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
    printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;

Output:

    nodes = -0.774597 0.000000 0.774597
    weights = 0.555556 0.888889 0.555556

=head2 gauss_legendre_f32

The single precision twin of C<< gauss_legendre >>. It takes the same arguments and has the limits of single precision.

=head2 gauss_chebyshev_t

In plain words: Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

Call: C<< gauss_chebyshev_t($nodes, $weights) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< gauss_chebyshev_t_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< nodes >>: type array reference of numbers. Meaning: the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.

C<< weights >>: type array reference of numbers. Meaning: the list that receives the weights. Limits: It must have the same length as C<< nodes >>.

Result: Nothing: the function returns C<< undef >>. On success, C<< nodes >> and C<< weights >> hold the rule.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< nodes >> is empty. Give an array with at least one entry.

Case: C<< InvalidInput >>: C<< nodes >> has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.

Case: C<< LengthMismatch >>: C<< weights >> has a different length than C<< nodes >>. Make the arrays the same length.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(gauss_chebyshev_t);

    my @nodes = (0) x 4;
    my @weights = (0) x 4;
    gauss_chebyshev_t(\@nodes, \@weights);
    printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
    printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;

Output:

    nodes = -0.923880 -0.382683 0.382683 0.923880
    weights = 0.785398 0.785398 0.785398 0.785398

=head2 gauss_chebyshev_t_f32

The single precision twin of C<< gauss_chebyshev_t >>. It takes the same arguments and has the limits of single precision.

=head2 gauss_chebyshev_u

In plain words: Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

Call: C<< gauss_chebyshev_u($nodes, $weights) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< gauss_chebyshev_u_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< nodes >>: type array reference of numbers. Meaning: the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.

C<< weights >>: type array reference of numbers. Meaning: the list that receives the weights. Limits: It must have the same length as C<< nodes >>.

Result: Nothing: the function returns C<< undef >>. On success, C<< nodes >> and C<< weights >> hold the rule.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< nodes >> is empty. Give an array with at least one entry.

Case: C<< InvalidInput >>: C<< nodes >> has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.

Case: C<< LengthMismatch >>: C<< weights >> has a different length than C<< nodes >>. Make the arrays the same length.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(gauss_chebyshev_u);

    my @nodes = (0) x 4;
    my @weights = (0) x 4;
    gauss_chebyshev_u(\@nodes, \@weights);
    printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
    printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;

Output:

    nodes = -0.809017 -0.309017 0.309017 0.809017
    weights = 0.217079 0.568319 0.568319 0.217079

=head2 gauss_chebyshev_u_f32

The single precision twin of C<< gauss_chebyshev_u >>. It takes the same arguments and has the limits of single precision.

=head2 gauss_lobatto_legendre

In plain words: Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

Call: C<< gauss_lobatto_legendre($nodes, $weights) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< gauss_lobatto_legendre_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< nodes >>: type array reference of numbers. Meaning: the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. It needs at least 2 nodes.

C<< weights >>: type array reference of numbers. Meaning: the list that receives the weights. Limits: It must have the same length as C<< nodes >>.

Result: Nothing: the function returns C<< undef >>. On success, C<< nodes >> and C<< weights >> hold the rule.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< nodes >> is empty. Give an array with at least one entry.

Case: C<< InvalidInput >>: C<< nodes >> has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.

Case: C<< LengthMismatch >>: C<< weights >> has a different length than C<< nodes >>. Make the arrays the same length.

Case: C<< InvalidInput >>: C<< nodes >> has exactly 1 entry. Give finite numbers inside the limits of the inputs.

Case: C<< NoConvergence >>: The Newton steps do not converge in 64 steps. Then the outputs may be partly written. Use other input. The method did not finish in its limit of steps.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(gauss_lobatto_legendre);

    my @nodes = (0) x 4;
    my @weights = (0) x 4;
    gauss_lobatto_legendre(\@nodes, \@weights);
    printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
    printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;

Output:

    nodes = -1.000000 -0.447214 0.447214 1.000000
    weights = 0.166667 0.833333 0.833333 0.166667

=head2 gauss_lobatto_legendre_f32

The single precision twin of C<< gauss_lobatto_legendre >>. It takes the same arguments and has the limits of single precision.

=head2 gauss_radau_legendre

In plain words: Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

Call: C<< gauss_radau_legendre($nodes, $weights) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< gauss_radau_legendre_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< nodes >>: type array reference of numbers. Meaning: the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. One node is allowed.

C<< weights >>: type array reference of numbers. Meaning: the list that receives the weights. Limits: It must have the same length as C<< nodes >>.

Result: Nothing: the function returns C<< undef >>. On success, C<< nodes >> and C<< weights >> hold the rule.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< nodes >> is empty. Give an array with at least one entry.

Case: C<< InvalidInput >>: C<< nodes >> has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.

Case: C<< LengthMismatch >>: C<< weights >> has a different length than C<< nodes >>. Make the arrays the same length.

Case: C<< NoConvergence >>: The Newton steps do not converge in 64 steps. Then the outputs may be partly written. Use other input. The method did not finish in its limit of steps.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(gauss_radau_legendre);

    my @nodes = (0) x 4;
    my @weights = (0) x 4;
    gauss_radau_legendre(\@nodes, \@weights);
    printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
    printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;

Output:

    nodes = -1.000000 -0.575319 0.181066 0.822824
    weights = 0.125000 0.657689 0.776387 0.440924

=head2 gauss_radau_legendre_f32

The single precision twin of C<< gauss_radau_legendre >>. It takes the same arguments and has the limits of single precision.

=head2 gauss_hermite

In plain words: Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

Call: C<< gauss_hermite($nodes, $weights, $work) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< gauss_hermite_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< nodes >>: type array reference of numbers. Meaning: the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.

C<< weights >>: type array reference of numbers. Meaning: the list that receives the weights. Limits: It must have the same length as C<< nodes >>.

C<< work >>: type array reference of numbers. Meaning: scratch space that the function overwrites. Limits: It must have the same length as C<< nodes >>.

Result: Nothing: the function returns C<< undef >>. On success, C<< nodes >> and C<< weights >> hold the rule.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< nodes >> is empty. Give an array with at least one entry.

Case: C<< InvalidInput >>: C<< nodes >> has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.

Case: C<< LengthMismatch >>: C<< weights >> or C<< work >> has a different length than C<< nodes >>. Make the arrays the same length.

Case: C<< NoConvergence >>: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Use other input. The method did not finish in its limit of steps.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(gauss_hermite);

    my @nodes = (0) x 4;
    my @weights = (0) x 4;
    my @work = (0) x 4;
    gauss_hermite(\@nodes, \@weights, \@work);
    printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
    printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;

Output:

    nodes = -1.650680 -0.524648 0.524648 1.650680
    weights = 0.081313 0.804914 0.804914 0.081313

=head2 gauss_hermite_f32

The single precision twin of C<< gauss_hermite >>. It takes the same arguments and has the limits of single precision.

=head2 gauss_hermite_e

In plain words: Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

Call: C<< gauss_hermite_e($nodes, $weights, $work) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< gauss_hermite_e_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< nodes >>: type array reference of numbers. Meaning: the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.

C<< weights >>: type array reference of numbers. Meaning: the list that receives the weights. Limits: It must have the same length as C<< nodes >>.

C<< work >>: type array reference of numbers. Meaning: scratch space that the function overwrites. Limits: It must have the same length as C<< nodes >>.

Result: Nothing: the function returns C<< undef >>. On success, C<< nodes >> and C<< weights >> hold the rule.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< nodes >> is empty. Give an array with at least one entry.

Case: C<< InvalidInput >>: C<< nodes >> has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.

Case: C<< LengthMismatch >>: C<< weights >> or C<< work >> has a different length than C<< nodes >>. Make the arrays the same length.

Case: C<< NoConvergence >>: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Use other input. The method did not finish in its limit of steps.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(gauss_hermite_e);

    my @nodes = (0) x 4;
    my @weights = (0) x 4;
    my @work = (0) x 4;
    gauss_hermite_e(\@nodes, \@weights, \@work);
    printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
    printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;

Output:

    nodes = -2.334414 -0.741964 0.741964 2.334414
    weights = 0.114994 1.138320 1.138320 0.114994

=head2 gauss_hermite_e_f32

The single precision twin of C<< gauss_hermite_e >>. It takes the same arguments and has the limits of single precision.

=head2 gauss_laguerre

In plain words: Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

Call: C<< gauss_laguerre($nodes, $weights, $work) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< gauss_laguerre_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< nodes >>: type array reference of numbers. Meaning: the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.

C<< weights >>: type array reference of numbers. Meaning: the list that receives the weights. Limits: It must have the same length as C<< nodes >>.

C<< work >>: type array reference of numbers. Meaning: scratch space that the function overwrites. Limits: It must have the same length as C<< nodes >>.

Result: Nothing: the function returns C<< undef >>. On success, C<< nodes >> and C<< weights >> hold the rule.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< nodes >> is empty. Give an array with at least one entry.

Case: C<< InvalidInput >>: C<< nodes >> has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.

Case: C<< LengthMismatch >>: C<< weights >> or C<< work >> has a different length than C<< nodes >>. Make the arrays the same length.

Case: C<< NoConvergence >>: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Use other input. The method did not finish in its limit of steps.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(gauss_laguerre);

    my @nodes = (0) x 4;
    my @weights = (0) x 4;
    my @work = (0) x 4;
    gauss_laguerre(\@nodes, \@weights, \@work);
    printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
    printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;

Output:

    nodes = 0.322548 1.745761 4.536620 9.395071
    weights = 0.603154 0.357419 0.038888 0.000539

=head2 gauss_laguerre_f32

The single precision twin of C<< gauss_laguerre >>. It takes the same arguments and has the limits of single precision.

=head2 gauss_gen_laguerre

In plain words: Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with C<< alpha >>. Use it when your integral has this kind of weight in it.

Call: C<< gauss_gen_laguerre($alpha, $nodes, $weights, $work) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< gauss_gen_laguerre_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< alpha >>: type number. Meaning: the shape parameter. Limits: It must be finite and greater than -1.

C<< nodes >>: type array reference of numbers. Meaning: the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.

C<< weights >>: type array reference of numbers. Meaning: the list that receives the weights. Limits: It must have the same length as C<< nodes >>.

C<< work >>: type array reference of numbers. Meaning: scratch space that the function overwrites. Limits: It must have the same length as C<< nodes >>.

Result: Nothing: the function returns C<< undef >>. On success, C<< nodes >> and C<< weights >> hold the rule.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< nodes >> is empty. Give an array with at least one entry.

Case: C<< InvalidInput >>: C<< nodes >> has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.

Case: C<< LengthMismatch >>: C<< weights >> or C<< work >> has a different length than C<< nodes >>. Make the arrays the same length.

Case: C<< InvalidInput >>: C<< alpha >> is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.

Case: C<< NoConvergence >>: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Use other input. The method did not finish in its limit of steps.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(gauss_gen_laguerre);

    my @nodes = (0) x 4;
    my @weights = (0) x 4;
    my @work = (0) x 4;
    gauss_gen_laguerre(0.5, \@nodes, \@weights, \@work);
    printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
    printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;

Output:

    nodes = 0.523526 2.156649 5.137388 10.182438
    weights = 0.453009 0.381617 0.050795 0.000807

=head2 gauss_gen_laguerre_f32

The single precision twin of C<< gauss_gen_laguerre >>. It takes the same arguments and has the limits of single precision.

=head2 gauss_gegenbauer

In plain words: Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with C<< lambda >>. Use it when your integral has this kind of weight in it.

Call: C<< gauss_gegenbauer($lambda, $nodes, $weights, $work) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< gauss_gegenbauer_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< lambda >>: type number. Meaning: the shape parameter. Limits: It must be finite, greater than -1/2 and not 0.

C<< nodes >>: type array reference of numbers. Meaning: the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.

C<< weights >>: type array reference of numbers. Meaning: the list that receives the weights. Limits: It must have the same length as C<< nodes >>.

C<< work >>: type array reference of numbers. Meaning: scratch space that the function overwrites. Limits: It must have the same length as C<< nodes >>.

Result: Nothing: the function returns C<< undef >>. On success, C<< nodes >> and C<< weights >> hold the rule.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< nodes >> is empty. Give an array with at least one entry.

Case: C<< InvalidInput >>: C<< nodes >> has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.

Case: C<< LengthMismatch >>: C<< weights >> or C<< work >> has a different length than C<< nodes >>. Make the arrays the same length.

Case: C<< InvalidInput >>: C<< lambda >> is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.

Case: C<< NoConvergence >>: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Use other input. The method did not finish in its limit of steps.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(gauss_gegenbauer);

    my @nodes = (0) x 4;
    my @weights = (0) x 4;
    my @work = (0) x 4;
    gauss_gegenbauer(1.5, \@nodes, \@weights, \@work);
    printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
    printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;

Output:

    nodes = -0.765055 -0.285232 0.285232 0.765055
    weights = 0.156950 0.509717 0.509717 0.156950

=head2 gauss_gegenbauer_f32

The single precision twin of C<< gauss_gegenbauer >>. It takes the same arguments and has the limits of single precision.

=head2 gauss_jacobi

In plain words: Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with C<< alpha >> and C<< beta >>. Use it when your integral has this kind of weight in it.

Call: C<< gauss_jacobi($alpha, $beta, $nodes, $weights, $work) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< gauss_jacobi_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< alpha >>: type number. Meaning: the first shape parameter. Limits: It must be finite and greater than -1.

C<< beta >>: type number. Meaning: the second shape parameter. Limits: It must be finite and greater than -1.

C<< nodes >>: type array reference of numbers. Meaning: the list that receives the nodes. Limits: The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.

C<< weights >>: type array reference of numbers. Meaning: the list that receives the weights. Limits: It must have the same length as C<< nodes >>.

C<< work >>: type array reference of numbers. Meaning: scratch space that the function overwrites. Limits: It must have the same length as C<< nodes >>.

Result: Nothing: the function returns C<< undef >>. On success, C<< nodes >> and C<< weights >> hold the rule.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< nodes >> is empty. Give an array with at least one entry.

Case: C<< InvalidInput >>: C<< nodes >> has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.

Case: C<< LengthMismatch >>: C<< weights >> or C<< work >> has a different length than C<< nodes >>. Make the arrays the same length.

Case: C<< InvalidInput >>: C<< alpha >> or C<< beta >> is NaN, infinite or outside its allowed range. Give finite numbers inside the limits of the inputs.

Case: C<< NoConvergence >>: The method does not converge, or a node or weight cannot be stored as a number of the chosen type. Use other input. The method did not finish in its limit of steps.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(gauss_jacobi);

    my @nodes = (0) x 4;
    my @weights = (0) x 4;
    my @work = (0) x 4;
    gauss_jacobi(1, 2, \@nodes, \@weights, \@work);
    printf "%s = %s\n", 'nodes', join q{ }, map { sprintf '%.6f', $_ } @nodes;
    printf "%s = %s\n", 'weights', join q{ }, map { sprintf '%.6f', $_ } @weights;

Output:

    nodes = -0.650779 -0.156370 0.373489 0.797296
    weights = 0.086663 0.441233 0.590153 0.215284

=head2 gauss_jacobi_f32

The single precision twin of C<< gauss_jacobi >>. It takes the same arguments and has the limits of single precision.

=head2 gauss_from_recurrence

In plain words: Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

Call: C<< gauss_from_recurrence($alpha, $beta, $nodes, $weights, $work) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< gauss_from_recurrence_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< alpha >>: type array reference of numbers. Meaning: the first number of each recurrence pair. Limits: Each entry must be finite.

C<< beta >>: type array reference of numbers. Meaning: the second number of each recurrence pair. Limits: Each entry must be finite and greater than 0. Give the monic form, not the orthonormal form.

C<< nodes >>: type array reference of numbers. Meaning: lists that the caller makes. Limits: All five lists must have the same length, from 1 to 1,048,576. The nodes come out sorted.

C<< weights >>: type array reference of numbers. Meaning: lists that the caller makes. Limits: All five lists must have the same length, from 1 to 1,048,576. The nodes come out sorted.

C<< work >>: type array reference of numbers. Meaning: lists that the caller makes. Limits: All five lists must have the same length, from 1 to 1,048,576. The nodes come out sorted.

Result: Nothing: the function returns C<< undef >>. On success, C<< nodes >> and C<< weights >> hold the rule.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< alpha >> (the first list) is empty. Give an array with at least one entry.

Case: C<< OrderTooLarge >>: The length is above 1,048,576. Use a smaller order or a shorter array.

Case: C<< LengthMismatch >>: The five lists have different lengths. Make the arrays the same length.

Case: C<< InvalidInput >>: An entry of C<< alpha >> is NaN or infinite, or an entry of C<< beta >> is NaN, infinite or not above 0. Give finite numbers inside the limits of the inputs.

Case: C<< NoConvergence >>: The method uses more than 30 times the length of QL sweeps, a value overflows, or a node or weight cannot be stored. Use other input. The method did not finish in its limit of steps.

Example: 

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

Output:

    nodes = -0.774597 0.000000 0.774597
    weights = 0.555556 0.888889 0.555556

=head2 gauss_from_recurrence_f32

The single precision twin of C<< gauss_from_recurrence >>. It takes the same arguments and has the limits of single precision.

=head2 chebyshev_series

In plain words: Tells you the value at C<< x >> of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

Call: C<< chebyshev_series($coeffs, $x) >>. It returns the number. Single precision: C<< chebyshev_series_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< coeffs >>: type array reference of numbers. Meaning: the factor of each polynomial; entry C<< k >> goes with order C<< k >>. Limits: It must have 1 or more entries. Each entry must be finite.

C<< x >>: type number. Meaning: the point. Limits: It must be finite. The accuracy limits hold for C<< x >> from -1 to 1.

Result: A number (double precision). It has the unit of the curve.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< coeffs >> is empty. Give an array with at least one entry.

Case: C<< InvalidInput >>: C<< coeffs >> has more than 1,048,577 entries. Give finite numbers inside the limits of the inputs.

Case: C<< InvalidInput >>: An entry of C<< coeffs >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(chebyshev_series);

    my $r = chebyshev_series([1, 2, 3], 0.5);
    printf "chebyshev_series = %.6f\n", $r;

Output:

    chebyshev_series = 0.500000

=head2 chebyshev_series_f32

The single precision twin of C<< chebyshev_series >>. It takes the same arguments and has the limits of single precision.

=head2 legendre_series

In plain words: Tells you the value at C<< x >> of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

Call: C<< legendre_series($coeffs, $x) >>. It returns the number. Single precision: C<< legendre_series_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< coeffs >>: type array reference of numbers. Meaning: the factor of each polynomial; entry C<< k >> goes with order C<< k >>. Limits: It must have 1 or more entries. Each entry must be finite.

C<< x >>: type number. Meaning: the point. Limits: It must be finite. The accuracy limits hold for C<< x >> from -1 to 1.

Result: A number (double precision). It has the unit of the curve.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< coeffs >> is empty. Give an array with at least one entry.

Case: C<< InvalidInput >>: C<< coeffs >> has more than 1,048,577 entries. Give finite numbers inside the limits of the inputs.

Case: C<< InvalidInput >>: An entry of C<< coeffs >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Case: C<< InvalidInput >>: C<< x >> is NaN or infinite. Give finite numbers inside the limits of the inputs.

Example: 

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(legendre_series);

    my $r = legendre_series([1, 2, 3], 0.5);
    printf "legendre_series = %.6f\n", $r;

Output:

    legendre_series = 1.625000

=head2 legendre_series_f32

The single precision twin of C<< legendre_series >>. It takes the same arguments and has the limits of single precision.

=head2 stieltjes

In plain words: Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

Call: C<< stieltjes($nodes, $weights, $alpha, $beta, $work) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< stieltjes_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< nodes >>: type array reference of numbers. Meaning: the points, C<< N >> of them, in the unit of your variable. Limits: Each must be finite. C<< N >> is from 1 to 1,048,576.

C<< weights >>: type array reference of numbers. Meaning: the mass of each point, C<< N >> of them. Limits: Each must be finite and greater than 0.

C<< alpha >>: type array reference of numbers. Meaning: array references that receive the coefficients. Limits: They must have the same length, from 1 up to C<< N >>.

C<< beta >>: type array reference of numbers. Meaning: array references that receive the coefficients. Limits: They must have the same length, from 1 up to C<< N >>.

C<< work >>: type array reference of numbers. Meaning: scratch space of exactly 2 times C<< N >> entries. Limits: -

Result: Nothing: the function returns C<< undef >>. On success, C<< alpha >> and C<< beta >> hold the coefficients. C<< $beta->[0] >> is the total mass.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< nodes >> is empty. Give an array with at least one entry.

Case: C<< InvalidInput >>: C<< nodes >> has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.

Case: C<< LengthMismatch >>: C<< weights >>, C<< alpha >>, C<< beta >> or C<< work >> has a wrong length. Make the arrays the same length.

Case: C<< InvalidInput >>: A node is NaN or infinite, or a weight is NaN, infinite or not above 0. Give finite numbers inside the limits of the inputs.

Case: C<< InvalidInput >>: A residual norm is not above 0 or is not finite. This happens when there are too few different points. Give finite numbers inside the limits of the inputs.

Example: 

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

Output:

    alpha = 1.500000 1.500000
    beta = 4.000000 1.250000

=head2 stieltjes_f32

The single precision twin of C<< stieltjes >>. It takes the same arguments and has the limits of single precision.

=head2 lanczos

In plain words: Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when C<< stieltjes >> loses digits. Use it for larger lists.

Call: C<< lanczos($nodes, $weights, $alpha, $beta, $work) >>. It fills the array references in place and returns C<< undef >>. Single precision: C<< lanczos_f32 >>, with the same arguments and the limits of single precision.

Inputs: 

C<< nodes >>: type array reference of numbers. Meaning: the points, C<< N >> of them, in the unit of your variable. Limits: Each must be finite. C<< N >> is from 1 to 1,048,576.

C<< weights >>: type array reference of numbers. Meaning: the mass of each point, C<< N >> of them. Limits: Each must be finite and greater than 0.

C<< alpha >>: type array reference of numbers. Meaning: array references that receive the coefficients. Limits: They must have the same length, from 1 up to C<< N >>.

C<< beta >>: type array reference of numbers. Meaning: array references that receive the coefficients. Limits: They must have the same length, from 1 up to C<< N >>.

C<< work >>: type array reference of numbers. Meaning: scratch space of exactly 2 times C<< N >> entries. Limits: -

Result: Nothing: the function returns C<< undef >>. On success, C<< alpha >> and C<< beta >> hold the coefficients. C<< $beta->[0] >> is the total mass.

Errors: the function throws an exception object (see Errors). The cases are:

Case: C<< EmptySlice >>: C<< nodes >> is empty. Give an array with at least one entry.

Case: C<< InvalidInput >>: C<< nodes >> has more than 1,048,576 entries. Give finite numbers inside the limits of the inputs.

Case: C<< LengthMismatch >>: C<< weights >>, C<< alpha >>, C<< beta >> or C<< work >> has a wrong length. Make the arrays the same length.

Case: C<< InvalidInput >>: A node is NaN or infinite, or a weight is NaN, infinite or not above 0. Give finite numbers inside the limits of the inputs.

Example: 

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

Output:

    alpha = 1.500000 1.500000
    beta = 4.000000 1.250000

=head2 lanczos_f32

The single precision twin of C<< lanczos >>. It takes the same arguments and has the limits of single precision.

The following family and optical functions use double precision. Phase is 0 for
Condon-Shortley and 1 to omit it. Zernike order is 0 for zero-based OSA or 1 for
one-based Noll; norm is 0 for unit or 1 for orthonormal. Angles are in radians.
The Zernike and spherical harmonic azimuthal index m is signed.

=head2 assoc_legendre_p

    assoc_legendre_p( $l, $m, $x, $phase );

Returns a scalar value.

=head2 assoc_legendre_p_all

    assoc_legendre_p_all( $lmax, $x, $phase, $out );

Fills out in place, at l * (l + 1) / 2 + m; length must be (lmax + 1) * (lmax + 2) / 2.

=head2 assoc_legendre_p_orthonormal

    assoc_legendre_p_orthonormal( $l, $m, $x, $phase );

Returns a scalar value.

=head2 assoc_legendre_p_orthonormal_all

    assoc_legendre_p_orthonormal_all( $lmax, $x, $phase, $out );

Fills out in place, at l * (l + 1) / 2 + m; length must be (lmax + 1) * (lmax + 2) / 2.

=head2 assoc_legendre_p_orthonormal_with_dtheta

    assoc_legendre_p_orthonormal_with_dtheta( $l, $m, $theta, $phase );

Returns { value, dtheta }.

=head2 assoc_legendre_p_schmidt

    assoc_legendre_p_schmidt( $l, $m, $x, $phase );

Returns a scalar value.

=head2 assoc_legendre_p_schmidt_all

    assoc_legendre_p_schmidt_all( $lmax, $x, $phase, $out );

Fills out in place, at l * (l + 1) / 2 + m; length must be (lmax + 1) * (lmax + 2) / 2.

=head2 assoc_legendre_p_schmidt_with_dtheta

    assoc_legendre_p_schmidt_with_dtheta( $l, $m, $theta, $phase );

Returns { value, dtheta }.

=head2 assoc_legendre_p_with_dtheta

    assoc_legendre_p_with_dtheta( $l, $m, $theta, $phase );

Returns { value, dtheta }.

=head2 complex_spherical_harmonic

    complex_spherical_harmonic( $l, $m, $theta, $phi, $phase );

Returns { re, im }; m is signed.

=head2 family_check

    family_check( $family );

Returns undef on valid parameters, or throws an exception.

=head2 family_is_symmetric

    family_is_symmetric( $family );

Returns 1 or 0. Does not check parameters.

=head2 family_support

    family_support( $family );

Returns { lo, hi }, possibly infinite. Does not check parameters.

=head2 max_order

    max_order(  );

Returns the C library maximum polynomial order.

=head2 real_spherical_harmonic

    real_spherical_harmonic( $l, $m, $theta, $phi, $phase );

Returns a scalar value.

=head2 zernike

    zernike( $n, $m, $rho, $theta, $norm );

Returns a scalar value.

=head2 zernike_fit

    zernike_fit( $order, $norm, $xs, $ys, $values, $coeffs, $work );

Fills coeffs in place. xs, ys and values must have equal lengths. Supply work with zernike_fit_work_len(scalar @coeffs) elements.

=head2 zernike_fit_work_len

    zernike_fit_work_len( $ncoeffs );

Returns the required scratch length for ncoeffs.

=head2 zernike_nm_to_noll

    zernike_nm_to_noll( $n, $m );

Returns a scalar value.

=head2 zernike_nm_to_osa

    zernike_nm_to_osa( $n, $m );

Returns a scalar value.

=head2 zernike_noll_to_nm

    zernike_noll_to_nm( $j );

Returns { n, m }, where m is signed.

=head2 zernike_osa_to_nm

    zernike_osa_to_nm( $j );

Returns { n, m }, where m is signed.

=head2 zernike_radial

    zernike_radial( $n, $m, $rho );

Returns a scalar value.

=head2 zernike_radial_with_derivative

    zernike_radial_with_derivative( $n, $m, $rho );

Returns { value, derivative }, with the derivative in rho.

=head2 zernike_rms

    zernike_rms( $coeffs, $order, $norm );

Returns RMS excluding piston.

=head2 zernike_rms_total

    zernike_rms_total( $coeffs, $order, $norm );

Returns RMS including piston.

=head2 zernike_wavefront

    zernike_wavefront( $coeffs, $order, $norm, $rho, $theta );

Returns a scalar value.

=head2 zernike_wavefront_with_gradient

    zernike_wavefront_with_gradient( $coeffs, $order, $norm, $x, $y );

Returns { value, dx, dy } in Cartesian coordinates.

=head2 zernike_with_gradient

    zernike_with_gradient( $n, $m, $x, $y, $norm );

Returns { value, dx, dy } in Cartesian coordinates.

=head1 ERRORS

A failure throws an object.
Its class is a subclass of L<Math::RiceMath::Orthopoly::Error>.
The object turns into its message text when you print it.
The module tests the lengths of the arrays before it calls the C library.

The classes are:

=over 4

=item C<Math::RiceMath::Orthopoly::Error::InvalidInput>

An input is not allowed. For example, it is NaN, or it is outside its range.

=item C<Math::RiceMath::Orthopoly::Error::OrderTooLarge>

An order or a length is above the limit. The limit for an order is 1,048,576.

=item C<Math::RiceMath::Orthopoly::Error::LengthMismatch>

Two arrays must have the same length. They do not.

=item C<Math::RiceMath::Orthopoly::Error::EmptySlice>

An array has no entry.

=item C<Math::RiceMath::Orthopoly::Error::NoConvergence>

The method did not finish in its limit of steps.

=item C<Math::RiceMath::Orthopoly::Error::NullPointer>, C<Panic> and C<UnknownError>

These are faults inside the C library. You should not see them.
An unknown status code uses C<UnknownError> and keeps the original status.

=item C<Math::RiceMath::Orthopoly::Error::UnknownFamily>

The name of a family is not known.

=item C<Math::RiceMath::Orthopoly::Error::LibraryNotFound>

The C library did not load. The message names both places that the module looked in.

=back

Each object has these methods.
A field that does not apply is C<undef>.

=over 4

=item C<status>

The status number of the C library.

=item C<kind>

The status of the C library as a kind.

=item C<kind_name>

The class name without the prefix, for example C<LengthMismatch>.

=item C<field>

The name of the input that has the fault.

=item C<reason>

A short text that says why the input is wrong.

=item C<position>

The position of the fault, when the C library gives one.

=item C<value>

The value that was found.

=item C<limit>

The limit that was broken.

=item C<max>

For C<OrderTooLarge>, the same as C<limit>.

=item C<found>, C<expected>

For C<LengthMismatch>, the length that you gave and the length that the function needs.

=back

To catch an error, use C<eval> and test the class with C<isa>:

    use strict;
    use warnings;
    use Math::RiceMath::Orthopoly qw(gauss_legendre);

    my $ok = eval { gauss_legendre( [ 0, 0, 0 ], [ 0, 0 ] ); 1 };
    if ( !$ok ) {
        my $error = $@;
        print ref $error, "\n";
    }

=head1 NUMBER TYPES AND ACCURACY

The functions take and return Perl numbers.
A Perl number is a double precision number (C<f64>, about 16 digits).

A function with the suffix C<_f32> works in single precision (C<f32>, about 7 digits).
It still takes and returns Perl numbers.
The C library rounds them to single precision.

An order or a length is a whole number from 0 to 1,048,576.
NaN (not a number) and infinity are not allowed as input.

The library was compared with two other sources.
The first is the mpmath package at 60 digits.
The second is the scipy package in double precision, or a second formula where scipy has no routine.
A third check tests properties that the results must have.
The Perl module gives the same bits as the C library, because it calls the library.

Each error in the validation report is scaled.
You cannot compare these numbers with plain absolute errors.
Inside the Hermite zeros, values that overflow have no accuracy promise.
The validation report is at L<https://github.com/ricemath/ricemath-orthopoly/blob/HEAD/docs/validation-report.json>.

=head1 SEE ALSO

L<Math::RiceMath::Orthopoly::Error>, L<Math::RiceMath::Orthopoly::FFI>, L<Math::RiceMath>, L<FFI::Platypus>

L<https://github.com/ricemath/ricemath-orthopoly/blob/HEAD/docs/perl.md>

L<https://ricemath.com/>

=head1 SUPPORT

To ask a question or report a fault, use the issues page at L<https://github.com/ricemath/ricemath-orthopoly/issues>.

The documentation is at L<https://metacpan.org/pod/Math::RiceMath::Orthopoly>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) Kevin J. Rice.

This library is free software.
You can use it under the terms of MIT OR Apache-2.0.

See L<https://justanyone.com>.

=cut
