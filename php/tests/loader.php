<?php

declare(strict_types=1);

// Loader order: RICEMATH_ORTHOPOLY_LIB, then php/lib/, then the system search.
// The exception names what was tried. Run with RICEMATH_ORTHOPOLY_LIB set to the built library.
require __DIR__ . '/lib.php';

use RiceMath\Orthopoly\ErrorKind;
use RiceMath\Orthopoly\Library;
use RiceMath\Orthopoly\Orthopoly;
use RiceMath\Orthopoly\OrthopolyException;

$real = (string) getenv('RICEMATH_ORTHOPOLY_LIB');
check($real !== '' && is_file($real), 'set RICEMATH_ORTHOPOLY_LIB to the built library');

$list = Library::candidates();
check($list[0] === $real, 'the first place is RICEMATH_ORTHOPOLY_LIB');
check(str_ends_with($list[1], 'php' . DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR . Library::fileName())
    || str_ends_with($list[1], 'lib' . DIRECTORY_SEPARATOR . Library::fileName()), 'the second place is the lib folder');
check($list[2] === Library::fileName(), 'the third place is the system search');

putenv('RICEMATH_ORTHOPOLY_LIB=/no/such/folder/' . Library::fileName());
Library::reset();
try {
    Orthopoly::legendreP(1, 0.5);
    check(false, 'the call worked with no library; a library of the system was found');
} catch (OrthopolyException $e) {
    check($e->kind === ErrorKind::LibraryNotFound, 'kind LibraryNotFound');
    check(str_contains($e->getMessage(), '/no/such/folder/'), 'the message names the variable path');
    check(str_contains($e->getMessage(), 'lib' . DIRECTORY_SEPARATOR . Library::fileName()), 'the message names the lib folder');
}
putenv('RICEMATH_ORTHOPOLY_LIB=' . $real);
Library::reset();
check(Orthopoly::legendreP(2, 0.5) === -0.125, 'the library loads from the variable');
echo "loader: all checks passed\n";
