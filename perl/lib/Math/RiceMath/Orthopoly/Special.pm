package Math::RiceMath::Orthopoly::Special;
use strict;
use warnings;
use Exporter 'import';
use Math::RiceMath::Orthopoly::FFI   ();
use Math::RiceMath::Orthopoly::Error ();

our $VERSION = 'v0.1.2';
our @EXPORT_OK;
our %EXPORT_TAGS = ( all => \@EXPORT_OK );
my $error_class = 'Math::RiceMath::Orthopoly::Error';
my $ffi         = Math::RiceMath::Orthopoly::FFI::load();

# Input tokens: n size_t, z ptrdiff_t, i int32, r real, c array reference of reals.
# Output tokens: r real, n size_t, z ptrdiff_t.
my %shape;
for my $norm ( q{}, '_orthonormal', '_schmidt' ) {
    $shape{"assoc_legendre_p$norm"}             = [ 'nnri', 'r' ];
    $shape{"assoc_legendre_p${norm}_with_dtheta"} = [ 'nnri', 'rr' ];
}
%shape = (
    %shape,
    complex_spherical_harmonic      => [ 'nzrri',  'rr' ],
    real_spherical_harmonic         => [ 'nzrri',  'r' ],
    zernike_radial                  => [ 'nzr',    'r' ],
    zernike_radial_with_derivative  => [ 'nzr',    'rr' ],
    zernike                         => [ 'nzrri',  'r' ],
    zernike_with_gradient           => [ 'nzrri',  'rrr' ],
    zernike_wavefront               => [ 'ciirr',  'r' ],
    zernike_wavefront_with_gradient => [ 'ciirr',  'rrr' ],
    zernike_rms                     => [ 'cii',    'r' ],
    zernike_rms_total               => [ 'cii',    'r' ],
);
my %index_shape = (
    zernike_osa_to_nm  => [ 'n',  'nz' ],
    zernike_noll_to_nm => [ 'n',  'nz' ],
    zernike_nm_to_osa  => [ 'nz', 'n' ],
    zernike_nm_to_noll => [ 'nz', 'n' ],
);

sub _fail {
    my ( $detail, $status ) = @_;
    my %data = ( status => $status );
    $data{field}  = ( split /\0/xms, $detail->name )[0]   if $status >= 1 && $status <= 4;
    $data{reason} = ( split /\0/xms, $detail->reason )[0] if $status == 1 || $status == 5;
    @data{qw(value limit)} = ( $detail->value, $detail->limit )
        if $status == 2 || $status == 3;
    return $error_class->throw(%data);
}

sub _array {
    my ( $name, $value ) = @_;
    if ( ref $value ne 'ARRAY' ) {
        $error_class->throw( status => 1, field => $name, reason => 'must be an array reference' );
    }
    return [ @{$value} ];
}

my %ctype = ( n => 'size_t', z => 'ssize_t', i => 'sint32' );

