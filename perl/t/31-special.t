package main;

use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use File::Spec ();
use FindBin ();
use Math::RiceMath::Orthopoly ();

my @names = qw(
    assoc_legendre_p assoc_legendre_p_all assoc_legendre_p_orthonormal
    assoc_legendre_p_orthonormal_all assoc_legendre_p_orthonormal_with_dtheta
    assoc_legendre_p_schmidt assoc_legendre_p_schmidt_all
    assoc_legendre_p_schmidt_with_dtheta assoc_legendre_p_with_dtheta
    complex_spherical_harmonic family_check family_is_symmetric family_support
    max_order real_spherical_harmonic zernike zernike_fit zernike_fit_work_len
    zernike_nm_to_noll zernike_nm_to_osa zernike_noll_to_nm zernike_osa_to_nm
    zernike_radial zernike_radial_with_derivative zernike_rms zernike_rms_total
    zernike_wavefront zernike_wavefront_with_gradient zernike_with_gradient
);
for my $name (@names) {
    ok( Math::RiceMath::Orthopoly->can($name), "$name is public" );
}

sub invoke {
    my ( $name, @args ) = @_;
    return Math::RiceMath::Orthopoly->can($name)->(@args);
}

sub near {
    my ( $got, $want, $rel, $abs ) = @_;
    return abs( $got - $want ) <= $rel * abs($want) + $abs;
}

# Given invalid inputs, when the wrappers call C, then typed errors retain their details.
for my $case (
    [ 'assoc_legendre_p', [ 2, 3, 0.5, 0 ], 1 ],
    [ 'assoc_legendre_p_all', [ 2, 0.5, 0, [0] ], 3 ],
    [ 'complex_spherical_harmonic', [ 2, -3, 0.5, 0.5, 0 ], 1 ],
    [ 'real_spherical_harmonic', [ 2, 3, 0.5, 0.5, 0 ], 1 ],
    [ 'zernike_radial', [ 3, 0, 0.5 ], 1 ],
    [ 'zernike', [ 2, 1, 0.5, 0.5, 0 ], 1 ],
    [ 'family_check', [ [ 'jacobi', -1, 0 ] ], 1 ],
    [ 'family_support', ['unknown'], 9 ],
    [ 'family_is_symmetric', ['unknown'], 9 ],
    [ 'zernike_rms', [ [], 0, 0 ], 4 ],
    [ 'zernike_fit', [ 0, 0, [0], [], [0], [0], [0] ], 3 ],
    [ 'zernike_fit', [ 0, 0, [0], [0], [0], [0], [] ], 3 ],
    [ 'zernike_fit', [ 0, 0, [0], [0], [0], [0, 0], [ (0) x 9 ] ], 1 ],
    [ 'zernike_wavefront', [ 'bad', 0, 0, 0.5, 0 ], 1 ],
    [ 'zernike_nm_to_osa', [ -1, 0 ], 1 ],
    [ 'max_order', [1], 3 ],
) {
    my ( $name, $args, $status ) = @{$case};
    my $error = dies { invoke( $name, @{$args} ) };
    isa_ok( $error, ['Math::RiceMath::Orthopoly::Error'] );
    is( $error->status, $status, "$name error status" );
    ok( length $error->reason, "$name retains a reason" ) if $status == 1;
}

# Given a known degree, when the maximum is exceeded, then C reports that same limit.
my $limit = invoke('max_order');
my $over = dies { invoke( 'assoc_legendre_p', $limit + 1, 0, 0, 0 ) };
is( [ $over->status, $over->max ], [ 2, $limit ], 'max_order agrees with the C error limit' );
for my $j ( 0 .. 50 ) {
    my $osa = invoke( 'zernike_osa_to_nm', $j );
    is( invoke( 'zernike_nm_to_osa', @{$osa}{qw(n m)} ), $j, 'OSA round trip' );
    my $noll = invoke( 'zernike_noll_to_nm', $j + 1 );
    is( invoke( 'zernike_nm_to_noll', @{$noll}{qw(n m)} ), $j + 1, 'Noll round trip' );
}

