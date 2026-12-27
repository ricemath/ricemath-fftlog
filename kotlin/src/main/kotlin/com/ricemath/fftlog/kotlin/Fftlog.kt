package com.ricemath.fftlog.kotlin

import com.ricemath.fftlog.Fftlog as JavaFftlog

/** A complex number in double precision, with the fields `re` and `im`. */
typealias Complex = JavaFftlog.Complex

/** A complex number in single precision, with the fields `re` and `im`. */
typealias ComplexF32 = JavaFftlog.ComplexF32

/** Double precision values and their standard uncertainties, in `values` and `stdDev`. */
typealias RealUncertainty = JavaFftlog.RealUncertainty

/** Single precision values and their standard uncertainties, in `values` and `stdDev`. */
typealias RealUncertaintyF32 = JavaFftlog.RealUncertaintyF32

/** Complex Mellin values in `values` and flat covariance triples in `covariance`. */
typealias MellinUncertainty = JavaFftlog.MellinUncertainty

/** Single precision Mellin values in `values` and flat covariance triples in `covariance`. */
typealias MellinUncertaintyF32 = JavaFftlog.MellinUncertaintyF32

/** The error of a failed call: its `kind`, `argument` and `reason` fields keep the C detail. */
typealias FftlogException = com.ricemath.fftlog.FftlogException

/**
 * Fast Hankel transforms on a logarithmic grid, in single or double precision.
 *
 * Each function calls the Java class `com.ricemath.fftlog.Fftlog`. Kotlin does no calculation here.
 * Use named arguments; `offset`, `bias` and `c` have the default 0.
 */
object Fftlog {

    /**
     * Natural log of the complex gamma function. Its phase is in radians.
     *
     * C function: `rm_fftlog_ln_gamma`
     *
     * @return Natural log of the complex gamma function. Its phase is in radians.
     * @throws FftlogException when the C library refuses an input
     */
    fun lnGamma(z: Complex): Complex =
        JavaFftlog.lnGamma(z)

    /**
     * Center of the partner grid, in reciprocal center units.
     *
     * C function: `rm_fftlog_reciprocal_center`
     *
     * @return Center of the partner grid, in reciprocal center units.
     * @throws FftlogException when the C library refuses an input
     */
    fun reciprocalCenter(center: Double, offset: Double = 0.0): Double =
        JavaFftlog.reciprocalCenter(center, offset)

    /**
     * Low-ringing offset in natural log units.
     *
     * C function: `rm_fftlog_low_ringing_offset`
     *
     * @return Low-ringing offset in natural log units.
     * @throws FftlogException when the C library refuses an input
     */
    fun lowRingingOffset(mu: Double, bias: Double = 0.0, dln: Double, initial: Double): Double =
        JavaFftlog.lowRingingOffset(mu, bias, dln, initial)

    /**
     * Complex scratch item count.
     *
     * C function: `rm_fftlog_fht_scratch_len`
     *
     * @return Complex scratch item count.
     * @throws FftlogException when the C library refuses an input
     */
    fun fhtScratchLen(n: Long): Long =
        JavaFftlog.fhtScratchLen(n)

    /**
     * Complex value from its real and imaginary parts.
     *
     * C function: `rm_fftlog_new`
     *
     * @return Complex value from its real and imaginary parts.
     * @throws FftlogException when the C library refuses an input
     */
    fun newComplex(re: Double, im: Double): Complex =
        JavaFftlog.newComplex(re, im)

    /**
     * Convert a double to the chosen precision.
     *
     * C function: `rm_fftlog_from_f64`
     *
     * @return Convert a double to the chosen precision.
     * @throws FftlogException when the C library refuses an input
     */
    fun fromF64(v: Double): Double =
        JavaFftlog.fromF64(v)

    /**
     * Convert the chosen precision to double.
     *
     * C function: `rm_fftlog_to_f64`
     *
     * @return Convert the chosen precision to double.
     * @throws FftlogException when the C library refuses an input
     */
    fun toF64(v: Double): Double =
        JavaFftlog.toF64(v)

    /**
     * True if the value is finite.
     *
     * C function: `rm_fftlog_is_finite`
     *
     * @return True if the value is finite.
     * @throws FftlogException when the C library refuses an input
     */
    fun isFinite(v: Double): Boolean =
        JavaFftlog.isFinite(v)

