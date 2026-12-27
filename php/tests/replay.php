<?php

declare(strict_types=1);

// Replay the data of the Java tests: the C oracle rows (exact), and the fixture rows in double and
// in float at the tolerances of the Java tests. Argument: the file of the C oracle output.

require __DIR__ . '/support.php';

use RiceMath\Fftlog\Complex;
use RiceMath\Fftlog\Fftlog;
use RiceMath\Fftlog\MellinUncertainty;
use RiceMath\Fftlog\RealUncertainty;

const EPS64 = 2.220446049250313e-16; // Math.ulp(1.0) of the Java tests
const EPS32 = 1.1920928955078125e-7; // Math.ulp(1.0f) of the Java tests

function flat(mixed $result): array
{
    return match (true) {
        is_bool($result) => [$result ? 1.0 : 0.0],
        is_int($result), is_float($result) => [(float) $result],
        $result instanceof Complex => [$result->re, $result->im],
        $result instanceof RealUncertainty => [...flat($result->values), ...flat($result->stdDev)],
        $result instanceof MellinUncertainty => [...flat($result->values), ...flat($result->covariance)],
        is_array($result) => array_merge(...array_map(flat(...), $result)),
        default => fail('unknown result'),
    };
}

function invoke(bool $single, string $base, mixed ...$args): mixed
{
    return call_user_func([Fftlog::class, Fftlog::methodFor($base . ($single ? '_f32' : ''))], ...$args);
}

function numbers(string $text): array
{
    return array_map('floatval', explode(',', $text));
}

/** The calls of the C oracle: name => arguments. */
function oracleCalls(): array
{
    $a = [1.0, 2.0, 3.0, 4.0];
    $ones = array_fill(0, 4, new Complex(1.0, 0.0));
    $s = [0.1];
    return [
        'ln_gamma' => [new Complex(1.0, 0.0)], 'reciprocal_center' => [1.0, 0.0],
        'low_ringing_offset' => [0.0, 0.0, 0.25, 0.0], 'fht_scratch_len' => [4], 'new' => [3.0, 4.0],
        'from_f64' => [1.0], 'to_f64' => [1.0], 'is_finite' => [1.0], 'ln' => [1.0], 'atan2' => [1.0, 1.0],
        'hypot' => [1.0, 4.0], 'log_grid' => [1.0, 0.25, 4], 'coefficients' => [0.0, 0.0, 4, 0.25, 0.0],
        'fht' => [$a, 0.0, 0.25, 0.0, 0.0], 'ifht' => [$a, 0.0, 0.25, 0.0, 0.0],
        'spherical_bessel' => [$a, 0.0, 0.25, 0.0, 0.0], 'ispherical_bessel' => [$a, 0.0, 0.25, 0.0, 0.0],
        'mellin_scratch_len' => [4], 'fht_u_scratch_len' => [4],
        'fht_u' => [$a, $s, 0.0, 0.25, 0.0, 0.0], 'ifht_u' => [$a, $s, 0.0, 0.25, 0.0, 0.0],
        'spherical_bessel_u' => [$a, $s, 0.0, 0.25, 0.0, 0.0], 'ispherical_bessel_u' => [$a, $s, 0.0, 0.25, 0.0, 0.0],
        'mellin' => [$a, 0.25, 0.0], 'mellin_u' => [$a, $s, 0.25, 0.0], 'inverse_mellin' => [$ones, 0.25, 0.0],
        'amplitude_phase_std' => [3.0, 4.0, 0.01, 0.01, 0.0],
    ];
}

