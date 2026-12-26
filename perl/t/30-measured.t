package main;
use strict;
use warnings;
use Test2::V0;
use Carp       qw(croak);
use File::Spec ();
use FindBin    ();
use Math::RiceMath::Orthopoly;

my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir, File::Spec->updir );
my $ref  = File::Spec->catfile( $root, 'tests', 'data', 'uncertain_reference.tsv' );
my $obj  = bless { value => 0.5, std_dev => 0.1 }, 'Math::RiceMath::Uncertain';
my $inf  = 9**9**9;

# Scenario: Plain Perl compatibility
my $plain = Math::RiceMath::Orthopoly::legendre_p( 3, 0.5 );
is( $plain, -0.4375, 'plain call is unchanged' );
is( ref Math::RiceMath::Orthopoly::legendre_p_with_derivative( 3, 0.5 ), 'HASH', 'plain pair' );

# Scenario: Perl reference propagation
my $mixed = Math::RiceMath::Orthopoly::legendre_p( 3, { value => 0.5, std_dev => 0.1 } );
is( pack( 'd', $mixed->{value} ), pack( 'd', $plain ), 'value bits equal the plain result' );
ok( $mixed->{std_dev} > 0 && @{ $mixed->{gradient} } == 1, 'std_dev and gradient returned' );
my $exact = Math::RiceMath::Orthopoly::legendre_p( 3, { value => 0.5, std_dev => 0 } );
is( $exact->{std_dev}, 0, 'zero uncertainty is exact' );
my $two = Math::RiceMath::Orthopoly::gen_laguerre_l( 1, 1, { value => 0.5, std_dev => 0.5 } );
is( $two->{value}, 1.5, 'plain number mixed with a record keeps argument order' );

# The reference table is in the repository checkout only, not in the tarball.
SKIP: {
    skip( 'repository checkout required', 1 ) if !-e $ref;
    open my $fh, '<', $ref or croak "reference: $!";
    my @rows = <$fh>;
    close $fh or croak "reference: $!";
    my $checked = 0;
    for my $line (@rows) {
        chomp $line;
        next if $line =~ /\A\#/xms;
        my ( $name, $out, $n, $in, $grad ) = split /\t/xms, $line;
        my @in   = split /,/xms, $in;
        my @want = split /,/xms, $grad;
        my $fn   = $out eq 'deriv' ? "${name}_with_derivative" : $name;
        my $code = Math::RiceMath::Orthopoly->can($fn) or next;
        my @warn;
        local $SIG{__WARN__} = sub { push @warn, @_ };
        my @args = map { +{ value => $_, std_dev => 1e-9 } } @in;
        my $r    = $code->( $n, @args );
        $r = $r->{derivative} if $out eq 'deriv';
        next if !defined $r->{value};

        for my $i ( 0 .. $#want ) {
            my $got = $r->{gradient}[$i];
            ok( abs( $got - $want[$i] ) <= 1e-8 * ( 1 + abs $want[$i] ), "$fn gradient $i" )
                or last;
        }
        $checked++;
    }
    ok( $checked > 100, 'reference rows were compared' );
}

recurrence_rows();
my $ru = Math::RiceMath::Orthopoly::recurrence_coefficients_u(
    [ 'jacobi', { value => 0.5, std_dev => 0.01 }, 0.25 ], 3 );
my $rp = Math::RiceMath::Orthopoly::recurrence_coefficients( [ 'jacobi', 0.5, 0.25 ], 3 );
is( pack( 'd', $ru->{alpha}{value} ),
    pack( 'd', $rp->{alpha} ),
    'recurrence alpha bits equal the plain result'
);

# Scenario: Perl input errors
ok( dies {
        Math::RiceMath::Orthopoly::recurrence_coefficients_u(
            [ 'jacobi', { value => -1, std_dev => 0.01 }, 0.25 ], 3 )
    },
    'recurrence_coefficients_u rejects an invalid parameter'
);
for my $bad ( -1, $inf, $inf - $inf ) {
    my $e = dies { Math::RiceMath::Orthopoly::legendre_p( 2, { value => 0.5, std_dev => $bad } ) };
    ok( $e, "std_dev $bad is rejected" );
}
like( dies { Math::RiceMath::Orthopoly::legendre_p( 2, $obj ) },
    qr/correlation/xms, 'Uncertain object is rejected' );
ok( dies { Math::RiceMath::Orthopoly::jacobi_p( 2, -1, 0, { value => 0.5, std_dev => 0.1 } ) },
    'invalid nominal input keeps the core error' );

# Scenario: Perl range warning
my @warn;
{
    local $SIG{__WARN__} = sub { push @warn, @_ };
    my $r = Math::RiceMath::Orthopoly::gen_laguerre_l( 2, { value => -0.9, std_dev => 0.06 }, 0.5 );
    ok( defined $r->{value}, 'full result is returned' );
}
like( "@warn", qr/near_limit.*alpha/xms, 'carp names near_limit and the input' );

# Scenarios: Perl corner propagation and Perl jump handling
{
    local $SIG{__WARN__} = sub { push @warn, @_ };
    my $r
        = Math::RiceMath::Orthopoly::gegenbauer_c( 4, { value => 0.0001, std_dev => 0.00005 },
        0.25 );
    ok( defined $r->{value} || defined $r->{unavailable},
        'seam output is a result or unavailable' );
}

sub recurrence_rows {

    # Scenario: recurrence rows of the reference table
SKIP: {
        skip( 'repository checkout required', 1 ) if !-e $ref;
        open my $fh, '<', $ref or croak "reference: $!";
        my @rows = <$fh>;
        close $fh or croak "reference: $!";
        my $checked = 0;
        for my $line (@rows) {
            chomp $line;
            next if $line !~ /\Arecurrence_/xms;
            my ( $name, $out, $k, $in, $grad ) = split /\t/xms, $line;
            my @p    = split /,/xms, $in;
            my @want = split /,/xms, $grad;
            my ( undef, $fam, $which ) = split /_/xms, $name;
            my $r = Math::RiceMath::Orthopoly::recurrence_coefficients_propagate(
                $fam, $k,
                [ $p[0], $p[1] // 0 ],
                [ 1,     1 ]
            );
            $r = $r->{$which};

            if ( $out eq 'value' ) {
                ok( abs( $r->{value} - $want[0] ) <= 1e-9 * ( 1 + abs $want[0] ), "$line value" )
                    or last;
            }
            else {
                for my $i ( 0 .. $#want ) {
                    ok( abs( $r->{gradient}[$i] - $want[$i] ) <= 1e-9 * ( 1 + abs $want[$i] ),
                        "$line gradient $i" )
                        or last;
                }
            }
            $checked++;
        }
        is( $checked, 198, 'all recurrence rows were compared' );
    }
    return;
}
done_testing;

1;