    /**
     * Natural logarithm of the value.
     *
     * C function: `rm_fftlog_ln`
     *
     * @return Natural logarithm of the value.
     * @throws FftlogException when the C library refuses an input
     */
    fun ln(v: Double): Double =
        JavaFftlog.ln(v)

    /**
     * Angle of (x, v), in radians.
     *
     * C function: `rm_fftlog_atan2`
     *
     * @return Angle of (x, v), in radians.
     * @throws FftlogException when the C library refuses an input
     */
    fun atan2(v: Double, x: Double): Double =
        JavaFftlog.atan2(v, x)

    /**
     * Length of (v, y), in input units.
     *
     * C function: `rm_fftlog_hypot`
     *
     * @return Length of (v, y), in input units.
     * @throws FftlogException when the C library refuses an input
     */
    fun hypot(v: Double, y: Double): Double =
        JavaFftlog.hypot(v, y)

    /**
     * Logarithmic grid around center, in center units.
     *
     * C function: `rm_fftlog_log_grid`
     *
     * @return Logarithmic grid around center, in center units.
     * @throws FftlogException when the C library refuses an input
     */
    fun logGrid(center: Double, dln: Double, n: Int): DoubleArray =
        JavaFftlog.logGrid(center, dln, n)

    /**
     * FFTLog coefficients, with n / 2 + 1 complex items.
     *
     * C function: `rm_fftlog_coefficients`
     *
     * @return FFTLog coefficients, with n / 2 + 1 complex items.
     * @throws FftlogException when the C library refuses an input
     */
    fun coefficients(mu: Double, bias: Double = 0.0, n: Long, dln: Double, offset: Double = 0.0): Array<Complex> =
        JavaFftlog.coefficients(mu, bias, n, dln, offset)

    /**
     * Forward Hankel transform of real log-grid samples.
     *
     * C function: `rm_fftlog_fht`
     *
     * @return Forward Hankel transform of real log-grid samples.
     * @throws FftlogException when the C library refuses an input
     */
    fun fht(a: DoubleArray, mu: Double, dln: Double, offset: Double = 0.0, bias: Double = 0.0): DoubleArray =
        JavaFftlog.fht(a, mu, dln, offset, bias)

    /**
     * Inverse Hankel transform, with the same grid parameters.
     *
     * C function: `rm_fftlog_ifht`
     *
     * @return Inverse Hankel transform, with the same grid parameters.
     * @throws FftlogException when the C library refuses an input
     */
    fun ifht(a: DoubleArray, mu: Double, dln: Double, offset: Double = 0.0, bias: Double = 0.0): DoubleArray =
        JavaFftlog.ifht(a, mu, dln, offset, bias)

    /**
     * Natural log of the complex gamma function. Its phase is in radians.
     *
     * C function: `rm_fftlog_ln_gamma_f32`
     *
     * @return Natural log of the complex gamma function. Its phase is in radians.
     * @throws FftlogException when the C library refuses an input
     */
    fun lnGamma(z: ComplexF32): ComplexF32 =
        JavaFftlog.lnGamma(z)

    /**
     * Center of the partner grid, in reciprocal center units.
     *
     * C function: `rm_fftlog_reciprocal_center_f32`
     *
     * @return Center of the partner grid, in reciprocal center units.
     * @throws FftlogException when the C library refuses an input
     */
    fun reciprocalCenter(center: Float, offset: Float = 0.0f): Float =
        JavaFftlog.reciprocalCenter(center, offset)

    /**
     * Low-ringing offset in natural log units.
     *
     * C function: `rm_fftlog_low_ringing_offset_f32`
     *
     * @return Low-ringing offset in natural log units.
     * @throws FftlogException when the C library refuses an input
     */
    fun lowRingingOffset(mu: Float, bias: Float = 0.0f, dln: Float, initial: Float): Float =
        JavaFftlog.lowRingingOffset(mu, bias, dln, initial)

    /**
     * Complex scratch item count.
     *
     * C function: `rm_fftlog_fht_scratch_len_f32`
     *
     * @return Complex scratch item count.
     * @throws FftlogException when the C library refuses an input
     */
    fun fhtScratchLenF32(n: Long): Long =
        JavaFftlog.fhtScratchLenF32(n)

