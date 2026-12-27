<?php

declare(strict_types=1);

namespace RiceMath\Fftlog;

/**
 * Fast Hankel transforms on a logarithmic grid, over the C library with FFI.
 *
 * Each method with the suffix F32 calls the single precision form of the C function.
 * Arrays are lists of numbers. A C error becomes a FftlogException.
 */
final class Fftlog
{
    /** @var array{real: string, complex: string, suffix: string} */
    private const D = ['real' => 'double', 'complex' => 'rm_fftlog_complex', 'suffix' => ''];

    /** @var array{real: string, complex: string, suffix: string} */
    private const F = ['real' => 'float', 'complex' => 'rm_fftlog_complex_f32', 'suffix' => '_f32'];

    private function __construct()
    {
    }

    /** The name of the PHP method that wraps a C function, for example rm_fftlog_fht_u_f32 gives fhtUF32. */
    public static function methodFor(string $symbol): string
    {
        $base = str_starts_with($symbol, 'rm_fftlog_') ? substr($symbol, strlen('rm_fftlog_')) : $symbol;
        $parts = explode('_', $base);
        $name = array_shift($parts);
        if ($name === 'new') {
            $name = 'newComplex';
        }
        foreach ($parts as $part) {
            $name .= ucfirst($part);
        }
        return $name;
    }

    /** Natural log of the complex gamma function; the phase is in radians. */
    public static function lnGamma(Complex $z): Complex
    {
        return self::lnGammaImpl(self::D, $z);
    }

    /** Center of the partner grid, in reciprocal center units. */
    public static function reciprocalCenter(float $center, float $offset): float
    {
        return (float) self::scalar(self::D['real'], 'reciprocal_center', $center, $offset);
    }

    /** Low-ringing offset, in natural log units. */
    public static function lowRingingOffset(float $mu, float $bias, float $dln, float $initial): float
    {
        return (float) self::scalar(self::D['real'], 'low_ringing_offset', $mu, $bias, $dln, $initial);
    }

    /** Count of complex scratch items for n points. */
    public static function fhtScratchLen(int $n): int
    {
        return self::scratchLen('fht_scratch_len', $n);
    }

    /** Complex value from its real and imaginary parts. */
    public static function newComplex(float $re, float $im): Complex
    {
        return self::newImpl(self::D, $re, $im);
    }

    /** Convert a double to this precision. */
    public static function fromF64(float $v): float
    {
        return (float) self::scalar('double', 'from_f64', $v);
    }

    /** Convert this precision to double. */
    public static function toF64(float $v): float
    {
        return (float) self::scalar('double', 'to_f64', $v);
    }

    /** True when the value is finite. */
    public static function isFinite(float $v): bool
    {
        return self::scalar('int32_t', 'is_finite', $v) !== 0;
    }

    /** Natural logarithm. */
    public static function ln(float $v): float
    {
        return (float) self::scalar(self::D['real'], 'ln', $v);
    }

    /** Angle of the point (x, v), in radians. */
    public static function atan2(float $v, float $x): float
    {
        return (float) self::scalar(self::D['real'], 'atan2', $v, $x);
    }

    /** Length of the vector (v, y), in input units. */
    public static function hypot(float $v, float $y): float
    {
        return (float) self::scalar(self::D['real'], 'hypot', $v, $y);
    }

    /** Logarithmic grid around center, in center units. @return list<float> */
    public static function logGrid(float $center, float $dln, int $n): array
    {
        return self::logGridImpl(self::D, $center, $dln, $n);
    }

    /** FFTLog coefficients: n / 2 + 1 complex items. @return list<Complex> */
    public static function coefficients(float $mu, float $bias, int $n, float $dln, float $offset): array
    {
        return self::coefficientsImpl(self::D, $mu, $bias, $n, $dln, $offset);
    }

    /** Forward Hankel transform of real log-grid samples. @param list<float> $a @return list<float> */
    public static function fht(array $a, float $mu, float $dln, float $offset, float $bias): array
    {
        return self::transform(self::D, 'fht', $a, $mu, $dln, $offset, $bias);
    }

    /** Inverse Hankel transform, with the same grid parameters. @param list<float> $a @return list<float> */
    public static function ifht(array $a, float $mu, float $dln, float $offset, float $bias): array
    {
        return self::transform(self::D, 'ifht', $a, $mu, $dln, $offset, $bias);
    }