sub _install_shape {
    my ( $name, $suffix, $real, $ins, $outs ) = @_;
    my @in = split //xms, $ins;
    my @types;
    for my $token (@in) {
        push @types, $token eq 'c' ? ( "$real\[\]", 'size_t' ) : ( $ctype{$token} // $real );
    }
    push @types, map { ( $ctype{$_} // $real ) . q{*} } split //xms, $outs;
    my $function = $ffi->function( "rm_orthopoly_$name$suffix", [ @types, 'detail*' ], 'sint32' );
    my @out_tokens = split //xms, $outs;
    my $public     = "$name$suffix";
    my $code       = sub {
        my @args = @_;
        if ( @args != @in ) {
            $error_class->throw(
                status => 3,
                field  => 'arguments',
                value  => scalar @args,
                limit  => scalar @in
            );
        }
        my @values;
        for my $k ( 0 .. $#in ) {
            if ( $in[$k] eq 'c' ) {
                my $array = _array( 'coeffs', $args[$k] );
                push @values, $array, scalar @{$array};
            }
            else { push @values, $args[$k] }
        }
        my @out = (0) x @out_tokens;
        my $detail = Math::RiceMath::Orthopoly::FFI::Detail->new();
        my $status = $function->call( @values, ( map { \$_ } @out ), $detail );
        _fail( $detail, $status ) if $status;
        return @out == 1 ? $out[0] : [@out];
    };
    return ( $public, $code );
}

sub _install_table {
    my ( $norm, $suffix, $real ) = @_;
    my $name     = "assoc_legendre_p${norm}_all$suffix";
    my $function = $ffi->function( "rm_orthopoly_$name",
        [ 'size_t', $real, 'sint32', "$real\[\]", 'size_t', 'detail*' ], 'sint32' );
    return (
        $name,
        sub {
            my ( $lmax, $x, $phase ) = @_;
            if ( @_ != 3 ) {
                $error_class->throw( status => 3, field => 'arguments', value => scalar @_, limit => 3 );
            }
            my $size   = ( $lmax + 1 ) * ( $lmax + 2 ) / 2;
            my $out    = [ (0) x $size ];
            my $detail = Math::RiceMath::Orthopoly::FFI::Detail->new();
            my $status = $function->call( $lmax, $x, $phase, $out, $size, $detail );
            _fail( $detail, $status ) if $status;
            return $out;
        }
    );
}

sub _install_fit {
    my ( $suffix, $real ) = @_;
    my $function = $ffi->function(
        "rm_orthopoly_zernike_fit$suffix",
        [   'sint32', 'sint32', "$real\[\]", "$real\[\]", "$real\[\]", 'size_t',
            "$real\[\]", 'size_t', "$real\[\]", 'size_t', 'detail*'
        ],
        'sint32'
    );
    return (
        "zernike_fit$suffix",
        sub {
            my ( $order, $norm, $xs, $ys, $values, $ncoeffs ) = @_;
            if ( @_ != 6 ) {
                $error_class->throw( status => 3, field => 'arguments', value => scalar @_, limit => 6 );
            }
            my @in     = map { _array( 'points', $_ ) } ( $xs, $ys, $values );
            my $work   = ( $ncoeffs + 1 )**2;
            my $coeffs = [ (0) x $ncoeffs ];
            my $detail = Math::RiceMath::Orthopoly::FFI::Detail->new();
            my $status = $function->call( $order, $norm, @in, scalar @{ $in[2] },
                $coeffs, $ncoeffs, [ (0) x $work ], $work, $detail );
            _fail( $detail, $status ) if $status;
            return $coeffs;
        }
    );
}

my %installed;
for my $suffix ( q{}, '_f32' ) {
    my $real = $suffix ? 'float' : 'double';
    for my $name ( sort keys %shape ) {
        my ( $public, $code ) = _install_shape( $name, $suffix, $real, @{ $shape{$name} } );
        $installed{$public} = $code;
    }
    for my $norm ( q{}, '_orthonormal', '_schmidt' ) {
        my ( $public, $code ) = _install_table( $norm, $suffix, $real );
        $installed{$public} = $code;
    }
    my ( $public, $code ) = _install_fit( $suffix, $real );
    $installed{$public} = $code;
}
for my $name ( sort keys %index_shape ) {
    my ( $public, $code ) = _install_shape( $name, q{}, 'double', @{ $index_shape{$name} } );
    $installed{$public} = $code;
}
{
    my $function = $ffi->function( 'rm_orthopoly_zernike_fit_work_len' => ['size_t'] => 'size_t' );
    $installed{zernike_fit_work_len} = sub { return $function->call( $_[0] ) };
}
for my $public ( sort keys %installed ) {
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install only names from the fixed table above.
    no strict 'refs';
    *{$public} = $installed{$public};
    push @EXPORT_OK, $public;
}
1;

__END__

=head1 NAME

Math::RiceMath::Orthopoly::Special - associated Legendre functions, spherical harmonics and Zernike polynomials

=head1 SYNOPSIS

    use Math::RiceMath::Orthopoly::Special qw(zernike_radial);
    my $r = zernike_radial( 4, 0, 0.5 );

=head1 DESCRIPTION

Each function calls the C library and has a C<_f32> form for single precision where the C library has one. A function that returns several numbers returns an array reference. The C<phase> argument is 0 for the Condon-Shortley sign and 1 to leave it out. The C<norm> argument is 0 for unit and 1 for orthonormal. The C<order> argument is 0 for OSA and 1 for Noll. A bad input throws a C<Math::RiceMath::Orthopoly::Error> object.

=cut
