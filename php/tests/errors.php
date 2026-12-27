<?php

declare(strict_types=1);

// The C error detail reaches PHP as a FftlogException.

require __DIR__ . '/support.php';

use RiceMath\Fftlog\Fftlog;
use RiceMath\Fftlog\FftlogException;
use RiceMath\Fftlog\Kind;

function caught(callable $call): FftlogException
{
    try {
        $call();
    } catch (FftlogException $error) {
        return $error;
    }
    fail('no error was raised');
}

$error = caught(static fn () => Fftlog::logGrid(-1.0, 0.5, 4));
check($error->kind === Kind::Invalid && $error->argument === 'center'
    && $error->reason === 'must be finite and positive' && str_contains($error->getMessage(), 'Invalid'), 'C detail fields');
$error = caught(static fn () => Fftlog::fhtU([1.0, 2.0], [0.1, 0.1, 0.1], 0.0, 0.25, 0.0, 0.0));
check($error->kind === Kind::Length && $error->reason !== '', 'length error');
$error = caught(static fn () => Fftlog::fhtScratchLen(PHP_INT_MAX));
check($error->kind === Kind::Overflow, 'overflow error');
$error = caught(static fn () => Fftlog::logGrid(1.0, 0.5, -1));
check($error->kind === Kind::Invalid && $error->argument === 'n', 'negative count');
$error = caught(static fn () => Fftlog::fht(['x'], 0.0, 0.25, 0.0, 0.0));
check($error->kind === Kind::Invalid && $error->argument === 'a', 'not a number');
check(Fftlog::hypot(3.0, 4.0) === 5.0, 'the process survives C errors');

$calls = 0;
$sentinel = new RuntimeException('callback sentinel');
try {
    Fftlog::hankelOgataOf(static function (float $x) use (&$calls, $sentinel): float {
        $calls++;
        throw $sentinel;
    }, 0, 1.0, 8, 0.05);
    fail('callback exception lost');
} catch (RuntimeException $caught) {
    check($caught === $sentinel && $calls === 1, 'a callback error stops the sampling');
}
$integral = Fftlog::hankelOgataOf(static fn (float $x): float => exp(-$x * $x / 2), 0, 1.0, 2000, 0.005);
check(abs($integral[0] - exp(-0.5)) < 1e-6, 'Ogata analytic pair');
echo "PHP ERRORS GREEN\n";
