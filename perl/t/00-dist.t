package main;

use strict;
use warnings;
use Test2::V0;
use File::Find ();
use File::Spec ();
use FindBin    ();
use Carp       qw(croak);

my $perl_dir = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );
my $root     = File::Spec->catdir( $perl_dir,     File::Spec->updir );

my %on_disk;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            return if -d $File::Find::name;
            my $rel = File::Spec->abs2rel( $File::Find::name, $perl_dir );
            $rel =~ s{\\}{/}gxms;
            $on_disk{$rel} = 1;
        },
    },
    $perl_dir,
);

my %in_manifest;
open my $fh, '<', File::Spec->catfile( $perl_dir, 'MANIFEST' ) or croak "MANIFEST: $!";
while ( my $line = <$fh> ) {
    chomp $line;
    next if $line eq q{};
    $in_manifest{$line} = 1;
}
close $fh or croak "MANIFEST: $!";

is( [ grep { !$in_manifest{$_} } sort keys %on_disk ], [], 'every file of perl/ is in MANIFEST' );
is( [ grep { !$on_disk{$_} } sort keys %in_manifest ], [], 'every MANIFEST line exists' );

my $cargo_version;
open my $cargo, '<', File::Spec->catfile( $root, 'Cargo.toml' ) or croak "Cargo.toml: $!";
while ( my $line = <$cargo> ) {
    if ( $line =~ m{\A version \s* = \s* "([^"]+)"}xms ) {
        $cargo_version = $1;
        last;
    }
}
close $cargo or croak "Cargo.toml: $!";

ok( lives { require Math::RiceMath::Orthopoly }, 'the module loads' );
is( $Math::RiceMath::Orthopoly::VERSION, $cargo_version, '$VERSION equals the Cargo.toml version' );

done_testing;

1;
