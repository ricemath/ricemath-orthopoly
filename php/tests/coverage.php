<?php

declare(strict_types=1);

// Each C function of the headers needs a call in the wrapper or a line in the tsv file.
// Run: php coverage.php <include dir> <src dir> <not-in-this-package.tsv>
require __DIR__ . '/lib.php';

[, $include, $src, $tsv] = $argv + [null, null, null, null];
$names = header_functions((string) $include);
check($names !== [], 'no function name was found in the headers');
$called = [];
foreach (glob($src . '/*.php') ?: [] as $file) {
    preg_match_all("~Runtime::call\\('(rm_orthopoly_\\w+)'~", (string) file_get_contents($file), $m);
    array_push($called, ...$m[1]);
}
$listed = [];
foreach (file((string) $tsv, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if ($line === '' || $line[0] === '#') {
        continue;
    }
    $parts = explode("\t", $line);
    check(count($parts) === 2 && trim($parts[1]) !== '', "the line of the tsv file has no reason: $line");
    $listed[] = $parts[0];
}
$missing = array_values(array_filter($names, static fn (string $n): bool => !in_array($n, $called, true) && !in_array($n, $listed, true)));
foreach ($missing as $name) {
    fwrite(STDERR, "FAIL: $name has no PHP call and no line in not-in-this-package.tsv\n");
}
if ($missing !== []) {
    exit(1);
}
foreach ($called as $name) {
    check(in_array($name, $names, true), "$name is called in the wrapper but is not in the headers");
}
echo 'coverage: ', count($names), ' functions, ', count($listed), " not in this package\n";
