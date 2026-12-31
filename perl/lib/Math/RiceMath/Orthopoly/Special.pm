package Math::RiceMath::Orthopoly::Special;

use strict;
use warnings;
use Exporter                       qw(import);
use Math::RiceMath::Orthopoly::FFI ();

our @EXPORT_OK = qw(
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

my $ffi         = Math::RiceMath::Orthopoly::FFI::load();
my $error_class = 'Math::RiceMath::Orthopoly::Error';
my %functions;
my %spec = (
    assoc_legendre_p =>
        [ [qw(l:size_t m:size_t x:double phase:sint32)], [qw(value:double)], 1, 'sint32' ],
    assoc_legendre_p_all =>
        [ [qw(lmax:size_t x:double phase:sint32 out:double[])], [qw()], 1, 'sint32' ],
    assoc_legendre_p_orthonormal =>
        [ [qw(l:size_t m:size_t x:double phase:sint32)], [qw(value:double)], 1, 'sint32' ],
    assoc_legendre_p_orthonormal_all =>
        [ [qw(lmax:size_t x:double phase:sint32 out:double[])], [qw()], 1, 'sint32' ],
    assoc_legendre_p_orthonormal_with_dtheta => [
        [qw(l:size_t m:size_t theta:double phase:sint32)],
        [qw(value:double dtheta:double)],
        1, 'sint32'
    ],
    assoc_legendre_p_schmidt =>
        [ [qw(l:size_t m:size_t x:double phase:sint32)], [qw(value:double)], 1, 'sint32' ],
    assoc_legendre_p_schmidt_all =>
        [ [qw(lmax:size_t x:double phase:sint32 out:double[])], [qw()], 1, 'sint32' ],
    assoc_legendre_p_schmidt_with_dtheta => [
        [qw(l:size_t m:size_t theta:double phase:sint32)],
        [qw(value:double dtheta:double)],
        1, 'sint32'
    ],
    assoc_legendre_p_with_dtheta => [
        [qw(l:size_t m:size_t theta:double phase:sint32)],
        [qw(value:double dtheta:double)],
        1, 'sint32'
    ],
    complex_spherical_harmonic => [
        [qw(l:size_t m:ssize_t theta:double phi:double phase:sint32)],
        [qw(re:double im:double)], 1, 'sint32'
    ],
    family_check            => [ [qw(family)], [qw()],                    1, 'sint32' ],
    family_is_symmetric     => [ [qw(family)], [qw(value:sint32)],        0, 'sint32' ],
    family_support          => [ [qw(family)], [qw(lo:double hi:double)], 0, 'sint32' ],
    max_order               => [ [qw()],       [qw()],                    0, 'size_t' ],
    real_spherical_harmonic => [
        [qw(l:size_t m:ssize_t theta:double phi:double phase:sint32)],
        [qw(value:double)], 1, 'sint32'
    ],
    zernike => [
        [qw(n:size_t m:ssize_t rho:double theta:double norm:sint32)],
        [qw(value:double)], 1, 'sint32'
    ],
    zernike_fit => [
        [   qw(order:sint32 norm:sint32 xs:double[] ys:double[] values:double[] coeffs:double[] work:double[])
        ],
        [qw()],
        1, 'sint32'
    ],
    zernike_fit_work_len => [ [qw(ncoeffs:size_t)],     [qw()],                   0, 'size_t' ],
    zernike_nm_to_noll   => [ [qw(n:size_t m:ssize_t)], [qw(j:size_t)],           1, 'sint32' ],
    zernike_nm_to_osa    => [ [qw(n:size_t m:ssize_t)], [qw(j:size_t)],           1, 'sint32' ],
    zernike_noll_to_nm   => [ [qw(j:size_t)],           [qw(n:size_t m:ssize_t)], 1, 'sint32' ],
    zernike_osa_to_nm    => [ [qw(j:size_t)],           [qw(n:size_t m:ssize_t)], 1, 'sint32' ],
    zernike_radial => [ [qw(n:size_t m:ssize_t rho:double)], [qw(value:double)], 1, 'sint32' ],
    zernike_radial_with_derivative =>
        [ [qw(n:size_t m:ssize_t rho:double)], [qw(value:double derivative:double)], 1, 'sint32' ],
    zernike_rms =>
        [ [qw(coeffs:double[] order:sint32 norm:sint32)], [qw(value:double)], 1, 'sint32' ],
    zernike_rms_total =>
        [ [qw(coeffs:double[] order:sint32 norm:sint32)], [qw(value:double)], 1, 'sint32' ],
    zernike_wavefront => [
        [qw(coeffs:double[] order:sint32 norm:sint32 rho:double theta:double)],
        [qw(value:double)], 1, 'sint32'
    ],
    zernike_wavefront_with_gradient => [
        [qw(coeffs:double[] order:sint32 norm:sint32 x:double y:double)],
        [qw(value:double dx:double dy:double)],
        1, 'sint32'
    ],
    zernike_with_gradient => [
        [qw(n:size_t m:ssize_t x:double y:double norm:sint32)],
        [qw(value:double dx:double dy:double)],
        1, 'sint32'
    ],
);

sub _length {
    my ( $name, $array ) = @_;
    $error_class->throw( status => 1, field => $name, reason => 'must be an array reference' )
        if ref $array ne 'ARRAY';
    return scalar @{$array};
}

sub _family {
    my ($family) = @_;
    my ( $name, @params ) = ref $family eq 'ARRAY' ? @{$family} : ($family);
    my %codes = (
        legendre    => 0,
        chebyshev_t => 1,
        chebyshev_u => 2,
        hermite_h   => 3,
        hermite_he  => 4,
        laguerre    => 5,
        gegenbauer  => 6,
        jacobi      => 7,
    );
    return ( $codes{ $name // q{} } // -1, $params[0] // 0, $params[1] // 0 );
}

sub _check {
    my ( $status, $detail ) = @_;
    return if !$status;
    my %data = ( status => $status );
    if ($detail) {
        $data{field}  = ( split /\0/xms, $detail->name )[0]   if $status >= 1 && $status <= 4;
        $data{reason} = ( split /\0/xms, $detail->reason )[0] if $status == 1 || $status == 5;
        @data{qw(value limit)} = ( $detail->value, $detail->limit )
            if $status == 2 || $status == 3;
    }
    $error_class->throw(%data);
    return;
}

sub _inputs {
    my ( $fields, $args ) = @_;
    my ( @types, @values, %length );
    for my $i ( 0 .. $#{$fields} ) {
        my ( $name, $type ) = split /:/xms, $fields->[$i];
        if ( $name eq 'family' ) {
            push @types,  qw(sint32 double double);
            push @values, _family( $args->[$i] );
            next;
        }
        if ( $type eq 'size_t' && $args->[$i] < 0 ) {
            $error_class->throw( status => 1, field => $name, reason => 'must be nonnegative' );
        }
        push @types,  $type;
        push @values, $args->[$i];
        next if $type ne 'double[]';
        $length{$name} = _length( $name, $args->[$i] );
        if ( $name =~ /\A(?:out|coeffs|work|values)\z/xms ) {
            push @types,  'size_t';
            push @values, $length{$name};
        }
    }
    if ( exists $length{xs} ) {
        for my $name (qw(ys values)) {
            $error_class->throw(
                status => 3,
                field  => $name,
                value  => $length{$name},
                limit  => $length{xs}
            ) if $length{$name} != $length{xs};
        }
    }
    return ( \@types, \@values );
}

sub _call {
    my ( $name, @args ) = @_;
    my ( $fields, $outputs, $has_detail, $return ) = @{ $spec{$name} };
    $error_class->throw(
        status => 3,
        field  => 'arguments',
        value  => scalar @args,
        limit  => scalar @{$fields}
    ) if @args != @{$fields};
    my ( $types, $values ) = _inputs( $fields, \@args );
    my %output;
    for my $field ( @{$outputs} ) {
        my ( $key, $type ) = split /:/xms, $field;
        $output{$key} = 0;
        push @{$types},  "$type*";
        push @{$values}, \$output{$key};
    }
    my $detail;
    if ($has_detail) {
        $detail = Math::RiceMath::Orthopoly::FFI::Detail->new();
        push @{$types},  'detail*';
        push @{$values}, $detail;
    }
    $functions{$name} //= $ffi->function( "rm_orthopoly_$name", $types, $return );
    my $result = $functions{$name}->call( @{$values} );
    return $result if $return eq 'size_t';
    _check( $result, $detail );
    return                       if !@{$outputs};
    return ( values %output )[0] if @{$outputs} == 1;
    return \%output;
}

sub assoc_legendre_p                 { my @args = @_; return _call( 'assoc_legendre_p',                 @_ ) }
sub assoc_legendre_p_all             { my @args = @_; return _call( 'assoc_legendre_p_all',             @_ ) }
sub assoc_legendre_p_orthonormal     { my @args = @_; return _call( 'assoc_legendre_p_orthonormal',     @_ ) }
sub assoc_legendre_p_orthonormal_all { my @args = @_; return _call( 'assoc_legendre_p_orthonormal_all', @args ) }

sub assoc_legendre_p_orthonormal_with_dtheta { my @args = @_;
    return _call( 'assoc_legendre_p_orthonormal_with_dtheta', @args );
}
sub assoc_legendre_p_schmidt     { my @args = @_; return _call( 'assoc_legendre_p_schmidt',     @_ ) }
sub assoc_legendre_p_schmidt_all { my @args = @_; return _call( 'assoc_legendre_p_schmidt_all', @args ) }

sub assoc_legendre_p_schmidt_with_dtheta { my @args = @_;
    return _call( 'assoc_legendre_p_schmidt_with_dtheta', @args );
}
sub assoc_legendre_p_with_dtheta    { my @args = @_; return _call( 'assoc_legendre_p_with_dtheta',    @_ ) }
sub complex_spherical_harmonic      { my @args = @_; return _call( 'complex_spherical_harmonic',      @_ ) }
sub family_check                    { my @args = @_; return _call( 'family_check',                    @_ ) }
sub family_is_symmetric             { my @args = @_; return _call( 'family_is_symmetric',             @_ ) }
sub family_support                  { my @args = @_; return _call( 'family_support',                  @_ ) }
sub max_order                       { my @args = @_; return _call( 'max_order',                       @_ ) }
sub real_spherical_harmonic         { my @args = @_; return _call( 'real_spherical_harmonic',         @_ ) }
sub zernike                         { my @args = @_; return _call( 'zernike',                         @_ ) }
sub zernike_fit                     { my @args = @_; return _call( 'zernike_fit',                     @_ ) }
sub zernike_fit_work_len            { my @args = @_; return _call( 'zernike_fit_work_len',            @_ ) }
sub zernike_nm_to_noll              { my @args = @_; return _call( 'zernike_nm_to_noll',              @_ ) }
sub zernike_nm_to_osa               { my @args = @_; return _call( 'zernike_nm_to_osa',               @_ ) }
sub zernike_noll_to_nm              { my @args = @_; return _call( 'zernike_noll_to_nm',              @_ ) }
sub zernike_osa_to_nm               { my @args = @_; return _call( 'zernike_osa_to_nm',               @_ ) }
sub zernike_radial                  { my @args = @_; return _call( 'zernike_radial',                  @_ ) }
sub zernike_radial_with_derivative  { my @args = @_; return _call( 'zernike_radial_with_derivative',  @_ ) }
sub zernike_rms                     { my @args = @_; return _call( 'zernike_rms',                     @_ ) }
sub zernike_rms_total               { my @args = @_; return _call( 'zernike_rms_total',               @_ ) }
sub zernike_wavefront               { my @args = @_; return _call( 'zernike_wavefront',               @_ ) }
sub zernike_wavefront_with_gradient { my @args = @_; return _call( 'zernike_wavefront_with_gradient', @args ) }
sub zernike_with_gradient           { my @args = @_; return _call( 'zernike_with_gradient',           @_ ) }

1;

__END__

=head1 NAME

Math::RiceMath::Orthopoly::Special - internal bindings for family queries and optical polynomials

=head1 DESCRIPTION

Implements the positional public functions documented by Math::RiceMath::Orthopoly.
Array lengths are derived from array references before calling the C ABI.

=head1 LICENSE

MIT OR Apache-2.0

=cut
