package main;

use strict;
use warnings;
use Test2::V0;
use Carp                           qw(croak);
use File::Path                     qw(make_path);
use File::Spec                     ();
use File::Temp                     ();
use version                        ();
use Math::RiceMath::Orthopoly::FFI ();

is( [ Math::RiceMath::Orthopoly::FFI::library_names('MSWin32') ],
    [qw(ricemath_orthopoly_capi.dll libricemath_orthopoly_capi.dll)],
    'Windows library names'
);
is( [ Math::RiceMath::Orthopoly::FFI::library_names('darwin') ],
    ['libricemath_orthopoly_capi.dylib'],
    'macOS library name'
);
is( [ Math::RiceMath::Orthopoly::FFI::library_names('linux') ],
    ['libricemath_orthopoly_capi.so'],
    'Linux library name'
);

{
    local $ENV{RICEMATH_ORTHOPOLY_LIB} = '/nonexistent/ricemath/lib.so';
    my $err = dies { Math::RiceMath::Orthopoly::FFI::find_library() };
    isa_ok(
        $err,
        ['Math::RiceMath::Orthopoly::Error::LibraryNotFound'],
        'missing override throws LibraryNotFound'
    );
    like( "$err", qr{RICEMATH_ORTHOPOLY_LIB}xms, 'message names the variable' );
    like(
        "$err",
        qr{https://github[.]com/ricemath/ricemath-orthopoly/releases}xms,
        'message names the releases URL'
    );
}

my $tmp  = File::Temp->newdir;
my $name = ( Math::RiceMath::Orthopoly::FFI::library_names() )[0];

sub library_file {
    my ($dir) = @_;
    make_path($dir);
    my $path = File::Spec->catfile( $dir, $name );
    open my $fh, '>', $path or croak "create library placeholder: $!";
    close $fh or croak "close library placeholder: $!";
    return $path;
}

{
    ## no critic (Subroutines::ProtectPrivateSubs) -- Test optional discovery without loading placeholder native files.
    ## no critic (Variables::ProtectPrivateVars) -- Isolate discovery providers to prove precedence without host libraries.
    my $alien_file = library_file( File::Spec->catdir( $tmp->dirname, 'alien' ) );
    {
        local $INC{'Alien/RiceMath.pm'} = __FILE__;
        local *Alien::RiceMath::dynamic_libs = sub { return ( '/missing/alien', $alien_file ) };
        is( Math::RiceMath::Orthopoly::FFI::_alien(),
            $alien_file, 'Alien selects the first existing file' );
    }
    {
        local $INC{'Alien/RiceMath.pm'} = __FILE__;
        local *Alien::RiceMath::dynamic_libs = sub { croak 'Alien is unavailable' };
        is( Math::RiceMath::Orthopoly::FFI::_alien(),
            undef, 'an optional Alien failure permits fallback' );
    }
    {
        local $INC{'FFI/CheckLib.pm'} = __FILE__;
        local *FFI::CheckLib::find_lib = sub { return $alien_file };
        is( Math::RiceMath::Orthopoly::FFI::_checklib( [$name] ),
            $alien_file, 'optional CheckLib resolves a native library' );
    }
    {
        local $ENV{RICEMATH_ORTHOPOLY_LIB} = q{};
        my $share_root = File::Spec->catdir( $tmp->dirname, 'inc' );
        my $share_file = library_file(
            File::Spec->catdir( $share_root, 'auto', 'share', 'dist', 'Math-RiceMath-Orthopoly' ) );
        local @INC                                    = ( $share_root, @INC );
        local *Math::RiceMath::Orthopoly::FFI::_alien = sub { return $alien_file };
        is( Math::RiceMath::Orthopoly::FFI::find_library(),
            $alien_file, 'Alien precedes share directory' );
        local $ENV{RICEMATH_ORTHOPOLY_LIB} = $share_file;
        is( Math::RiceMath::Orthopoly::FFI::find_library(), $share_file,
            'override precedes Alien' );
        local $ENV{RICEMATH_ORTHOPOLY_LIB}               = q{};
        local *Math::RiceMath::Orthopoly::FFI::_alien    = sub {return};
        local *Math::RiceMath::Orthopoly::FFI::_checklib = sub { return $alien_file };
        is( Math::RiceMath::Orthopoly::FFI::find_library(),
            $share_file, 'share directory precedes CheckLib' );
        local @INC = ( File::Spec->catdir( $tmp->dirname, 'empty' ) );
        is( Math::RiceMath::Orthopoly::FFI::find_library(),
            $alien_file, 'CheckLib precedes core directory scan' );
        local *Math::RiceMath::Orthopoly::FFI::_checklib = sub {return};
        local *Math::RiceMath::Orthopoly::FFI::_search_dirs
            = sub { return File::Spec->catdir( $tmp->dirname, 'alien' ) };
        is( Math::RiceMath::Orthopoly::FFI::find_library(),
            $alien_file, 'core scan finds an existing file' );
    }

    {
        local $ENV{RICEMATH_ORTHOPOLY_LIB}                 = q{};
        local *Math::RiceMath::Orthopoly::FFI::_alien      = sub {return};
        local *Math::RiceMath::Orthopoly::FFI::_checklib   = sub {return};
        local *Math::RiceMath::Orthopoly::FFI::_first_file = sub {return};
        my $error = dies { Math::RiceMath::Orthopoly::FFI::find_library() };
        isa_ok( $error, ['Math::RiceMath::Orthopoly::Error::LibraryNotFound'] );
        like( "$error", qr/\Q$name\E/xms, 'exhausted discovery names the platform library' );
        like( "$error", qr/RICEMATH_ORTHOPOLY_LIB/xms, 'exhausted discovery names the override' );
        like(
            "$error",
            qr{https://github[.]com/ricemath/ricemath-orthopoly/releases}xms,
            'exhausted discovery names the archive URL'
        );
    }
    {
        local $ENV{LD_LIBRARY_PATH}   = '/test/ld';
        local $ENV{DYLD_LIBRARY_PATH} = '/test/dyld';
        my @dirs = Math::RiceMath::Orthopoly::FFI::_search_dirs();
        is( [ @dirs[ 0, 1 ] ],
            [ '/test/ld', '/test/dyld' ],
            'core scan includes both library paths in order'
        );
        is( [ @dirs[ -3 .. -1 ] ],
            [qw(/usr/local/lib /usr/lib /opt/homebrew/lib)],
            'core scan includes the standard directories'
        );
    }
}

subtest 'live FFI calls' => sub {
    my $found = eval { Math::RiceMath::Orthopoly::FFI::find_library() };
    if ( !$found ) {
        diag 'no native library installed; live FFI calls skipped';
        plan( skip_all => 'native library not found' );
    }
    require Math::RiceMath::Orthopoly;
    ok( version::is_strict($Math::RiceMath::Orthopoly::VERSION), 'VERSION is strict' );
    is( Math::RiceMath::Orthopoly::legendre_p( 2, 1.0 ),   1.0, 'legendre_p(2, 1) is 1' );
    is( Math::RiceMath::Orthopoly::chebyshev_t( 2, 0.5 ), -0.5, 'chebyshev_t(2, 0.5) is -0.5' );
    done_testing;
};

done_testing;

1;