function cReplay(string $file): void
{
    $rows = [];
    foreach (file($file, FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
        $parts = explode(' ', $line);
        $rows[array_shift($parts)] = array_map('floatval', $parts);
    }
    check($rows !== [], 'the C oracle output is empty');
    $calls = oracleCalls();
    $calls['hankel_ogata_nodes'] = [0, 1.0, 4, 0.05];
    $calls['hankel_ogata'] = [[1.0, 2.0, 3.0, 4.0], 0, 1.0, 4, 0.05];
    $compared = 0;
    $unplayed = [];
    foreach (headerFunctions() as $symbol) {
        $name = substr($symbol, strlen('rm_fftlog_'));
        $single = str_ends_with($name, '_f32');
        $base = $single ? substr($name, 0, -4) : $name;
        if (!isset($rows[$name]) || !isset($calls[$base]) || ($single && str_starts_with($base, 'hankel'))) {
            $unplayed[$symbol] = isset($rows[$name]) ? 'the replay has no call for it' : 'the C oracle has no row for it';
            continue;
        }
        $got = flat(invoke($single, $base, ...$calls[$base]));
        check($got === $rows[$name], "C replay $name: " . json_encode($got) . ' != ' . json_encode($rows[$name]));
        $compared++;
    }
    check($compared > 0, 'no C replay row was compared');
    foreach ($unplayed as $symbol => $reason) {
        echo "NO REPLAY DATA: $symbol: $reason\n";
    }
    echo "PHP C REPLAY GREEN: $compared functions compared exactly\n";
}

function fixtures(bool $single): void
{
    $eps = $single ? EPS32 : EPS64;
    $lines = file(root() . '/tests/fixtures/values.tsv', FILE_IGNORE_NEW_LINES) ?: [];
    $counts = [];
    foreach (array_slice($lines, 2) as $line) {
        if (trim($line) === '') {
            continue;
        }
        $row = explode("\t", $line);
        $a = explode(';', $row[1]);
        $scale = $row[4] === '' ? 1.0 : (float) $row[4];
        $want = numbers($row[3]);
        $counts[$row[0]] = ($counts[$row[0]] ?? 0) + 1;
        $tolerance = ($single ? 128 : 512) * $eps * $scale;
        switch ($row[0]) {
            case 'ln_gamma':
                $got = flat(invoke($single, 'ln_gamma', new Complex((float) $a[0], (float) $a[1])));
                $tolerance = ($single ? 64 : 512) * $eps * $scale;
                break;
            case 'low_ringing_offset':
                $got = flat(invoke($single, 'low_ringing_offset', (float) $a[0], (float) $a[1], (float) $a[2], (float) $a[3]));
                break;
            case 'coefficients':
                $got = flat(invoke($single, 'coefficients', (float) $a[0], (float) $a[1], (int) $a[2], (float) $a[3], (float) $a[4]));
                break;
            case 'fht':
                $got = invoke($single, 'fht', numbers($a[4]), (float) $a[0], (float) $a[2], (float) $a[3], (float) $a[1]);
                $tolerance = 512 * $eps * $scale;
                break;
            case 'gaussian_pair':
                $dln = (float) $a[1];
                $transformed = invoke($single, 'fht', numbers($a[2]), (float) $a[0], $dln, 0.0, 0.0);
                $got = [];
                $x = -127.5 * $dln;
                foreach ($transformed as $value) {
                    $k = exp($x);
                    $x += $dln;
                    if ($k > 0.1 && $k < 5.0) {
                        $got[] = $value;
                    }
                }
                $tolerance = (1.6e-6 + 8 * $eps) * $scale;
                break;
            default:
                fail('unknown fixture ' . $row[0]);
        }
        near($got, $want, $tolerance, $row[0] . ($single ? ' float' : ' double'));
    }
    ksort($counts);
    check($counts === ['coefficients' => 36, 'fht' => 18, 'gaussian_pair' => 2, 'ln_gamma' => 72,
        'low_ringing_offset' => 18], 'fixture counts ' . json_encode($counts));
    echo 'PHP FIXTURES GREEN (' . ($single ? 'float' : 'double') . '): ' . array_sum($counts) . " rows\n";
}

check(isset($argv[1]) && is_file($argv[1]), 'the first argument must be the file of the C oracle output');
cReplay($argv[1]);
fixtures(false);
fixtures(true);
echo "PHP REPLAY GREEN\n";
