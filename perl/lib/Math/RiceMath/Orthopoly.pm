package Math::RiceMath::Orthopoly;

use strict;
use warnings;

use Exporter 'import';

our $VERSION = '0.1.0';
our @EXPORT_OK;
use Math::RiceMath::Orthopoly::FFI ();
my $ffi = Math::RiceMath::Orthopoly::FFI::load();
my @table;
for my $family (qw(chebyshev_t chebyshev_u hermite_h hermite_he gegenbauer_c jacobi_p)) {
    my @params
        = $family eq 'gegenbauer_c' ? ('lambda')
        : $family eq 'jacobi_p'     ? qw(alpha beta)
        :                             ();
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

sub _length {
    my ( $name, $array, $expected ) = @_;
    if ( ref $array ne 'ARRAY' ) {
        Math::RiceMath::Orthopoly::Error->throw(
            status => 1,
            field  => $name,
            reason => 'must be an array reference'
        );
    }
    if ( defined $expected && @{$array} != $expected ) {
        Math::RiceMath::Orthopoly::Error->throw(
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
        Math::RiceMath::Orthopoly::Error->throw(
            status => 3,
            field  => 'arguments',
            value  => scalar @args,
            limit  => scalar @{$names}
        );
    }
    my %args;
    @args{ @{$names} } = @args;
    if ( exists $args{out} ) { push @args, _length( 'out', $args{out} ) }
    if ( exists $args{nodes} ) {
        my $n = _length( 'nodes', $args{nodes} );
        _length( 'weights', $args{weights}, $n );
        if ( $mode eq 'discrete' ) {
            my $m = _length( 'alpha', $args{alpha} );
            _length( 'beta', $args{beta}, $m );
            _length( 'work', $args{work}, 2 * $n );
            splice @args, 2, 0, $n;
            splice @args, 5, 0, $m;
        }
        else {
            if ( exists $args{alpha} ) {
                _length( $_, $args{$_}, $n ) for qw(alpha beta work);
            }
            push @args, $n;
        }
    }
    my ( $value, $derivative ) = ( 0, 0 );
    push @args, \$value      if $mode eq 'scalar' || $mode eq 'pair';
    push @args, \$derivative if $mode eq 'pair';
    my $detail = Math::RiceMath::Orthopoly::FFI::Detail->new();
    my $status = $function->call( @args, $detail );
    if ($status) {
        my %data = ( status => $status );
        $data{field}  = ( split /\0/xms, $detail->name )[0]   if $status >= 1 && $status <= 4;
        $data{reason} = ( split /\0/xms, $detail->reason )[0] if $status == 1 || $status == 5;
        @data{qw(value limit)} = ( $detail->value, $detail->limit )
            if $status == 2 || $status == 3;
        Math::RiceMath::Orthopoly::Error->throw(%data);
    }
    return { value => $value, derivative => $derivative } if $mode eq 'pair';
    return $mode eq 'scalar' ? $value : undef;
}

sub _install {
    for my $row (@table) {
        my ( $name, $cname, $names ) = @{$row};
        for my $suffix ( q{}, '_f32' ) {
            my $real = $suffix ? 'float' : 'double';
            my $mode
                = $name =~ /_with_derivative\z/xms        ? 'pair'
                : $name =~ /_all\z/xms                    ? 'array'
                : $name =~ /\A(?:stieltjes|lanczos)\z/xms ? 'discrete'
                : $name =~ /\Agauss_/xms                  ? 'arrays'
                :                                           'scalar';
            my @types = map {
                $_ eq 'n' ? 'size_t'
                    : /\A(?:nodes|weights|work|out)\z/xms
                    || ( $mode eq 'discrete' || $name eq 'gauss_from_recurrence' ) ? "$real\[\]"
                    : $real
            } @{$names};
            push @types, 'size_t' if $mode eq 'array' || $mode eq 'arrays';
            if ( $mode eq 'discrete' ) {
                splice @types, 2, 0, 'size_t';
                splice @types, 5, 0, 'size_t';
            }
            push @types, "$real*" if $mode eq 'scalar' || $mode eq 'pair';
            push @types, "$real*" if $mode eq 'pair';
            my $function = $ffi->function( "$cname$suffix", [ @types, 'detail*' ], 'sint32' );
            push @EXPORT_OK, "$name$suffix";
            ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install only names from the fixed public function table.
            no strict 'refs';
            *{"$name$suffix"} = sub { return _call( $function, $names, $mode, @_ ) };
        }
    }

    return;
}
_install();
1;

__END__

=head1 NAME

Math::RiceMath::Orthopoly - orthogonal polynomials over the ricemath-orthopoly C library

=head1 SYNOPSIS

    use Math::RiceMath::Orthopoly ();
    print "version $Math::RiceMath::Orthopoly::VERSION\n";

=head1 DESCRIPTION

This module binds the C library of the ricemath-orthopoly crate with
L<FFI::Platypus>. Functions accept positional arguments with the Rust names.
Array arguments are array references, filled in place; scratch arrays must be
preallocated. Array routines return undef. Derivative routines return a hash
with C<value> and C<derivative>. Each function has an C<_f32> twin.

=head1 FUNCTIONS

The signatures below also have the listed single precision variants.

    chebyshev_t(n, x); chebyshev_t_f32
    chebyshev_t_with_derivative(n, x); chebyshev_t_with_derivative_f32
    chebyshev_t_all(x, out); chebyshev_t_all_f32
    chebyshev_u(n, x); chebyshev_u_f32
    chebyshev_u_with_derivative(n, x); chebyshev_u_with_derivative_f32
    chebyshev_u_all(x, out); chebyshev_u_all_f32
    hermite_h(n, x); hermite_h_f32
    hermite_h_with_derivative(n, x); hermite_h_with_derivative_f32
    hermite_h_all(x, out); hermite_h_all_f32
    hermite_he(n, x); hermite_he_f32
    hermite_he_with_derivative(n, x); hermite_he_with_derivative_f32
    hermite_he_all(x, out); hermite_he_all_f32
    gegenbauer_c(n, lambda, x); gegenbauer_c_f32
    gegenbauer_c_with_derivative(n, lambda, x); gegenbauer_c_with_derivative_f32
    gegenbauer_c_all(lambda, x, out); gegenbauer_c_all_f32
    jacobi_p(n, alpha, beta, x); jacobi_p_f32
    jacobi_p_with_derivative(n, alpha, beta, x); jacobi_p_with_derivative_f32
    jacobi_p_all(alpha, beta, x, out); jacobi_p_all_f32
    gauss_chebyshev_t(nodes, weights); gauss_chebyshev_t_f32
    gauss_chebyshev_u(nodes, weights); gauss_chebyshev_u_f32
    gauss_from_recurrence(alpha, beta, nodes, weights, work); gauss_from_recurrence_f32
    stieltjes(nodes, weights, alpha, beta, work); stieltjes_f32
    lanczos(nodes, weights, alpha, beta, work); lanczos_f32

=head1 ERRORS

Failures throw subclasses of L<Math::RiceMath::Orthopoly::Error>, with the C
status and populated detail fields. Invalid array lengths are rejected before
entering C. Each call owns a separate detail record. LibraryNotFound reports
the override and default paths. Set RICEMATH_ORTHOPOLY_LIB before loading.

=head1 LICENSE

MIT OR Apache-2.0

=cut
