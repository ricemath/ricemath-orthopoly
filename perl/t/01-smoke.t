package main;

use strict;
use warnings;
use Test2::V0;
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
    isa_ok( $err, ['Math::RiceMath::Orthopoly::Error::LibraryNotFound'], 'missing override throws LibraryNotFound' );
    like( "$err", qr{RICEMATH_ORTHOPOLY_LIB}xms, 'message names the variable' );
    like( "$err", qr{https://github[.]com/ricemath/ricemath-orthopoly/releases}xms, 'message names the releases URL' );
}

my $found = eval { Math::RiceMath::Orthopoly::FFI::find_library() };
if ( !$found ) {
    diag 'no native library installed; live FFI calls skipped';
    skip_all('native library not found');
}

require Math::RiceMath::Orthopoly;
Math::RiceMath::Orthopoly->import(qw(legendre_p chebyshev_t));
ok( version::is_strict($Math::RiceMath::Orthopoly::VERSION), 'VERSION is strict' );
is( Math::RiceMath::Orthopoly::legendre_p( 2, 1.0 ),     1.0, 'legendre_p(2, 1) is 1' );
is( Math::RiceMath::Orthopoly::chebyshev_t( 2, 0.5 ), -0.5, 'chebyshev_t(2, 0.5) is -0.5' );

done_testing;

1;