    /** Spherical transform of real log-grid samples, in sample units. @param list<float> $a @return list<float> */
    public static function sphericalBessel(array $a, float $mu, float $dln, float $offset, float $bias): array
    {
        return self::transform(self::D, 'spherical_bessel', $a, $mu, $dln, $offset, $bias);
    }

    /** Inverse spherical transform, in sample units. @param list<float> $a @return list<float> */
    public static function isphericalBessel(array $a, float $mu, float $dln, float $offset, float $bias): array
    {
        return self::transform(self::D, 'ispherical_bessel', $a, $mu, $dln, $offset, $bias);
    }

    /** Count of complex scratch items for n points. */
    public static function mellinScratchLen(int $n): int
    {
        return self::scratchLen('mellin_scratch_len', $n);
    }

    /** Count of complex scratch items for n points, with uncertainty. */
    public static function fhtUScratchLen(int $n): int
    {
        return self::scratchLen('fht_u_scratch_len', $n);
    }

    /** Forward Hankel transform with the standard deviation of each output. @param list<float> $a @param list<float> $stdDev */
    public static function fhtU(array $a, array $stdDev, float $mu, float $dln, float $offset, float $bias): RealUncertainty
    {
        return self::transformU(self::D, 'fht', $a, $stdDev, $mu, $dln, $offset, $bias);
    }

    /** Inverse Hankel transform with the standard deviation of each output. @param list<float> $a @param list<float> $stdDev */
    public static function ifhtU(array $a, array $stdDev, float $mu, float $dln, float $offset, float $bias): RealUncertainty
    {
        return self::transformU(self::D, 'ifht', $a, $stdDev, $mu, $dln, $offset, $bias);
    }

    /** Spherical transform with the standard deviation of each output. @param list<float> $a @param list<float> $stdDev */
    public static function sphericalBesselU(array $a, array $stdDev, float $mu, float $dln, float $offset, float $bias): RealUncertainty
    {
        return self::transformU(self::D, 'spherical_bessel', $a, $stdDev, $mu, $dln, $offset, $bias);
    }

    /** Inverse spherical transform with the standard deviation of each output. @param list<float> $a @param list<float> $stdDev */
    public static function isphericalBesselU(array $a, array $stdDev, float $mu, float $dln, float $offset, float $bias): RealUncertainty
    {
        return self::transformU(self::D, 'ispherical_bessel', $a, $stdDev, $mu, $dln, $offset, $bias);
    }

    /** Mellin sum of real log-grid samples, in sample units. @param list<float> $a @return list<Complex> */
    public static function mellin(array $a, float $dln, float $c): array
    {
        return self::mellinImpl(self::D, $a, $dln, $c);
    }

    /** Mellin sum with covariance. @param list<float> $a @param list<float> $stdDev */
    public static function mellinU(array $a, array $stdDev, float $dln, float $c): MellinUncertainty
    {
        return self::mellinUImpl(self::D, $a, $stdDev, $dln, $c);
    }

    /** Inverse Mellin sum, with real samples in sample units. @param list<Complex> $a @return list<float> */
    public static function inverseMellin(array $a, float $dln, float $c): array
    {
        return self::inverseMellinImpl(self::D, $a, $dln, $c);
    }

    /** Standard deviations of amplitude and phase (radians). @return list<float> */
    public static function amplitudePhaseStd(float $re, float $im, float $varRe, float $varIm, float $cov): array
    {
        return self::amplitudePhaseImpl(self::D, $re, $im, $varRe, $varIm, $cov);
    }

    /** Natural log of the complex gamma function; the phase is in radians. */
    public static function lnGammaF32(Complex $z): Complex
    {
        return self::lnGammaImpl(self::F, $z);
    }

    /** Center of the partner grid, in reciprocal center units. */
    public static function reciprocalCenterF32(float $center, float $offset): float
    {
        return (float) self::scalar(self::F['real'], 'reciprocal_center_f32', $center, $offset);
    }

    /** Low-ringing offset, in natural log units. */
    public static function lowRingingOffsetF32(float $mu, float $bias, float $dln, float $initial): float
    {
        return (float) self::scalar(self::F['real'], 'low_ringing_offset_f32', $mu, $bias, $dln, $initial);
    }

