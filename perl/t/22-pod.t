package main;

use strict;
use warnings;

use Test2::V0;
use Carp         qw(croak);
use FindBin      ();
use File::Find   ();
use File::Spec   ();
use File::Temp   ();
use Pod::Checker ();

# The test runs in the repository and in an unpacked CPAN tarball: lib/ is next to t/.
my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );
my $lib  = File::Spec->catdir( $root,         'lib' );
my $main = File::Spec->catfile( $lib, qw(Math RiceMath Orthopoly.pm) );

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or croak "Cannot open $path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "Cannot close $path: $!";
    return $text;
}

my @modules;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub { push @modules, $File::Find::name if /[.]pm\z/xms },
    },
    $lib
);
@modules = sort @modules;
ok( scalar @modules, 'lib/ holds at least one module' );

for my $module (@modules) {
    my $checker = Pod::Checker->new( -warnings => 2 );
    open my $null, '>', File::Spec->devnull or croak "Cannot open null device: $!";
    $checker->parse_from_file( $module, $null );
    close $null or croak "Cannot close null device: $!";
    is( $checker->num_errors,   0, "$module has 0 POD errors" );
    is( $checker->num_warnings, 0, "$module has 0 POD warnings" );
}

my $source   = slurp($main);
my @heads    = $source =~ /^=head1[ ]+(.+?)[ ]*$/gxms;
my @required = (
    'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
    'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
    'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
    'COPYRIGHT AND LICENSE',
);
is( \@heads, \@required, 'the 13 required =head1 sections exist in order' );
like( $source, qr{https://justanyone[.]com}xms, 'the POD names https://justanyone.com' );

require Math::RiceMath::Orthopoly;
{
    ## no critic (Variables::ProhibitPackageVars) -- Read the public export list.
    my @exports = @Math::RiceMath::Orthopoly::EXPORT_OK;
    ok( scalar @exports, 'EXPORT_OK is not empty' );
    my %doc;
    my $current;
    for my $line ( split /\n/xms, ( split /^__END__$/xms, $source, 2 )[1] ) {
        if ( $line =~ /^=head2[ ]+(\S+)/xms ) { $current = $1; $doc{$current} = q{}; next }
        if ( $line =~ /^=head1/xms ) { undef $current; next }
        $doc{$current} .= $line if defined $current;
    }
    for my $name (@exports) {
        ok( exists $doc{$name} && $doc{$name} =~ /\S/xms, "$name has a =head2 section with text" );
    }
}

my ($synopsis) = $source =~ /^=head1[ ]+SYNOPSIS\n(.*?)^=head1/xms;
ok( defined $synopsis, 'SYNOPSIS section found' );
my $code = join "\n", map {s/\A[ ]{4}//xmsr} grep { $_ eq q{} || /\A[ ]{4}/xms } split /\n/xms,
    $synopsis;
like( $code, qr/\buse[ ]+Math::RiceMath::Orthopoly\b/xms, 'the SYNOPSIS loads the module' );
like( $code, qr/\bprintf?\b/xms,                          'the SYNOPSIS prints a result' );
my $only_version = qr{\A\s*(?:print|say)\s+\$\S*VERSION}xms;
unlike( $code, $only_version, 'not only VERSION' );

SKIP: {
    my $probe = File::Temp->new( SUFFIX => '.pl' );
    print {$probe} "use Math::RiceMath::Orthopoly (); 1;\n";
    close $probe or croak 'Cannot close probe';
    my $loaded = system( $^X, "-I$lib", $probe->filename, ) == 0;
    skip 'no native ricemath-orthopoly-capi library on this machine', 2
        if !$loaded && !$ENV{RICEMATH_ORTHOPOLY_LIB};
    my $script = File::Temp->new( SUFFIX => '.pl' );
    print {$script} $code, "\n";
    close $script or croak 'Cannot close script';
    open my $pipe, q{-|}, $^X, "-I$lib", $script->filename or croak "Cannot run SYNOPSIS: $!";
    my $output = do { local $/ = undef; <$pipe> };
    close $pipe or croak "SYNOPSIS failed: $?";
    is( $? >> 8, 0, 'the SYNOPSIS exits 0' );
    like( $output, qr/\S/xms, 'the SYNOPSIS prints non-empty output' );
}

my $changes = File::Spec->catfile( $root, 'Changes' );
ok( -f $changes, 'Changes exists' );
my $version = $Math::RiceMath::Orthopoly::VERSION;
$version =~ s/\Av//xms;
like( slurp($changes), qr/\bv?\Q$version\E\b/xms, "Changes mentions version $version" );

done_testing;

1;
