package main;
use strict;
use warnings;
use Test2::V0;
use File::Spec ();
use FindBin    ();

BEGIN {
    my $up = File::Spec->catdir( $FindBin::Bin, File::Spec->updir, File::Spec->updir );
    if ( !-e File::Spec->catfile( $up, '.git' ) ) {
        plan( skip_all => 'repository checkout required' );
    }
}
use Math::RiceMath::Orthopoly::Special qw(
    assoc_legendre_p assoc_legendre_p_with_dtheta zernike_radial
    zernike_radial_with_derivative zernike_with_gradient zernike_osa_to_nm zernike_nm_to_osa
    zernike zernike_fit zernike_fit_work_len assoc_legendre_p_all
);

my $fixtures = File::Spec->catdir( $FindBin::Bin, File::Spec->updir, File::Spec->updir, 'tests', 'fixtures' );

sub rows {
    my ($name) = @_;
    open my $fh, '<', File::Spec->catfile( $fixtures, $name ) or die "cannot open $name: $!";
    my @lines = grep { length && !/\A\#/xms } map { chomp; $_ } <$fh>;
    close $fh or die "cannot close $name";
    shift @lines;
    return map { [ split /\t/xms ] } @lines;
}

sub near {
    my ( $got, $want, $rel, $abs ) = @_;
    return 1 if $want eq 'NA';
    return abs( $got - $want ) <= $rel * abs($want) + $abs;
}

my $bad = 0;
for my $row ( rows('assoc_legendre.tsv') ) {
    my ( $kind, $l, $m, $arg, @want ) = @{$row};
    my $x = $arg eq 'pi' ? 3.14159265358979323846 : $arg;
    my $slack = $l >= 200 && ( $kind eq 'dth' || abs($x) > 0.99 ) ? 50 : 1;
    my $got = $kind eq 'dth'
        ? assoc_legendre_p_with_dtheta( $l, $m, $x, 0 )->[1]
        : assoc_legendre_p( $l, $m, $x, 0 );
    $bad++ if !near( $got, $want[0], 2e-11 * $slack, 1e-14 * $slack );
}
is( $bad, 0, 'associated Legendre matches the reference file' );

$bad = 0;
for my $row ( rows('zernike.tsv') ) {
    my ( $kind, $n, $m, $x, $y, @v ) = @{$row};
    if ( $kind eq 'rad' ) {
        my $r = zernike_radial_with_derivative( $n, $m, $x );
        $bad++ if !near( $r->[0], $y, 1e-10, 1e-12 ) || !near( $r->[1], $v[0], 1e-10, 1e-12 );
    }
    elsif ( $kind eq 'xy' ) {
        my $r = zernike_with_gradient( $n, $m, $x, $y, 0 );
        for my $k ( 0 .. 2 ) { $bad++ if !near( $r->[$k], $v[$k], 1e-10, 1e-12 ) }
    }
}
is( $bad, 0, 'Zernike matches the reference file' );

my ( $n, $m ) = @{ zernike_osa_to_nm(4) };
is( zernike_nm_to_osa( $n, $m ), 4, 'index round trip' );
is( zernike_fit_work_len(4), 25, 'work length' );
is( scalar @{ assoc_legendre_p_all( 3, 0.5, 0 ) }, 10, 'table length' );

my $err = dies { assoc_legendre_p( 2, 3, 0.5, 1 ) };
isa_ok( $err, ['Math::RiceMath::Orthopoly::Error::InvalidInput'], 'm above l' );
ok( dies { zernike_radial( 3, 0, 0.5 ) }, 'n - |m| odd' );
done_testing;