    /** Count of complex scratch items for n points. */
    public static function fhtScratchLenF32(int $n): int
    {
        return self::scratchLen('fht_scratch_len_f32', $n);
    }

    /** Complex value from its real and imaginary parts. */
    public static function newComplexF32(float $re, float $im): Complex
    {
        return self::newImpl(self::F, $re, $im);
    }

    /** Convert a double to single precision. */
    public static function fromF64F32(float $v): float
    {
        return (float) self::scalar('float', 'from_f64_f32', $v);
    }

    /** Convert a single precision value to double. */
    public static function toF64F32(float $v): float
    {
        return (float) self::scalar('double', 'to_f64_f32', $v);
    }

    /** True when the value is finite. */
    public static function isFiniteF32(float $v): bool
    {
        return self::scalar('int32_t', 'is_finite_f32', $v) !== 0;
    }

    /** Natural logarithm. */
    public static function lnF32(float $v): float
    {
        return (float) self::scalar(self::F['real'], 'ln_f32', $v);
    }

    /** Angle of the point (x, v), in radians. */
    public static function atan2F32(float $v, float $x): float
    {
        return (float) self::scalar(self::F['real'], 'atan2_f32', $v, $x);
    }

    /** Length of the vector (v, y), in input units. */
    public static function hypotF32(float $v, float $y): float
    {
        return (float) self::scalar(self::F['real'], 'hypot_f32', $v, $y);
    }

    /** Logarithmic grid around center, in center units. @return list<float> */
    public static function logGridF32(float $center, float $dln, int $n): array
    {
        return self::logGridImpl(self::F, $center, $dln, $n);
    }

    /** FFTLog coefficients: n / 2 + 1 complex items. @return list<Complex> */
    public static function coefficientsF32(float $mu, float $bias, int $n, float $dln, float $offset): array
    {
        return self::coefficientsImpl(self::F, $mu, $bias, $n, $dln, $offset);
    }

    /** Forward Hankel transform of real log-grid samples. @param list<float> $a @return list<float> */
    public static function fhtF32(array $a, float $mu, float $dln, float $offset, float $bias): array
    {
        return self::transform(self::F, 'fht', $a, $mu, $dln, $offset, $bias);
    }

    /** Inverse Hankel transform, with the same grid parameters. @param list<float> $a @return list<float> */
    public static function ifhtF32(array $a, float $mu, float $dln, float $offset, float $bias): array
    {
        return self::transform(self::F, 'ifht', $a, $mu, $dln, $offset, $bias);
    }

    /** Spherical transform of real log-grid samples, in sample units. @param list<float> $a @return list<float> */
    public static function sphericalBesselF32(array $a, float $mu, float $dln, float $offset, float $bias): array
    {
        return self::transform(self::F, 'spherical_bessel', $a, $mu, $dln, $offset, $bias);
    }

    /** Inverse spherical transform, in sample units. @param list<float> $a @return list<float> */
    public static function isphericalBesselF32(array $a, float $mu, float $dln, float $offset, float $bias): array
    {
        return self::transform(self::F, 'ispherical_bessel', $a, $mu, $dln, $offset, $bias);
    }

    /** Count of complex scratch items for n points. */
    public static function mellinScratchLenF32(int $n): int
    {
        return self::scratchLen('mellin_scratch_len_f32', $n);
    }

    /** Count of complex scratch items for n points, with uncertainty. */
    public static function fhtUScratchLenF32(int $n): int
    {
        return self::scratchLen('fht_u_scratch_len_f32', $n);
    }

    /** Forward Hankel transform with the standard deviation of each output. @param list<float> $a @param list<float> $stdDev */
    public static function fhtUF32(array $a, array $stdDev, float $mu, float $dln, float $offset, float $bias): RealUncertainty
    {
        return self::transformU(self::F, 'fht', $a, $stdDev, $mu, $dln, $offset, $bias);
    }

    /** Inverse Hankel transform with the standard deviation of each output. @param list<float> $a @param list<float> $stdDev */
    public static function ifhtUF32(array $a, array $stdDev, float $mu, float $dln, float $offset, float $bias): RealUncertainty
    {
        return self::transformU(self::F, 'ifht', $a, $stdDev, $mu, $dln, $offset, $bias);
    }

