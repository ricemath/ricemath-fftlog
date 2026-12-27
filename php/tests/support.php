<?php

declare(strict_types=1);

// Shared helpers of the plain test programs. A failure prints a line and exits with code 1.

error_reporting(E_ALL);
set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    fwrite(STDERR, "FAIL: PHP message ($level) $message at $file:$line\n");
    exit(1);
});

require dirname(__DIR__) . '/src/autoload.php';

function root(): string
{
    return dirname(__DIR__, 2);
}

function fail(string $message): never
{
    fwrite(STDERR, "FAIL: $message\n");
    exit(1);
}

function check(bool $condition, string $message): void
{
    if (!$condition) {
        fail($message);
    }
}

/** The names of all functions in the C headers, read now. Fails when there is none. */
function headerFunctions(): array
{
    $names = [];
    foreach (glob(root() . '/capi/include/*.h') ?: [] as $file) {
        preg_match_all('/int32_t\s+(rm_fftlog_\w+)\s*\(/', (string) file_get_contents($file), $found);
        array_push($names, ...$found[1]);
    }
    check($names !== [], 'no function found in the C headers');
    return array_values(array_unique($names));
}

/** The lines of php/not-in-this-package.tsv as function => reason. */
function notInPackage(): array
{
    $result = [];
    foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if ($line === '' || $line[0] === '#') {
            continue;
        }
        $parts = explode("\t", $line, 2);
        check(count($parts) === 2 && trim($parts[1]) !== '', "bad line in not-in-this-package.tsv: $line");
        $result[$parts[0]] = $parts[1];
    }
    return $result;
}

/** @param list<float> $got @param list<float> $want */
function near(array $got, array $want, float $tolerance, string $context): void
{
    check(count($got) === count($want), "$context: length " . count($got) . ' != ' . count($want));
    foreach ($got as $i => $value) {
        check(abs($value - $want[$i]) <= $tolerance, "$context [$i]: $value != {$want[$i]}");
    }
}