    /**
     * Complex value from its real and imaginary parts.
     *
     * C function: `rm_fftlog_new_f32`
     *
     * @return Complex value from its real and imaginary parts.
     * @throws FftlogException when the C library refuses an input
     */
    fun newComplex(re: Float, im: Float): ComplexF32 =
        JavaFftlog.newComplex(re, im)

    /**
     * Convert a double to the chosen precision.
     *
     * C function: `rm_fftlog_from_f64_f32`
     *
     * @return Convert a double to the chosen precision.
     * @throws FftlogException when the C library refuses an input
     */
    fun fromF64F32(v: Double): Float =
        JavaFftlog.fromF64F32(v)

    /**
     * Convert the chosen precision to double.
     *
     * C function: `rm_fftlog_to_f64_f32`
     *
     * @return Convert the chosen precision to double.
     * @throws FftlogException when the C library refuses an input
     */
    fun toF64(v: Float): Double =
        JavaFftlog.toF64(v)

    /**
     * True if the value is finite.
     *
     * C function: `rm_fftlog_is_finite_f32`
     *
     * @return True if the value is finite.
     * @throws FftlogException when the C library refuses an input
     */
    fun isFinite(v: Float): Boolean =
        JavaFftlog.isFinite(v)

    /**
     * Natural logarithm of the value.
     *
     * C function: `rm_fftlog_ln_f32`
     *
     * @return Natural logarithm of the value.
     * @throws FftlogException when the C library refuses an input
     */
    fun ln(v: Float): Float =
        JavaFftlog.ln(v)

    /**
     * Angle of (x, v), in radians.
     *
     * C function: `rm_fftlog_atan2_f32`
     *
     * @return Angle of (x, v), in radians.
     * @throws FftlogException when the C library refuses an input
     */
    fun atan2(v: Float, x: Float): Float =
        JavaFftlog.atan2(v, x)

    /**
     * Length of (v, y), in input units.
     *
     * C function: `rm_fftlog_hypot_f32`
     *
     * @return Length of (v, y), in input units.
     * @throws FftlogException when the C library refuses an input
     */
    fun hypot(v: Float, y: Float): Float =
        JavaFftlog.hypot(v, y)

    /**
     * Logarithmic grid around center, in center units.
     *
     * C function: `rm_fftlog_log_grid_f32`
     *
     * @return Logarithmic grid around center, in center units.
     * @throws FftlogException when the C library refuses an input
     */
    fun logGrid(center: Float, dln: Float, n: Int): FloatArray =
        JavaFftlog.logGrid(center, dln, n)

    /**
     * FFTLog coefficients, with n / 2 + 1 complex items.
     *
     * C function: `rm_fftlog_coefficients_f32`
     *
     * @return FFTLog coefficients, with n / 2 + 1 complex items.
     * @throws FftlogException when the C library refuses an input
     */
    fun coefficients(mu: Float, bias: Float = 0.0f, n: Long, dln: Float, offset: Float = 0.0f): Array<ComplexF32> =
        JavaFftlog.coefficients(mu, bias, n, dln, offset)

    /**
     * Forward Hankel transform of real log-grid samples.
     *
     * C function: `rm_fftlog_fht_f32`
     *
     * @return Forward Hankel transform of real log-grid samples.
     * @throws FftlogException when the C library refuses an input
     */
    fun fht(a: FloatArray, mu: Float, dln: Float, offset: Float = 0.0f, bias: Float = 0.0f): FloatArray =
        JavaFftlog.fht(a, mu, dln, offset, bias)

    /**
     * Inverse Hankel transform, with the same grid parameters.
     *
     * C function: `rm_fftlog_ifht_f32`
     *
     * @return Inverse Hankel transform, with the same grid parameters.
     * @throws FftlogException when the C library refuses an input
     */
    fun ifht(a: FloatArray, mu: Float, dln: Float, offset: Float = 0.0f, bias: Float = 0.0f): FloatArray =
        JavaFftlog.ifht(a, mu, dln, offset, bias)