    /** Spherical transform with the standard deviation of each output. @param list<float> $a @param list<float> $stdDev */
    public static function sphericalBesselUF32(array $a, array $stdDev, float $mu, float $dln, float $offset, float $bias): RealUncertainty
    {
        return self::transformU(self::F, 'spherical_bessel', $a, $stdDev, $mu, $dln, $offset, $bias);
    }

    /** Inverse spherical transform with the standard deviation of each output. @param list<float> $a @param list<float> $stdDev */
    public static function isphericalBesselUF32(array $a, array $stdDev, float $mu, float $dln, float $offset, float $bias): RealUncertainty
    {
        return self::transformU(self::F, 'ispherical_bessel', $a, $stdDev, $mu, $dln, $offset, $bias);
    }

    /** Mellin sum of real log-grid samples, in sample units. @param list<float> $a @return list<Complex> */
    public static function mellinF32(array $a, float $dln, float $c): array
    {
        return self::mellinImpl(self::F, $a, $dln, $c);
    }

    /** Mellin sum with covariance. @param list<float> $a @param list<float> $stdDev */
    public static function mellinUF32(array $a, array $stdDev, float $dln, float $c): MellinUncertainty
    {
        return self::mellinUImpl(self::F, $a, $stdDev, $dln, $c);
    }

    /** Inverse Mellin sum, with real samples in sample units. @param list<Complex> $a @return list<float> */
    public static function inverseMellinF32(array $a, float $dln, float $c): array
    {
        return self::inverseMellinImpl(self::F, $a, $dln, $c);
    }

    /** Standard deviations of amplitude and phase (radians). @return list<float> */
    public static function amplitudePhaseStdF32(float $re, float $im, float $varRe, float $varIm, float $cov): array
    {
        return self::amplitudePhaseImpl(self::F, $re, $im, $varRe, $varIm, $cov);
    }
    /**
     * Ogata sample positions, in reciprocal k units.
     *
     * @return list<float>
     */
    public static function hankelOgataNodes(int $nu, float $k, int $n, float $h): array
    {
        $count = self::count($n, 'n');
        $out = self::buffer('double', $count);
        self::call('hankel_ogata_nodes', $nu, $k, $count, $h, $out, $count);
        return self::reals($out, $count);
    }

    /**
     * Ogata integral and its truncation estimate, from samples at the Ogata positions.
     *
     * @param list<float> $a
     * @return list<float> the integral and the truncation estimate
     */
    public static function hankelOgata(array $a, int $nu, float $k, int $n, float $h): array
    {
        $count = self::count($n, 'n');
        $out = self::buffer('double', 2);
        self::call('hankel_ogata', self::realsIn('double', $a, 'a'), count($a), $nu, $k, $count, $h, $out, 2);
        return self::reals($out, 2);
    }

    /**
     * Ogata integral of a PHP function. The function is called before the C call.
     *
     * @param callable(float): float $function
     * @return list<float> the integral and the truncation estimate
     */
    public static function hankelOgataOf(callable $function, int $nu, float $k, int $n, float $h): array
    {
        $samples = [];
        foreach (self::hankelOgataNodes($nu, $k, $n, $h) as $x) {
            $samples[] = (float) $function($x);
        }
        return self::hankelOgata($samples, $nu, $k, $n, $h);
    }

    /**
     * @param array{real: string, complex: string, suffix: string} $p
     */
    private static function lnGammaImpl(array $p, Complex $z): Complex
    {
        $out = self::buffer($p['complex'], 1);
        self::call('ln_gamma' . $p['suffix'], self::complexValue($p, $z), $out);
        return new Complex($out[0]->re, $out[0]->im);
    }

    /**
     * @param array{real: string, complex: string, suffix: string} $p
     */
    private static function newImpl(array $p, float $re, float $im): Complex
    {
        $out = self::buffer($p['complex'], 1);
        self::call('new' . $p['suffix'], $re, $im, $out);
        return new Complex($out[0]->re, $out[0]->im);
    }

    /**
     * @param array{real: string, complex: string, suffix: string} $p
     * @return list<float>
     */
    private static function logGridImpl(array $p, float $center, float $dln, int $n): array
    {
        $count = self::count($n, 'n');
        $out = self::buffer($p['real'], $count);
        self::call('log_grid' . $p['suffix'], $center, $dln, $out, $count);
        return self::reals($out, $count);
    }

