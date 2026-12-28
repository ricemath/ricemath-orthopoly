<?php

declare(strict_types=1);

// Replay the transcript of the core library through the PHP wrapper. Each result must be the same
// bit for bit (the tolerance of the Java replay), or the same error kind.
// Run: php replay.php <transcript.tsv>
require __DIR__ . '/lib.php';

use RiceMath\Orthopoly\ErrorKind;
use RiceMath\Orthopoly\Family;
use RiceMath\Orthopoly\Orthopoly;
use RiceMath\Orthopoly\OrthopolyException;

/** Decode a hex number of the transcript. */
function number(string $hex, bool $single): float
{
    if ($hex === 'nan') {
        return NAN;
    }
    $bytes = (string) hex2bin($hex);
    return (float) unpack($single ? 'G' : 'E', $bytes)[1];
}

/** Return the hex text of a number, as in the transcript. */
function hexOf(float|int $v, bool $single): string
{
    if (is_float($v) && is_nan($v)) {
        return 'nan';
    }
    return bin2hex(pack($single ? 'G' : 'E', $v));
}

/** Decode the arguments of a row. @return list<mixed> */
function arguments(string $text, bool $single): array
{
    $args = [];
    foreach (explode(' ', $text) as $token) {
        $body = substr($token, 1);
        if ($token[0] === 'i') {
            $args[] = (int) $body;
        } elseif ($token[0] === 'x') {
            $args[] = number($body, $single);
        } elseif ($token[0] === 'a') {
            $args[] = $body === '' ? [] : array_map(static fn (string $h): float => number($h, $single), explode(',', $body));
        } else {
            $parts = explode(':', $body);
            $args[] = constant(Family::class . '::' . strtoupper($parts[0]));
            $args[] = isset($parts[1]) ? number($parts[1], $single) : 0.0;
            $args[] = isset($parts[2]) ? number($parts[2], $single) : 0.0;
        }
    }
    return $args;
}

/** Return the transcript text of one value. */
function format(mixed $v, bool $single): string
{
    if ($v === null) {
        return '';
    }
    if (is_array($v)) {
        return 'a' . implode(',', array_map(static fn (float $x): string => hexOf($x, $single), $v));
    }
    if (is_object($v)) {
        return implode(' ', array_map(static fn (mixed $x): string => format($x, $single), get_object_vars($v)));
    }
    return is_int($v) ? 'i' . $v : 'x' . hexOf($v, $single);
}

/** Make a method name from a function name. */
function method(string $name, bool $single): string
{
    $words = explode('_', $name . ($single ? '_f32' : ''));
    return lcfirst(implode('', array_map('ucfirst', $words)));
}

$done = 0;
$bad = [];
$seen = [];
foreach (file((string) ($argv[1] ?? ''), FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    $f = explode("\t", $line);
    if ($f[0] !== 'CALL') {
        continue;
    }
    $single = $f[1] === 'f32';
    $seen[$f[2]] = true;
    $expectStatus = (int) $f[4];
    try {
        $got = format(Orthopoly::{method($f[2], $single)}(...arguments($f[3], $single)), $single);
        $got = $expectStatus === 0 ? $got : 'no error';
        $want = $expectStatus === 0 ? $f[5] : 'error ' . ErrorKind::fromStatus($expectStatus)->name;
    } catch (OrthopolyException $e) {
        $got = 'error ' . $e->kind->name;
        $want = $expectStatus === 0 ? $f[5] : 'error ' . ErrorKind::fromStatus($expectStatus)->name;
    }
    if ($got !== $want) {
        $bad[] = "$line -> $got";
    }
    ++$done;
}
foreach (array_slice($bad, 0, 8) as $b) {
    echo 'MISMATCH ', substr($b, 0, 300), "\n";
}
$headers = $argv[2] ?? __DIR__ . '/../../capi/include';
$absent = [];
foreach (header_functions($headers) as $name) {
    $base = str_replace('_f32', '', substr($name, strlen('rm_orthopoly_')));
    $names = [$base, (string) preg_replace('~_u$|_propagate$~', '', $base)];
    if (count(array_filter($names, static fn (string $n): bool => isset($seen[$n]))) === 0) {
        $absent[$names[1]] = true;
    }
}
foreach (array_keys($absent) as $name) {
    echo "no replay data: $name (the transcript of the core library has no row for it)\n";
}
echo "replay: $done calls, ", count($bad), " differ\n";
exit($bad !== [] || $done === 0 ? 1 : 0);
