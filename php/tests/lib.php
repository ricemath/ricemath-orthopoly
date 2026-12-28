<?php

declare(strict_types=1);

// Helpers of the test programs. Each test is a plain program: exit code 1 on a failure.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    throw new ErrorException($text, 0, $no, $file, $line);
});
require_once __DIR__ . '/../src/autoload.php';

/** Stop the program with exit code 1 and a message. */
function fail(string $message): never
{
    fwrite(STDERR, "FAIL: $message\n");
    exit(1);
}

/** Check a condition. */
function check(bool $ok, string $message): void
{
    if (!$ok) {
        fail($message);
    }
}

/** Return the C function names that the headers declare. @return list<string> */
function header_functions(string $dir): array
{
    $names = [];
    foreach (glob($dir . '/ricemath_orthopoly*.h') ?: [] as $file) {
        $text = preg_replace('~/\*.*?\*/~s', '', (string) file_get_contents($file));
        preg_match_all('~\b(rm_orthopoly_\w+)\s*\(~', (string) $text, $m);
        array_push($names, ...$m[1]);
    }
    return array_values(array_unique($names));
}