    /**
     * @param array{real: string, complex: string, suffix: string} $p
     * @return list<Complex>
     */
    private static function coefficientsImpl(array $p, float $mu, float $bias, int $n, float $dln, float $offset): array
    {
        $count = intdiv(self::count($n, 'n'), 2) + 1;
        $out = self::buffer($p['complex'], $count);
        $work = self::buffer($p['complex'], $count);
        self::call('coefficients' . $p['suffix'], $mu, $bias, $n, $dln, $offset, $out, $count, $work, $count);
        return self::complexes($out, $count);
    }

    /**
     * @param array{real: string, complex: string, suffix: string} $p
     * @param list<float> $a
     * @return list<float>
     */
    private static function transform(
        array $p,
        string $base,
        array $a,
        float $mu,
        float $dln,
        float $offset,
        float $bias,
    ): array {
        $n = count($a);
        $scratchLen = $n === 0 ? 0 : self::scratchLen('fht_scratch_len' . $p['suffix'], $n);
        $out = self::buffer($p['real'], $n);
        $scratch = self::buffer($p['complex'], $scratchLen);
        self::call(
            $base . $p['suffix'],
            self::realsIn($p['real'], $a, 'a'),
            $n,
            $mu,
            $dln,
            $offset,
            $bias,
            $out,
            $n,
            $scratch,
            $scratchLen,
        );
        return self::reals($out, $n);
    }

    /**
     * @param array{real: string, complex: string, suffix: string} $p
     * @param list<float> $a
     * @param list<float> $stdDev
     */
    private static function transformU(
        array $p,
        string $base,
        array $a,
        array $stdDev,
        float $mu,
        float $dln,
        float $offset,
        float $bias,
    ): RealUncertainty {
        $n = count($a);
        $scratchLen = $n === 0 ? 0 : self::scratchLen('fht_u_scratch_len' . $p['suffix'], $n);
        $out = self::buffer($p['real'], $n);
        $outStd = self::buffer($p['real'], $n);
        $scratch = self::buffer($p['complex'], $scratchLen);
        self::call(
            $base . '_u' . $p['suffix'],
            self::realsIn($p['real'], $a, 'a'),
            $n,
            self::realsIn($p['real'], $stdDev, 'stdDev'),
            count($stdDev),
            $mu,
            $dln,
            $offset,
            $bias,
            $out,
            $n,
            $outStd,
            $n,
            $scratch,
            $scratchLen,
        );
        return new RealUncertainty(self::reals($out, $n), self::reals($outStd, $n));
    }

    /**
     * @param array{real: string, complex: string, suffix: string} $p
     * @param list<float> $a
     * @return list<Complex>
     */
    private static function mellinImpl(array $p, array $a, float $dln, float $c): array
    {
        $n = count($a);
        $scratchLen = $n === 0 ? 0 : self::scratchLen('mellin_scratch_len' . $p['suffix'], $n);
        $out = self::buffer($p['complex'], $n);
        $scratch = self::buffer($p['complex'], $scratchLen);
        self::call(
            'mellin' . $p['suffix'],
            self::realsIn($p['real'], $a, 'a'),
            $n,
            $dln,
            $c,
            $out,
            $n,
            $scratch,
            $scratchLen,
        );
        return self::complexes($out, $n);
    }

    /**
     * @param array{real: string, complex: string, suffix: string} $p
     * @param list<float> $a
     * @param list<float> $stdDev
     */
    private static function mellinUImpl(array $p, array $a, array $stdDev, float $dln, float $c): MellinUncertainty
    {
        $n = count($a);
        $scratchLen = $n === 0 ? 0 : self::scratchLen('mellin_scratch_len' . $p['suffix'], $n);
        $out = self::buffer($p['complex'], $n);
        $outStd = self::buffer($p['real'], 3 * $n);
        $scratch = self::buffer($p['complex'], $scratchLen);
        self::call(
            'mellin_u' . $p['suffix'],
            self::realsIn($p['real'], $a, 'a'),
            $n,
            self::realsIn($p['real'], $stdDev, 'stdDev'),
            count($stdDev),
            $dln,
            $c,
            $out,
            $n,
            $outStd,
            3 * $n,
            $scratch,
            $scratchLen,
        );
        return new MellinUncertainty(self::complexes($out, $n), self::reals($outStd, 3 * $n));
    }

