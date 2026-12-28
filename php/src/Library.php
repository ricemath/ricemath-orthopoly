<?php

declare(strict_types=1);

namespace RiceMath\Orthopoly;

/** Load the C library with FFI. */
final class Library
{
    private static ?\FFI $ffi = null;

    /** Return the file name of the library for this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_orthopoly_capi.dylib',
            'Windows' => 'ricemath_orthopoly_capi.dll',
            default => 'libricemath_orthopoly_capi.so',
        };
    }

    /**
     * Return the places to try, in order.
     *
     * @return list<string>
     */
    public static function candidates(): array
    {
        $found = [];
        $env = getenv('RICEMATH_ORTHOPOLY_LIB');
        if ($env !== false && $env !== '') {
            $found[] = $env;
        }
        $found[] = dirname(__DIR__) . DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR . self::fileName();
        $found[] = self::fileName();
        return $found;
    }

    /** Forget the loaded library (for tests). */
    public static function reset(): void
    {
        self::$ffi = null;
    }

    /** Return the FFI object of the library; load it at the first call. */
    public static function ffi(): \FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        if (!extension_loaded('ffi')) {
            throw new OrthopolyException(
                ErrorKind::LibraryNotFound,
                'The PHP extension ffi is not loaded. Set ffi.enable=1 (or preload) and load ext-ffi.',
            );
        }
        $declarations = file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach (self::candidates() as $path) {
            try {
                self::$ffi = \FFI::cdef((string) $declarations, $path);
                return self::$ffi;
            } catch (\Throwable $e) {
                $tried[] = $path . ' (' . $e->getMessage() . ')';
            }
        }
        throw new OrthopolyException(
            ErrorKind::LibraryNotFound,
            'The C library was not found. Tried: ' . implode('; ', $tried),
        );
    }
}
