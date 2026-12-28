<?php

declare(strict_types=1);

// The page php/README.md: the sections, the claims, and one line for each method of the wrapper.
// Run: php page.php <README.md>
require __DIR__ . '/lib.php';

$page = (string) file_get_contents((string) ($argv[1] ?? ''));
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says that the package is in preparation');
$sections = ['Install', 'Example', 'Errors', 'Results with a standard deviation', 'Functions', 'Release notes'];
foreach ($sections as $h) {
    check(str_contains($page, "## $h\n"), "the page has no section '$h'");
}
foreach (['on Maven Central', 'on Packagist', 'on NuGet', 'require ricemath/'] as $claim) {
    check(!str_contains($page, $claim), "the page says '$claim'");
}
check(str_contains($page, 'ffi.enable') && str_contains($page, 'preload'), 'the page does not explain ffi.enable and preloading');
$example = '~## Example\n.*?```php\n(.*?)```.*?\nOutput:\n\n```text\n(.*?)```~s';
check(preg_match($example, $page) === 1, 'the page has no example with an output');
$source = (string) file_get_contents(__DIR__ . '/../src/Orthopoly.php');
preg_match_all('~public static function (\w+)\(~', $source, $m);
check($m[1] !== [], 'no method in the wrapper');
foreach ($m[1] as $name) {
    check(str_contains($page, "`$name`"), "the method $name is not in the table of the page");
}
echo 'page: ', count($m[1]), " methods are on the page\n";