    /**
     * @param array{real: string, complex: string, suffix: string} $p
     * @param list<Complex> $a
     * @return list<float>
     */
    private static function inverseMellinImpl(array $p, array $a, float $dln, float $c): array
    {
        $n = count($a);
        $scratchLen = $n === 0 ? 0 : self::scratchLen('mellin_scratch_len' . $p['suffix'], $n);
        $in = self::buffer($p['complex'], $n);
        foreach (array_values($a) as $i => $z) {
            if (!$z instanceof Complex) {
                throw new FftlogException(Kind::Invalid, 'a', 'must be a list of Complex values');
            }
            $in[$i]->re = $z->re;
            $in[$i]->im = $z->im;
        }
        $out = self::buffer($p['real'], $n);
        $scratch = self::buffer($p['complex'], $scratchLen);
        self::call('inverse_mellin' . $p['suffix'], $in, $n, $dln, $c, $out, $n, $scratch, $scratchLen);
        return self::reals($out, $n);
    }

    /**
     * @param array{real: string, complex: string, suffix: string} $p
     * @return list<float>
     */
    private static function amplitudePhaseImpl(
        array $p,
        float $re,
        float $im,
        float $varRe,
        float $varIm,
        float $cov,
    ): array {
        $out = self::buffer($p['real'], 2);
        self::call('amplitude_phase_std' . $p['suffix'], $re, $im, $varRe, $varIm, $cov, $out);
        return self::reals($out, 2);
    }

    private static function scratchLen(string $symbol, int $n): int
    {
        self::count($n, 'n');
        return (int) self::scalar('size_t', $symbol, $n);
    }

    /** Call a C function that writes one number, and return the number. */
    private static function scalar(string $type, string $symbol, mixed ...$args): int|float
    {
        $out = self::buffer($type, 1);
        self::call($symbol, ...[...$args, $out]);
        return $out[0];
    }

    /** Call a C function; the error detail is added as the last argument. */
    private static function call(string $symbol, mixed ...$args): void
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_fftlog_detail');
        $args[] = \FFI::addr($detail);
        $status = $ffi->{'rm_fftlog_' . $symbol}(...$args);
        if ($status === 0) {
            return;
        }
        $kind = Kind::tryFrom((int) $detail->kind) ?? Kind::tryFrom($status) ?? Kind::Internal;
        throw new FftlogException($kind, self::text($detail->argument, 32), self::text($detail->reason, 80));
    }

    private static function text(\FFI\CData $bytes, int $size): string
    {
        $text = '';
        for ($i = 0; $i < $size && $bytes[$i] !== 0; $i++) {
            $text .= chr($bytes[$i]);
        }
        return $text;
    }

    private static function count(int $n, string $argument): int
    {
        if ($n < 0) {
            throw new FftlogException(Kind::Invalid, $argument, 'must not be negative');
        }
        return $n;
    }

    /** A zeroed C array of at least one item. */
    private static function buffer(string $type, int $items): \FFI\CData
    {
        return Library::ffi()->new($type . '[' . max($items, 1) . ']');
    }

    /**
     * @param array{real: string, complex: string, suffix: string} $p
     */
    private static function complexValue(array $p, Complex $z): \FFI\CData
    {
        $value = Library::ffi()->new($p['complex']);
        $value->re = $z->re;
        $value->im = $z->im;
        return $value;
    }

    /** @param array<mixed> $values */
    private static function realsIn(string $type, array $values, string $argument): \FFI\CData
    {
        $buffer = self::buffer($type, count($values));
        $i = 0;
        foreach ($values as $value) {
            if (!is_int($value) && !is_float($value)) {
                throw new FftlogException(Kind::Invalid, $argument, 'must be a list of numbers');
            }
            $buffer[$i++] = (float) $value;
        }
        return $buffer;
    }

    /** @return list<float> */
    private static function reals(\FFI\CData $buffer, int $n): array
    {
        $values = [];
        for ($i = 0; $i < $n; $i++) {
            $values[] = (float) $buffer[$i];
        }
        return $values;
    }

    /** @return list<Complex> */
    private static function complexes(\FFI\CData $buffer, int $n): array
    {
        $values = [];
        for ($i = 0; $i < $n; $i++) {
            $values[] = new Complex($buffer[$i]->re, $buffer[$i]->im);
        }
        return $values;
    }
}