# Given generated reference files in a checkout, when replayed, then every value meets the core tolerance.
my $root = File::Spec->catdir( $FindBin::Bin, '../..' );
my $fixtures = File::Spec->catdir( $root, 'tests', 'fixtures' );
SKIP: {
    skip 'generated reference files are available in a repository checkout', 3 if !-d $fixtures;
    my $pi = 4 * atan2( 1, 1 );
    my ( $bad, $count ) = ( 0, 0 );
    open my $fh, '<', File::Spec->catfile( $fixtures, 'assoc_legendre.tsv' ) or croak "assoc: $!";
    while ( my $line = <$fh> ) {
        next if $line =~ /\A(?:\#|kind)/xms;
        chomp $line;
        my ( $kind, $l, $m, $arg, @want ) = split /\t/xms, $line;
        next if $l > 10;
        $arg = $pi if $arg eq 'pi';
        my @bases = qw(assoc_legendre_p assoc_legendre_p_orthonormal assoc_legendre_p_schmidt);
        for my $i ( 0 .. 2 ) {
            if ( $kind eq 'val' ) {
                my $got = invoke( $bases[$i], $l, $m, $arg, 0 );
                my @table = (0) x ( ( $l + 1 ) * ( $l + 2 ) / 2 );
                invoke( "$bases[$i]_all", $l, $arg, 0, \@table );
                $bad++ if !near( $got, $want[$i], 2e-11, 1e-14 );
                $bad++ if !near( $table[ $l * ( $l + 1 ) / 2 + $m ], $want[$i], 2e-11, 1e-14 );
                my $no_phase = invoke( $bases[$i], $l, $m, $arg, 1 );
                $bad++ if !near( $no_phase, ( $m % 2 ? -1 : 1 ) * $want[$i], 2e-11, 1e-14 );
            }
            else {
                my $got = invoke( "$bases[$i]_with_dtheta", $l, $m, $arg, 0 );
                $bad++ if !near( $got->{dtheta}, $want[$i], 2e-11, 1e-14 );
                $bad++ if !near( $got->{value}, invoke( $bases[$i], $l, $m, cos($arg), 0 ), 2e-11, 1e-14 );
                if ( $i == 1 && $m == 0 ) {
                    my $c = invoke( 'complex_spherical_harmonic', $l, $m, $arg, 0, 0 );
                    my $r = invoke( 'real_spherical_harmonic', $l, $m, $arg, 0, 0 );
                    $bad++ if !near( $c->{re}, $got->{value}, 2e-11, 1e-14 ) || $c->{im} != 0;
                    $bad++ if !near( $r, $got->{value}, 2e-11, 1e-14 );
                }
            }
            $count++;
        }
    }
    close $fh or croak "assoc close: $!";
    is( [ $bad, $count > 0 ], [ 0, 1 ], 'associated Legendre values, tables, theta derivatives and harmonics replay' );

    ( $bad, $count ) = ( 0, 0 );
    my ( @xs, @ys, @values );
    open $fh, '<', File::Spec->catfile( $fixtures, 'zernike.tsv' ) or croak "zernike: $!";
    while ( my $line = <$fh> ) {
        next if $line =~ /\A(?:\#|kind)/xms;
        chomp $line;
        my ( $kind, $n, $m, $x, $y, @want ) = split /\t/xms, $line;
        next if $n > 10;
        if ( $kind eq 'rad' ) {
            my $pair = invoke( 'zernike_radial_with_derivative', $n, $m, $x );
            $bad++ if !near( invoke( 'zernike_radial', $n, -$m, $x ), $y, 1e-10, 1e-12 );
            $bad++ if !near( $pair->{value}, $y, 1e-10, 1e-12 ) || !near( $pair->{derivative}, $want[0], 1e-10, 1e-12 );
        }
        elsif ( $kind eq 'xy' ) {
            for my $norm ( 0, 1 ) {
                my $g = invoke( 'zernike_with_gradient', $n, $m, $x, $y, $norm );
                my @w = @want[ 3 * $norm .. 3 * $norm + 2 ];
                for my $i ( 0 .. 2 ) { $bad++ if !near( $g->{ (qw(value dx dy))[$i] }, $w[$i], 1e-10, 1e-12 ) }
                my $rho = sqrt( $x * $x + $y * $y );
                my $theta = atan2( $y, $x );
                if ( $rho <= 1 ) {
                    $bad++ if !near( invoke( 'zernike', $n, $m, $rho, $theta, $norm ), $w[0], 1e-9, 1e-11 );
                    for my $order ( 0, 1 ) {
                        my $index = invoke( $order ? 'zernike_nm_to_noll' : 'zernike_nm_to_osa', $n, $m );
                        my @c = (0) x ( $index + ( $order ? 0 : 1 ) );
                        $c[ $index - ( $order ? 1 : 0 ) ] = 1;
                        my $wg = invoke( 'zernike_wavefront_with_gradient', \@c, $order, $norm, $x, $y );
                        for my $i ( 0 .. 2 ) { $bad++ if !near( $wg->{ (qw(value dx dy))[$i] }, $w[$i], 1e-10, 1e-12 ) }
                        $bad++ if !near( invoke( 'zernike_wavefront', \@c, $order, $norm, $rho, $theta ), $w[0], 1e-9, 1e-11 );
                    }
                }
            }
            if ( $n == 1 && $m == 1 ) { push @xs, $x; push @ys, $y; push @values, $want[0] }
        }
        elsif ( $kind eq 'ms' ) {
            my $j = invoke( 'zernike_nm_to_osa', $n, $m );
            my @c = (0) x ( $j + 1 );
            $c[$j] = 1;
            $bad++ if !near( invoke( 'zernike_rms_total', \@c, 0, 0 ) ** 2, $y, 1e-10, 1e-12 );
            $bad++ if !near( invoke( 'zernike_rms', \@c, 0, 0 ) ** 2, $n ? $y : 0, 1e-10, 1e-12 );
        }
        $count++;
    }
    close $fh or croak "zernike close: $!";
    is( [ $bad, $count > 0 ], [ 0, 1 ], 'Zernike values, gradients, wavefronts and RMS replay' );
    my @coeffs = (0) x 3;
    my @work = (0) x invoke( 'zernike_fit_work_len', scalar @coeffs );
    invoke( 'zernike_fit', 0, 0, \@xs, \@ys, \@values, \@coeffs, \@work );
    ok( @values > 3 && near( $coeffs[0], 0, 1e-10, 1e-12 ) && near( $coeffs[1], 0, 1e-10, 1e-12 ) && near( $coeffs[2], 1, 1e-10, 1e-12 ), 'fit recovers the reference unit tilt in OSA order' );
}

done_testing;
1;