    /**
     * Spherical transform of real log-grid samples, in sample units.
     *
     * C function: `rm_fftlog_spherical_bessel`
     *
     * @return Spherical transform of real log-grid samples, in sample units.
     * @throws FftlogException when the C library refuses an input
     */
    fun sphericalBessel(a: DoubleArray, mu: Double, dln: Double, offset: Double = 0.0, bias: Double = 0.0): DoubleArray =
        JavaFftlog.sphericalBessel(a, mu, dln, offset, bias)

    /**
     * Inverse spherical transform, in sample units.
     *
     * C function: `rm_fftlog_ispherical_bessel`
     *
     * @return Inverse spherical transform, in sample units.
     * @throws FftlogException when the C library refuses an input
     */
    fun isphericalBessel(a: DoubleArray, mu: Double, dln: Double, offset: Double = 0.0, bias: Double = 0.0): DoubleArray =
        JavaFftlog.isphericalBessel(a, mu, dln, offset, bias)

    /**
     * Spherical transform of real log-grid samples, in sample units.
     *
     * C function: `rm_fftlog_spherical_bessel_f32`
     *
     * @return Spherical transform of real log-grid samples, in sample units.
     * @throws FftlogException when the C library refuses an input
     */
    fun sphericalBessel(a: FloatArray, mu: Float, dln: Float, offset: Float = 0.0f, bias: Float = 0.0f): FloatArray =
        JavaFftlog.sphericalBessel(a, mu, dln, offset, bias)

    /**
     * Inverse spherical transform, in sample units.
     *
     * C function: `rm_fftlog_ispherical_bessel_f32`
     *
     * @return Inverse spherical transform, in sample units.
     * @throws FftlogException when the C library refuses an input
     */
    fun isphericalBessel(a: FloatArray, mu: Float, dln: Float, offset: Float = 0.0f, bias: Float = 0.0f): FloatArray =
        JavaFftlog.isphericalBessel(a, mu, dln, offset, bias)

    /**
     * Complex scratch item count.
     *
     * C function: `rm_fftlog_mellin_scratch_len`
     *
     * @return Complex scratch item count.
     * @throws FftlogException when the C library refuses an input
     */
    fun mellinScratchLen(n: Long): Long =
        JavaFftlog.mellinScratchLen(n)

    /**
     * Complex scratch item count.
     *
     * C function: `rm_fftlog_fht_u_scratch_len`
     *
     * @return Complex scratch item count.
     * @throws FftlogException when the C library refuses an input
     */
    fun fhtUScratchLen(n: Long): Long =
        JavaFftlog.fhtUScratchLen(n)

    /**
     * Transform values and independent output uncertainties.
     *
     * C function: `rm_fftlog_fht_u`
     *
     * @return Transform values and independent output uncertainties.
     * @throws FftlogException when the C library refuses an input
     */
    fun fhtU(a: DoubleArray, stdDev: DoubleArray, mu: Double, dln: Double, offset: Double = 0.0, bias: Double = 0.0): RealUncertainty =
        JavaFftlog.fhtU(a, stdDev, mu, dln, offset, bias)

    /**
     * Transform values and independent output uncertainties.
     *
     * C function: `rm_fftlog_ifht_u`
     *
     * @return Transform values and independent output uncertainties.
     * @throws FftlogException when the C library refuses an input
     */
    fun ifhtU(a: DoubleArray, stdDev: DoubleArray, mu: Double, dln: Double, offset: Double = 0.0, bias: Double = 0.0): RealUncertainty =
        JavaFftlog.ifhtU(a, stdDev, mu, dln, offset, bias)

    /**
     * Transform values and independent output uncertainties.
     *
     * C function: `rm_fftlog_spherical_bessel_u`
     *
     * @return Transform values and independent output uncertainties.
     * @throws FftlogException when the C library refuses an input
     */
    fun sphericalBesselU(a: DoubleArray, stdDev: DoubleArray, mu: Double, dln: Double, offset: Double = 0.0, bias: Double = 0.0): RealUncertainty =
        JavaFftlog.sphericalBesselU(a, stdDev, mu, dln, offset, bias)

