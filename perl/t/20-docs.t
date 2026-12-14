package main;

use strict;
use warnings;
use Test2::V0;
use Carp       qw(croak);
use File::Spec ();
use FindBin    ();

my $perl_dir = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );
my $root     = File::Spec->catdir( $perl_dir,     File::Spec->updir );
my $script   = File::Spec->catfile( $perl_dir, 'examples', 'example.pl' );
my $marker   = '<!-- expected output of perl/examples/example.pl -->';

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "$path: $!";
    return $text;
}

my $doc          = slurp( File::Spec->catfile( $root, 'docs', 'perl.md' ) );
my ($perl_block) = $doc =~ m{ ```perl \n ((?:(?!```).)*?) ``` \s* \Q$marker\E }xms;
my ($after)      = $doc =~ m{ \Q$marker\E \s* ```text \n (.*?) ``` }xms;
ok( defined $perl_block, 'the document has a perl block' );
ok( defined $after,      'the document has a text block after the marker' );

is( $perl_block, slurp($script), 'the perl block equals the example script' );

my $lib = File::Spec->catdir( $perl_dir, 'lib' );
open my $run, '-|', $^X, "-I$lib", $script or croak "run: $!";
my $output = do { local $/ = undef; <$run> };
close $run or croak "the example failed: $?";

my @got  = split /\n/xms, $output;
my @want = split /\n/xms, $after // q{};
for my $i ( 0 .. ( @got > @want ? $#got : $#want ) ) {
    is( $got[$i], $want[$i], 'output line ' . ( $i + 1 ) . ' equals the document' );
}

require Math::RiceMath::Orthopoly;
my @missing = grep { index( $doc, $_ ) < 0 } @Math::RiceMath::Orthopoly::EXPORT_OK;
is( \@missing, [], 'the document names every exported function' );

done_testing;

1;
