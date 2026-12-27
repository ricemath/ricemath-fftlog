<?php

declare(strict_types=1);

// Each C function of the headers needs a PHP method or a line in php/not-in-this-package.tsv.

require __DIR__ . '/support.php';

use RiceMath\Fftlog\Fftlog;

$excluded = notInPackage();
$missing = [];
$wrapped = 0;
$names = headerFunctions();
foreach ($names as $symbol) {
    $method = Fftlog::methodFor($symbol);
    if (method_exists(Fftlog::class, $method) && (new ReflectionMethod(Fftlog::class, $method))->isPublic()) {
        $wrapped++;
    } elseif (!isset($excluded[$symbol])) {
        $missing[] = $symbol;
    }
}
if ($missing !== []) {
    fail('no PHP call and no line in php/not-in-this-package.tsv for: ' . implode(', ', $missing));
}
foreach (array_keys($excluded) as $symbol) {
    check(in_array($symbol, $names, true), "not-in-this-package.tsv names $symbol, which is not in the headers");
}
echo 'PHP COVERAGE GREEN: ' . count($names) . " functions in the headers, $wrapped wrapped, "
    . count($excluded) . " excluded\n";