    /**
     * Transform values and independent output uncertainties.
     *
     * C function: `rm_fftlog_ispherical_bessel_u`
     *
     * @return Transform values and independent output uncertainties.
     * @throws FftlogException when the C library refuses an input
     */
    fun isphericalBesselU(a: DoubleArray, stdDev: DoubleArray, mu: Double, dln: Double, offset: Double = 0.0, bias: Double = 0.0): RealUncertainty =
        JavaFftlog.isphericalBesselU(a, stdDev, mu, dln, offset, bias)

    /**
     * Mellin sum of real log-grid samples, in sample units.
     *
     * C function: `rm_fftlog_mellin`
     *
     * @return Mellin sum of real log-grid samples, in sample units.
     * @throws FftlogException when the C library refuses an input
     */
    fun mellin(a: DoubleArray, dln: Double, c: Double = 0.0): Array<Complex> =
        JavaFftlog.mellin(a, dln, c)

    /**
     * Transform values and independent output uncertainties.
     *
     * C function: `rm_fftlog_mellin_u`
     *
     * @return Transform values and independent output uncertainties.
     * @throws FftlogException when the C library refuses an input
     */
    fun mellinU(a: DoubleArray, stdDev: DoubleArray, dln: Double, c: Double = 0.0): MellinUncertainty =
        JavaFftlog.mellinU(a, stdDev, dln, c)

    /**
     * Inverse Mellin sum, returning real samples in sample units.
     *
     * C function: `rm_fftlog_inverse_mellin`
     *
     * @return Inverse Mellin sum, returning real samples in sample units.
     * @throws FftlogException when the C library refuses an input
     */
    fun inverseMellin(a: Array<Complex>, dln: Double, c: Double = 0.0): DoubleArray =
        JavaFftlog.inverseMellin(a, dln, c)

    /**
     * Amplitude and phase standard uncertainties, in sample units and radians.
     *
     * C function: `rm_fftlog_amplitude_phase_std`
     *
     * @return Amplitude and phase standard uncertainties, in sample units and radians.
     * @throws FftlogException when the C library refuses an input
     */
    fun amplitudePhaseStd(re: Double, im: Double, varRe: Double, varIm: Double, cov: Double): DoubleArray =
        JavaFftlog.amplitudePhaseStd(re, im, varRe, varIm, cov)

    /**
     * Complex scratch item count.
     *
     * C function: `rm_fftlog_mellin_scratch_len_f32`
     *
     * @return Complex scratch item count.
     * @throws FftlogException when the C library refuses an input
     */
    fun mellinScratchLenF32(n: Long): Long =
        JavaFftlog.mellinScratchLenF32(n)

    /**
     * Complex scratch item count.
     *
     * C function: `rm_fftlog_fht_u_scratch_len_f32`
     *
     * @return Complex scratch item count.
     * @throws FftlogException when the C library refuses an input
     */
    fun fhtUScratchLenF32(n: Long): Long =
        JavaFftlog.fhtUScratchLenF32(n)

    /**
     * Transform values and independent output uncertainties.
     *
     * C function: `rm_fftlog_fht_u_f32`
     *
     * @return Transform values and independent output uncertainties.
     * @throws FftlogException when the C library refuses an input
     */
    fun fhtU(a: FloatArray, stdDev: FloatArray, mu: Float, dln: Float, offset: Float = 0.0f, bias: Float = 0.0f): RealUncertaintyF32 =
        JavaFftlog.fhtU(a, stdDev, mu, dln, offset, bias)

    /**
     * Transform values and independent output uncertainties.
     *
     * C function: `rm_fftlog_ifht_u_f32`
     *
     * @return Transform values and independent output uncertainties.
     * @throws FftlogException when the C library refuses an input
     */
    fun ifhtU(a: FloatArray, stdDev: FloatArray, mu: Float, dln: Float, offset: Float = 0.0f, bias: Float = 0.0f): RealUncertaintyF32 =
        JavaFftlog.ifhtU(a, stdDev, mu, dln, offset, bias)

    /**
     * Transform values and independent output uncertainties.
     *
     * C function: `rm_fftlog_spherical_bessel_u_f32`
     *
     * @return Transform values and independent output uncertainties.
     * @throws FftlogException when the C library refuses an input
     */
    fun sphericalBesselU(a: FloatArray, stdDev: FloatArray, mu: Float, dln: Float, offset: Float = 0.0f, bias: Float = 0.0f): RealUncertaintyF32 =
        JavaFftlog.sphericalBesselU(a, stdDev, mu, dln, offset, bias)

