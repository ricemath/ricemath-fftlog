<?php

declare(strict_types=1);

// Each C function of the headers needs a PHP method or a line in php/not-in-this-package.tsv.

require __DIR__ . '/support.php';

use RiceMath\Fftlog\Fftlog;

/**
 * @param list<string> $names
 * @param array<string, string> $excluded
 * @return array{list<string>, int} the names with no call and no line, and the count of wrapped names
 */
function uncovered(array $names, array $excluded): array
{
    $missing = [];
    $wrapped = 0;
    foreach ($names as $symbol) {
        $method = Fftlog::methodFor($symbol);
        if (method_exists(Fftlog::class, $method) && (new ReflectionMethod(Fftlog::class, $method))->isPublic()) {
            $wrapped++;
        } elseif (!isset($excluded[$symbol])) {
            $missing[] = $symbol;
        }
    }
    return [$missing, $wrapped];
}

// The check itself: a function with no call and no line is found by name.
check(uncovered(['rm_fftlog_hypot', 'rm_fftlog_hypot_bulk'], [])[0] === ['rm_fftlog_hypot_bulk'], 'the check misses a function');
check(uncovered(['rm_fftlog_hypot_bulk'], ['rm_fftlog_hypot_bulk' => 'reason'])[0] === [], 'a line of the tsv file is not used');

$excluded = notInPackage();
$names = headerFunctions();
[$missing, $wrapped] = uncovered($names, $excluded);
if ($missing !== []) {
    fail('no PHP call and no line in php/not-in-this-package.tsv for: ' . implode(', ', $missing));
}
foreach (array_keys($excluded) as $symbol) {
    check(in_array($symbol, $names, true), "not-in-this-package.tsv names $symbol, which is not in the headers");
}
echo 'PHP COVERAGE GREEN: ' . count($names) . " functions in the headers, $wrapped wrapped, "
    . count($excluded) . " excluded\n";
