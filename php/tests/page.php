<?php

declare(strict_types=1);

// The page php/README.md: its marks, a line for each C function, and its example with its output.

require __DIR__ . '/support.php';

use RiceMath\Fftlog\Fftlog;

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says that the package is in preparation');
foreach (['<!-- user-page -->', '## Install', '## Example', 'Output:', '## How to read an error', '## Functions', '## Release notes',
    '## How to read a result with a standard deviation', 'ffi.enable', 'preload'] as $needle) {
    check(str_contains($page, $needle), "the page lacks: $needle");
}
foreach (['Maven Central', 'Packagist', 'NuGet', 'package index', 'composer require ricemath/'] as $banned) {
    check(!str_contains($page, $banned), "the page must not say: $banned");
}
$excluded = notInPackage();
foreach (headerFunctions() as $symbol) {
    if (isset($excluded[$symbol])) {
        check(str_contains($page, "Unavailable: `$symbol`"), "the page lacks the line Unavailable: `$symbol`");
        continue;
    }
    check(str_contains($page, "`$symbol`"), "the page lacks the C function $symbol");
    check(str_contains($page, '`' . Fftlog::methodFor($symbol) . '('), "the page lacks the PHP method of $symbol");
}

function block(string $page, string $tag): string
{
    check(preg_match('/```' . $tag . "\n(.*?)```/s", $page, $found) === 1, "the page has no $tag block");
    return $found[1];
}

/** Run a PHP command from the repository root and return the exit code, the output and the errors. */
function runPhp(array $command): array
{
    $process = proc_open($command, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, root());
    check(is_resource($process), 'a PHP process did not start');
    $output = (string) stream_get_contents($pipes[1]);
    $errors = (string) stream_get_contents($pipes[2]);
    return [proc_close($process), $output, $errors];
}

$directory = root() . '/target/php';
if (!is_dir($directory)) {
    mkdir($directory, 0o777, true);
}
$source = $directory . '/page-example.php';
$example = substr($page, (int) strpos($page, '## Example'));
file_put_contents($source, block($example, 'php'));
[$code] = runPhp([PHP_BINARY, '-l', $source]);
check($code === 0, 'the example of the page has a syntax error');
[$code, $output, $errors] = runPhp([PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=E_ALL', $source]);
check($code === 0 && $errors === '', 'the example of the page failed: ' . $errors);
check(str_replace("\r\n", "\n", $output) === block($example, 'text'), "the documented output differs:\n$output");
echo "PHP PAGE GREEN: the example ran and its output matches\n";