    /**
     * Transform values and independent output uncertainties.
     *
     * C function: `rm_fftlog_ispherical_bessel_u_f32`
     *
     * @return Transform values and independent output uncertainties.
     * @throws FftlogException when the C library refuses an input
     */
    fun isphericalBesselU(a: FloatArray, stdDev: FloatArray, mu: Float, dln: Float, offset: Float = 0.0f, bias: Float = 0.0f): RealUncertaintyF32 =
        JavaFftlog.isphericalBesselU(a, stdDev, mu, dln, offset, bias)

    /**
     * Mellin sum of real log-grid samples, in sample units.
     *
     * C function: `rm_fftlog_mellin_f32`
     *
     * @return Mellin sum of real log-grid samples, in sample units.
     * @throws FftlogException when the C library refuses an input
     */
    fun mellin(a: FloatArray, dln: Float, c: Float = 0.0f): Array<ComplexF32> =
        JavaFftlog.mellin(a, dln, c)

    /**
     * Transform values and independent output uncertainties.
     *
     * C function: `rm_fftlog_mellin_u_f32`
     *
     * @return Transform values and independent output uncertainties.
     * @throws FftlogException when the C library refuses an input
     */
    fun mellinU(a: FloatArray, stdDev: FloatArray, dln: Float, c: Float = 0.0f): MellinUncertaintyF32 =
        JavaFftlog.mellinU(a, stdDev, dln, c)

    /**
     * Inverse Mellin sum, returning real samples in sample units.
     *
     * C function: `rm_fftlog_inverse_mellin_f32`
     *
     * @return Inverse Mellin sum, returning real samples in sample units.
     * @throws FftlogException when the C library refuses an input
     */
    fun inverseMellin(a: Array<ComplexF32>, dln: Float, c: Float = 0.0f): FloatArray =
        JavaFftlog.inverseMellin(a, dln, c)

    /**
     * Amplitude and phase standard uncertainties, in sample units and radians.
     *
     * C function: `rm_fftlog_amplitude_phase_std_f32`
     *
     * @return Amplitude and phase standard uncertainties, in sample units and radians.
     * @throws FftlogException when the C library refuses an input
     */
    fun amplitudePhaseStd(re: Float, im: Float, varRe: Float, varIm: Float, cov: Float): FloatArray =
        JavaFftlog.amplitudePhaseStd(re, im, varRe, varIm, cov)

    /**
     * Ogata sample positions, in reciprocal k units.
     *
     * C function: `rm_fftlog_hankel_ogata_nodes`
     *
     * @return Ogata sample positions, in reciprocal k units.
     * @throws FftlogException when the C library refuses an input
     */
    fun hankelOgataNodes(nu: Int, k: Double, n: Long, h: Double): DoubleArray =
        JavaFftlog.hankelOgataNodes(nu, k, n, h)

    /**
     * Ogata integral and truncation estimate, in sample times squared coordinate units.
     *
     * C function: `rm_fftlog_hankel_ogata`
     *
     * @return Ogata integral and truncation estimate, in sample times squared coordinate units.
     * @throws FftlogException when the C library refuses an input
     */
    fun hankelOgata(a: DoubleArray, nu: Int, k: Double, n: Long, h: Double): DoubleArray =
        JavaFftlog.hankelOgata(a, nu, k, n, h)

    /**
     * Integrate a function with Ogata quadrature. The function runs in Kotlin before the C call;
     * an exception that it throws reaches the caller unchanged.
     *
     * C function: `rm_fftlog_hankel_ogata`
     *
     * @param function the integrand, finite at every node
     * @param nu nonnegative integer order
     * @param k positive wave number, in inverse coordinate units
     * @param n positive term count
     * @param h positive dimensionless step
     * @return the integral and the truncation estimate, in function times squared coordinate units
     * @throws FftlogException when the C library refuses an input
     */
    fun hankelOgata(function: (Double) -> Double, nu: Int, k: Double, n: Long, h: Double): DoubleArray =
        JavaFftlog.hankelOgata(JavaFftlog.Integrand { x -> function(x) }, nu, k, n, h)
}
