package com.ricemath.fftlog;

import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.ADDRESS;
import static com.ricemath.fftlog.Native.*;

/** FFTLog transforms over the C library. Each call owns its native memory.
 * Arrays are copied in and out. Calls can run on separate threads.
 */
public final class Fftlog {
    private Fftlog() { }

    /** Complex value, in sample units.
     * @param re real part
     * @param im imaginary part
     */
    public record Complex(double re, double im) { }
    /** Single precision complex value.
     * @param re real part
     * @param im imaginary part
     */
    public record ComplexF32(float re, float im) { }
    /** Real transform and independent output standard uncertainties.
     * @param values transformed samples
     * @param stdDev standard uncertainties in output units
     */
    public record RealUncertainty(double[] values, double[] stdDev) { }
    /** Single precision real transform and standard uncertainties.
     * @param values transformed samples
     * @param stdDev standard uncertainties in output units
     */
    public record RealUncertaintyF32(float[] values, float[] stdDev) { }
    /** Mellin transform and flattened variance triples, in squared output units.
     * @param values transformed samples
     * @param covariance triples of real variance, imaginary variance, covariance
     */
    public record MellinUncertainty(Complex[] values, double[] covariance) { }
    /** Single precision Mellin transform and flattened variance triples.
     * @param values transformed samples
     * @param covariance triples of real variance, imaginary variance, covariance
     */
    public record MellinUncertaintyF32(ComplexF32[] values, float[] covariance) { }

    /** Natural log of the complex gamma function. Its phase is in radians.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code lnGamma(new Complex(1.0, 0.0))}.
     * @param z complex argument
     * @return natural log of the complex gamma function. Its phase is in radians.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_ln_gamma")
    public static Complex lnGamma(Complex z) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, Z, length);
            MemorySegment zSegment = input(arena, new Complex[] {z});
            call(arena, "ln_gamma", new MemoryLayout[] {Z, ADDRESS},
                    zSegment, out);
            return complex(out, 1)[0];
        }
    }

    /** Center of the partner grid, in reciprocal center units.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code reciprocalCenter(1.0, 0.0)}.
     * @param center positive grid center
     * @param offset shift in natural log units
     * @return center of the partner grid, in reciprocal center units.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_reciprocal_center")
    public static double reciprocalCenter(double center, double offset) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, D, length);
            call(arena, "reciprocal_center", new MemoryLayout[] {D, D, ADDRESS},
                    center, offset, out);
            return out.get(D, 0);
        }
    }

    /** Low-ringing offset in natural log units.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code lowRingingOffset(0.0, 0.0, 0.25, 0.0)}.
     * @param mu kernel order
     * @param bias power-law bias
     * @param dln step in natural log units
     * @param initial initial offset in natural log units
     * @return low-ringing offset in natural log units.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_low_ringing_offset")
    public static double lowRingingOffset(double mu, double bias, double dln, double initial) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, D, length);
            call(arena, "low_ringing_offset", new MemoryLayout[] {D, D, D, D, ADDRESS},
                    mu, bias, dln, initial, out);
            return out.get(D, 0);
        }
    }

    /** Complex scratch item count.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code fhtScratchLen(4)}.
     * @param n number of points; nonnegative
     * @return complex scratch item count.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_fht_scratch_len")
    public static long fhtScratchLen(long n) {
        size(n);
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, SIZE, length);
            call(arena, "fht_scratch_len", new MemoryLayout[] {SIZE, ADDRESS},
                    size(n), out);
            return readSize(out);
        }
    }

    /** Complex value from its real and imaginary parts.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code newComplex(3.0, 4.0)}.
     * @param re re value
     * @param im im value
     * @return complex value from its real and imaginary parts.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_new")
    public static Complex newComplex(double re, double im) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, Z, length);
            call(arena, "new", new MemoryLayout[] {D, D, ADDRESS},
                    re, im, out);
            return complex(out, 1)[0];
        }
    }

    /** Convert a double to the chosen precision.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code fromF64(1.0)}.
     * @param v v value
     * @return convert a double to the chosen precision.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_from_f64")
    public static double fromF64(double v) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, D, length);
            call(arena, "from_f64", new MemoryLayout[] {D, ADDRESS},
                    v, out);
            return out.get(D, 0);
        }
    }

    /** Convert the chosen precision to double.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code toF64(1.0)}.
     * @param v v value
     * @return convert the chosen precision to double.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_to_f64")
    public static double toF64(double v) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, D, length);
            call(arena, "to_f64", new MemoryLayout[] {D, ADDRESS},
                    v, out);
            return out.get(D, 0);
        }
    }

    /** True if the value is finite.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code isFinite(1.0)}.
     * @param v v value
     * @return true if the value is finite.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_is_finite")
    public static boolean isFinite(double v) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, I, length);
            call(arena, "is_finite", new MemoryLayout[] {D, ADDRESS},
                    v, out);
            return out.get(I, 0) != 0;
        }
    }

    /** Natural logarithm of the value.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code ln(1.0)}.
     * @param v v value
     * @return natural logarithm of the value.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_ln")
    public static double ln(double v) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, D, length);
            call(arena, "ln", new MemoryLayout[] {D, ADDRESS},
                    v, out);
            return out.get(D, 0);
        }
    }

    /** Angle of (x, v), in radians.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code atan2(1.0, 1.0)}.
     * @param v v value
     * @param x x value
     * @return angle of (x, v), in radians.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_atan2")
    public static double atan2(double v, double x) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, D, length);
            call(arena, "atan2", new MemoryLayout[] {D, D, ADDRESS},
                    v, x, out);
            return out.get(D, 0);
        }
    }

    /** Length of (v, y), in input units.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code hypot(1.0, 4.0)}.
     * @param v v value
     * @param y y value
     * @return length of (v, y), in input units.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_hypot")
    public static double hypot(double v, double y) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, D, length);
            call(arena, "hypot", new MemoryLayout[] {D, D, ADDRESS},
                    v, y, out);
            return out.get(D, 0);
        }
    }

    /** Logarithmic grid around center, in center units.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code logGrid(1.0, 0.25, 4)}.
     * @param center positive grid center
     * @param dln step in natural log units
     * @param n number of points; nonnegative
     * @return logarithmic grid around center, in center units.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_log_grid")
    public static double[] logGrid(double center, double dln, int n) {
        count(n);
        try (Arena arena = Arena.ofConfined()) {
            int length = count(n);
            MemorySegment out = buffer(arena, D, length);
            call(arena, "log_grid", new MemoryLayout[] {D, D, ADDRESS, SIZE},
                    center, dln, out, size(length));
            return out.asSlice(0, length * D.byteSize()).toArray(D);
        }
    }

    /** FFTLog coefficients, with n / 2 + 1 complex items.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code coefficients(0.0, 0.0, 4, 0.25, 0.0)}.
     * @param mu kernel order
     * @param bias power-law bias
     * @param n number of points; nonnegative
     * @param dln step in natural log units
     * @param offset shift in natural log units
     * @return fFTLog coefficients, with n / 2 + 1 complex items.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_coefficients")
    public static Complex[] coefficients(double mu, double bias, long n, double dln, double offset) {
        count(n);
        try (Arena arena = Arena.ofConfined()) {
            int length = count(n / 2 + 1);
            MemorySegment out = buffer(arena, Z, length);
            MemorySegment work = buffer(arena, Z, length);
            call(arena, "coefficients", new MemoryLayout[] {D, D, SIZE, D, D, ADDRESS, SIZE, ADDRESS, SIZE},
                    mu, bias, size(n), dln, offset, out, size(length), work, size(length));
            return complex(out, length);
        }
    }

    /** Forward Hankel transform of real log-grid samples.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code fht(new double[] {1, 2, 3, 4}, 0.0, 0.25, 0.0, 0.0)}.
     * @param a input samples; not null
     * @param mu kernel order
     * @param dln step in natural log units
     * @param offset shift in natural log units
     * @param bias power-law bias
     * @return forward Hankel transform of real log-grid samples.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_fht")
    public static double[] fht(double[] a, double mu, double dln, double offset, double bias) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, D, length);
            MemorySegment aSegment = input(arena, a);
            long scratchLength = a.length == 0 ? 0 : fhtScratchLen(a.length);
            MemorySegment scratch = buffer(arena, Z, scratchLength);
            call(arena, "fht", new MemoryLayout[] {ADDRESS, SIZE, D, D, D, D, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), mu, dln, offset, bias, out, size(length), scratch, size(scratchLength));
            return out.asSlice(0, length * D.byteSize()).toArray(D);
        }
    }

    /** Inverse Hankel transform, with the same grid parameters.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code ifht(new double[] {1, 2, 3, 4}, 0.0, 0.25, 0.0, 0.0)}.
     * @param a input samples; not null
     * @param mu kernel order
     * @param dln step in natural log units
     * @param offset shift in natural log units
     * @param bias power-law bias
     * @return inverse Hankel transform, with the same grid parameters.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_ifht")
    public static double[] ifht(double[] a, double mu, double dln, double offset, double bias) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, D, length);
            MemorySegment aSegment = input(arena, a);
            long scratchLength = a.length == 0 ? 0 : fhtScratchLen(a.length);
            MemorySegment scratch = buffer(arena, Z, scratchLength);
            call(arena, "ifht", new MemoryLayout[] {ADDRESS, SIZE, D, D, D, D, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), mu, dln, offset, bias, out, size(length), scratch, size(scratchLength));
            return out.asSlice(0, length * D.byteSize()).toArray(D);
        }
    }

    /** Natural log of the complex gamma function. Its phase is in radians.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code lnGamma(new ComplexF32(1.0f, 0.0f))}.
     * @param z complex argument
     * @return natural log of the complex gamma function. Its phase is in radians.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_ln_gamma_f32")
    public static ComplexF32 lnGamma(ComplexF32 z) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, ZF, length);
            MemorySegment zSegment = input(arena, new ComplexF32[] {z});
            call(arena, "ln_gamma_f32", new MemoryLayout[] {ZF, ADDRESS},
                    zSegment, out);
            return complexF32(out, 1)[0];
        }
    }

    /** Center of the partner grid, in reciprocal center units.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code reciprocalCenter(1.0f, 0.0f)}.
     * @param center positive grid center
     * @param offset shift in natural log units
     * @return center of the partner grid, in reciprocal center units.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_reciprocal_center_f32")
    public static float reciprocalCenter(float center, float offset) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, F, length);
            call(arena, "reciprocal_center_f32", new MemoryLayout[] {F, F, ADDRESS},
                    center, offset, out);
            return out.get(F, 0);
        }
    }

    /** Low-ringing offset in natural log units.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code lowRingingOffset(0.0f, 0.0f, 0.25f, 0.0f)}.
     * @param mu kernel order
     * @param bias power-law bias
     * @param dln step in natural log units
     * @param initial initial offset in natural log units
     * @return low-ringing offset in natural log units.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_low_ringing_offset_f32")
    public static float lowRingingOffset(float mu, float bias, float dln, float initial) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, F, length);
            call(arena, "low_ringing_offset_f32", new MemoryLayout[] {F, F, F, F, ADDRESS},
                    mu, bias, dln, initial, out);
            return out.get(F, 0);
        }
    }

    /** Complex scratch item count.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code fhtScratchLenF32(4)}.
     * @param n number of points; nonnegative
     * @return complex scratch item count.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_fht_scratch_len_f32")
    public static long fhtScratchLenF32(long n) {
        size(n);
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, SIZE, length);
            call(arena, "fht_scratch_len_f32", new MemoryLayout[] {SIZE, ADDRESS},
                    size(n), out);
            return readSize(out);
        }
    }

    /** Complex value from its real and imaginary parts.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code newComplex(3.0f, 4.0f)}.
     * @param re re value
     * @param im im value
     * @return complex value from its real and imaginary parts.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_new_f32")
    public static ComplexF32 newComplex(float re, float im) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, ZF, length);
            call(arena, "new_f32", new MemoryLayout[] {F, F, ADDRESS},
                    re, im, out);
            return complexF32(out, 1)[0];
        }
    }

    /** Convert a double to the chosen precision.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code fromF64F32(1.0)}.
     * @param v v value
     * @return convert a double to the chosen precision.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_from_f64_f32")
    public static float fromF64F32(double v) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, F, length);
            call(arena, "from_f64_f32", new MemoryLayout[] {D, ADDRESS},
                    v, out);
            return out.get(F, 0);
        }
    }

    /** Convert the chosen precision to double.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code toF64(1.0f)}.
     * @param v v value
     * @return convert the chosen precision to double.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_to_f64_f32")
    public static double toF64(float v) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, D, length);
            call(arena, "to_f64_f32", new MemoryLayout[] {F, ADDRESS},
                    v, out);
            return out.get(D, 0);
        }
    }

    /** True if the value is finite.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code isFinite(1.0f)}.
     * @param v v value
     * @return true if the value is finite.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_is_finite_f32")
    public static boolean isFinite(float v) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, I, length);
            call(arena, "is_finite_f32", new MemoryLayout[] {F, ADDRESS},
                    v, out);
            return out.get(I, 0) != 0;
        }
    }

    /** Natural logarithm of the value.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code ln(1.0f)}.
     * @param v v value
     * @return natural logarithm of the value.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_ln_f32")
    public static float ln(float v) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, F, length);
            call(arena, "ln_f32", new MemoryLayout[] {F, ADDRESS},
                    v, out);
            return out.get(F, 0);
        }
    }

    /** Angle of (x, v), in radians.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code atan2(1.0f, 1.0f)}.
     * @param v v value
     * @param x x value
     * @return angle of (x, v), in radians.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_atan2_f32")
    public static float atan2(float v, float x) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, F, length);
            call(arena, "atan2_f32", new MemoryLayout[] {F, F, ADDRESS},
                    v, x, out);
            return out.get(F, 0);
        }
    }

    /** Length of (v, y), in input units.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code hypot(1.0f, 4.0f)}.
     * @param v v value
     * @param y y value
     * @return length of (v, y), in input units.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_hypot_f32")
    public static float hypot(float v, float y) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, F, length);
            call(arena, "hypot_f32", new MemoryLayout[] {F, F, ADDRESS},
                    v, y, out);
            return out.get(F, 0);
        }
    }

    /** Logarithmic grid around center, in center units.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code logGrid(1.0f, 0.25f, 4)}.
     * @param center positive grid center
     * @param dln step in natural log units
     * @param n number of points; nonnegative
     * @return logarithmic grid around center, in center units.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_log_grid_f32")
    public static float[] logGrid(float center, float dln, int n) {
        count(n);
        try (Arena arena = Arena.ofConfined()) {
            int length = count(n);
            MemorySegment out = buffer(arena, F, length);
            call(arena, "log_grid_f32", new MemoryLayout[] {F, F, ADDRESS, SIZE},
                    center, dln, out, size(length));
            return out.asSlice(0, length * F.byteSize()).toArray(F);
        }
    }

    /** FFTLog coefficients, with n / 2 + 1 complex items.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code coefficients(0.0f, 0.0f, 4, 0.25f, 0.0f)}.
     * @param mu kernel order
     * @param bias power-law bias
     * @param n number of points; nonnegative
     * @param dln step in natural log units
     * @param offset shift in natural log units
     * @return fFTLog coefficients, with n / 2 + 1 complex items.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_coefficients_f32")
    public static ComplexF32[] coefficients(float mu, float bias, long n, float dln, float offset) {
        count(n);
        try (Arena arena = Arena.ofConfined()) {
            int length = count(n / 2 + 1);
            MemorySegment out = buffer(arena, ZF, length);
            MemorySegment work = buffer(arena, ZF, length);
            call(arena, "coefficients_f32", new MemoryLayout[] {F, F, SIZE, F, F, ADDRESS, SIZE, ADDRESS, SIZE},
                    mu, bias, size(n), dln, offset, out, size(length), work, size(length));
            return complexF32(out, length);
        }
    }

    /** Forward Hankel transform of real log-grid samples.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code fht(new float[] {1, 2, 3, 4}, 0.0f, 0.25f, 0.0f, 0.0f)}.
     * @param a input samples; not null
     * @param mu kernel order
     * @param dln step in natural log units
     * @param offset shift in natural log units
     * @param bias power-law bias
     * @return forward Hankel transform of real log-grid samples.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_fht_f32")
    public static float[] fht(float[] a, float mu, float dln, float offset, float bias) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, F, length);
            MemorySegment aSegment = input(arena, a);
            long scratchLength = a.length == 0 ? 0 : fhtScratchLenF32(a.length);
            MemorySegment scratch = buffer(arena, ZF, scratchLength);
            call(arena, "fht_f32", new MemoryLayout[] {ADDRESS, SIZE, F, F, F, F, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), mu, dln, offset, bias, out, size(length), scratch, size(scratchLength));
            return out.asSlice(0, length * F.byteSize()).toArray(F);
        }
    }

    /** Inverse Hankel transform, with the same grid parameters.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code ifht(new float[] {1, 2, 3, 4}, 0.0f, 0.25f, 0.0f, 0.0f)}.
     * @param a input samples; not null
     * @param mu kernel order
     * @param dln step in natural log units
     * @param offset shift in natural log units
     * @param bias power-law bias
     * @return inverse Hankel transform, with the same grid parameters.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_ifht_f32")
    public static float[] ifht(float[] a, float mu, float dln, float offset, float bias) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, F, length);
            MemorySegment aSegment = input(arena, a);
            long scratchLength = a.length == 0 ? 0 : fhtScratchLenF32(a.length);
            MemorySegment scratch = buffer(arena, ZF, scratchLength);
            call(arena, "ifht_f32", new MemoryLayout[] {ADDRESS, SIZE, F, F, F, F, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), mu, dln, offset, bias, out, size(length), scratch, size(scratchLength));
            return out.asSlice(0, length * F.byteSize()).toArray(F);
        }
    }

    /** Spherical transform of real log-grid samples, in sample units.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code sphericalBessel(new double[] {1, 2, 3, 4}, 0.0, 0.25, 0.0, 0.0)}.
     * @param a input samples; not null
     * @param mu kernel order
     * @param dln step in natural log units
     * @param offset shift in natural log units
     * @param bias power-law bias
     * @return spherical transform of real log-grid samples, in sample units.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_spherical_bessel")
    public static double[] sphericalBessel(double[] a, double mu, double dln, double offset, double bias) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, D, length);
            MemorySegment aSegment = input(arena, a);
            long scratchLength = a.length == 0 ? 0 : fhtScratchLen(a.length);
            MemorySegment scratch = buffer(arena, Z, scratchLength);
            call(arena, "spherical_bessel", new MemoryLayout[] {ADDRESS, SIZE, D, D, D, D, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), mu, dln, offset, bias, out, size(length), scratch, size(scratchLength));
            return out.asSlice(0, length * D.byteSize()).toArray(D);
        }
    }

    /** Inverse spherical transform, in sample units.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code isphericalBessel(new double[] {1, 2, 3, 4}, 0.0, 0.25, 0.0, 0.0)}.
     * @param a input samples; not null
     * @param mu kernel order
     * @param dln step in natural log units
     * @param offset shift in natural log units
     * @param bias power-law bias
     * @return inverse spherical transform, in sample units.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_ispherical_bessel")
    public static double[] isphericalBessel(double[] a, double mu, double dln, double offset, double bias) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, D, length);
            MemorySegment aSegment = input(arena, a);
            long scratchLength = a.length == 0 ? 0 : fhtScratchLen(a.length);
            MemorySegment scratch = buffer(arena, Z, scratchLength);
            call(arena, "ispherical_bessel", new MemoryLayout[] {ADDRESS, SIZE, D, D, D, D, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), mu, dln, offset, bias, out, size(length), scratch, size(scratchLength));
            return out.asSlice(0, length * D.byteSize()).toArray(D);
        }
    }

    /** Spherical transform of real log-grid samples, in sample units.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code sphericalBessel(new float[] {1, 2, 3, 4}, 0.0f, 0.25f, 0.0f, 0.0f)}.
     * @param a input samples; not null
     * @param mu kernel order
     * @param dln step in natural log units
     * @param offset shift in natural log units
     * @param bias power-law bias
     * @return spherical transform of real log-grid samples, in sample units.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_spherical_bessel_f32")
    public static float[] sphericalBessel(float[] a, float mu, float dln, float offset, float bias) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, F, length);
            MemorySegment aSegment = input(arena, a);
            long scratchLength = a.length == 0 ? 0 : fhtScratchLenF32(a.length);
            MemorySegment scratch = buffer(arena, ZF, scratchLength);
            call(arena, "spherical_bessel_f32", new MemoryLayout[] {ADDRESS, SIZE, F, F, F, F, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), mu, dln, offset, bias, out, size(length), scratch, size(scratchLength));
            return out.asSlice(0, length * F.byteSize()).toArray(F);
        }
    }

    /** Inverse spherical transform, in sample units.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code isphericalBessel(new float[] {1, 2, 3, 4}, 0.0f, 0.25f, 0.0f, 0.0f)}.
     * @param a input samples; not null
     * @param mu kernel order
     * @param dln step in natural log units
     * @param offset shift in natural log units
     * @param bias power-law bias
     * @return inverse spherical transform, in sample units.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_ispherical_bessel_f32")
    public static float[] isphericalBessel(float[] a, float mu, float dln, float offset, float bias) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, F, length);
            MemorySegment aSegment = input(arena, a);
            long scratchLength = a.length == 0 ? 0 : fhtScratchLenF32(a.length);
            MemorySegment scratch = buffer(arena, ZF, scratchLength);
            call(arena, "ispherical_bessel_f32", new MemoryLayout[] {ADDRESS, SIZE, F, F, F, F, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), mu, dln, offset, bias, out, size(length), scratch, size(scratchLength));
            return out.asSlice(0, length * F.byteSize()).toArray(F);
        }
    }

    /** Complex scratch item count.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code mellinScratchLen(4)}.
     * @param n number of points; nonnegative
     * @return complex scratch item count.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_mellin_scratch_len")
    public static long mellinScratchLen(long n) {
        size(n);
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, SIZE, length);
            call(arena, "mellin_scratch_len", new MemoryLayout[] {SIZE, ADDRESS},
                    size(n), out);
            return readSize(out);
        }
    }

    /** Complex scratch item count.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code fhtUScratchLen(4)}.
     * @param n number of points; nonnegative
     * @return complex scratch item count.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_fht_u_scratch_len")
    public static long fhtUScratchLen(long n) {
        size(n);
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, SIZE, length);
            call(arena, "fht_u_scratch_len", new MemoryLayout[] {SIZE, ADDRESS},
                    size(n), out);
            return readSize(out);
        }
    }

    /** Transform values and independent output uncertainties.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code fhtU(new double[] {1, 2, 3, 4}, new double[] {0.1}, 0.0, 0.25, 0.0, 0.0)}.
     * @param a input samples; not null
     * @param stdDev one standard uncertainty per sample, in sample units
     * @param mu kernel order
     * @param dln step in natural log units
     * @param offset shift in natural log units
     * @param bias power-law bias
     * @return transform values and independent output uncertainties.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_fht_u")
    public static RealUncertainty fhtU(double[] a, double[] stdDev, double mu, double dln, double offset, double bias) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, D, length);
            int deviations = length;
            MemorySegment outStd = buffer(arena, D, deviations);
            MemorySegment aSegment = input(arena, a);
            MemorySegment stdDevSegment = input(arena, stdDev);
            long scratchLength = a.length == 0 ? 0 : fhtUScratchLen(a.length);
            MemorySegment scratch = buffer(arena, Z, scratchLength);
            call(arena, "fht_u", new MemoryLayout[] {ADDRESS, SIZE, ADDRESS, SIZE, D, D, D, D, ADDRESS, SIZE, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), stdDevSegment, size(stdDev.length), mu, dln, offset, bias, out, size(length), outStd, size(deviations), scratch, size(scratchLength));
            return new RealUncertainty(out.asSlice(0, length * D.byteSize()).toArray(D), outStd.asSlice(0, deviations * D.byteSize()).toArray(D));
        }
    }

    /** Transform values and independent output uncertainties.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code ifhtU(new double[] {1, 2, 3, 4}, new double[] {0.1}, 0.0, 0.25, 0.0, 0.0)}.
     * @param a input samples; not null
     * @param stdDev one standard uncertainty per sample, in sample units
     * @param mu kernel order
     * @param dln step in natural log units
     * @param offset shift in natural log units
     * @param bias power-law bias
     * @return transform values and independent output uncertainties.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_ifht_u")
    public static RealUncertainty ifhtU(double[] a, double[] stdDev, double mu, double dln, double offset, double bias) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, D, length);
            int deviations = length;
            MemorySegment outStd = buffer(arena, D, deviations);
            MemorySegment aSegment = input(arena, a);
            MemorySegment stdDevSegment = input(arena, stdDev);
            long scratchLength = a.length == 0 ? 0 : fhtUScratchLen(a.length);
            MemorySegment scratch = buffer(arena, Z, scratchLength);
            call(arena, "ifht_u", new MemoryLayout[] {ADDRESS, SIZE, ADDRESS, SIZE, D, D, D, D, ADDRESS, SIZE, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), stdDevSegment, size(stdDev.length), mu, dln, offset, bias, out, size(length), outStd, size(deviations), scratch, size(scratchLength));
            return new RealUncertainty(out.asSlice(0, length * D.byteSize()).toArray(D), outStd.asSlice(0, deviations * D.byteSize()).toArray(D));
        }
    }

    /** Transform values and independent output uncertainties.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code sphericalBesselU(new double[] {1, 2, 3, 4}, new double[] {0.1}, 0.0, 0.25, 0.0, 0.0)}.
     * @param a input samples; not null
     * @param stdDev one standard uncertainty per sample, in sample units
     * @param mu kernel order
     * @param dln step in natural log units
     * @param offset shift in natural log units
     * @param bias power-law bias
     * @return transform values and independent output uncertainties.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_spherical_bessel_u")
    public static RealUncertainty sphericalBesselU(double[] a, double[] stdDev, double mu, double dln, double offset, double bias) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, D, length);
            int deviations = length;
            MemorySegment outStd = buffer(arena, D, deviations);
            MemorySegment aSegment = input(arena, a);
            MemorySegment stdDevSegment = input(arena, stdDev);
            long scratchLength = a.length == 0 ? 0 : fhtUScratchLen(a.length);
            MemorySegment scratch = buffer(arena, Z, scratchLength);
            call(arena, "spherical_bessel_u", new MemoryLayout[] {ADDRESS, SIZE, ADDRESS, SIZE, D, D, D, D, ADDRESS, SIZE, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), stdDevSegment, size(stdDev.length), mu, dln, offset, bias, out, size(length), outStd, size(deviations), scratch, size(scratchLength));
            return new RealUncertainty(out.asSlice(0, length * D.byteSize()).toArray(D), outStd.asSlice(0, deviations * D.byteSize()).toArray(D));
        }
    }

    /** Transform values and independent output uncertainties.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code isphericalBesselU(new double[] {1, 2, 3, 4}, new double[] {0.1}, 0.0, 0.25, 0.0, 0.0)}.
     * @param a input samples; not null
     * @param stdDev one standard uncertainty per sample, in sample units
     * @param mu kernel order
     * @param dln step in natural log units
     * @param offset shift in natural log units
     * @param bias power-law bias
     * @return transform values and independent output uncertainties.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_ispherical_bessel_u")
    public static RealUncertainty isphericalBesselU(double[] a, double[] stdDev, double mu, double dln, double offset, double bias) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, D, length);
            int deviations = length;
            MemorySegment outStd = buffer(arena, D, deviations);
            MemorySegment aSegment = input(arena, a);
            MemorySegment stdDevSegment = input(arena, stdDev);
            long scratchLength = a.length == 0 ? 0 : fhtUScratchLen(a.length);
            MemorySegment scratch = buffer(arena, Z, scratchLength);
            call(arena, "ispherical_bessel_u", new MemoryLayout[] {ADDRESS, SIZE, ADDRESS, SIZE, D, D, D, D, ADDRESS, SIZE, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), stdDevSegment, size(stdDev.length), mu, dln, offset, bias, out, size(length), outStd, size(deviations), scratch, size(scratchLength));
            return new RealUncertainty(out.asSlice(0, length * D.byteSize()).toArray(D), outStd.asSlice(0, deviations * D.byteSize()).toArray(D));
        }
    }

    /** Mellin sum of real log-grid samples, in sample units.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code mellin(new double[] {1, 2, 3, 4}, 0.25, 0.0)}.
     * @param a input samples; not null
     * @param dln step in natural log units
     * @param c dimensionless Mellin exponent
     * @return mellin sum of real log-grid samples, in sample units.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_mellin")
    public static Complex[] mellin(double[] a, double dln, double c) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, Z, length);
            MemorySegment aSegment = input(arena, a);
            long scratchLength = a.length == 0 ? 0 : mellinScratchLen(a.length);
            MemorySegment scratch = buffer(arena, Z, scratchLength);
            call(arena, "mellin", new MemoryLayout[] {ADDRESS, SIZE, D, D, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), dln, c, out, size(length), scratch, size(scratchLength));
            return complex(out, length);
        }
    }

    /** Transform values and independent output uncertainties.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code mellinU(new double[] {1, 2, 3, 4}, new double[] {0.1}, 0.25, 0.0)}.
     * @param a input samples; not null
     * @param stdDev one standard uncertainty per sample, in sample units
     * @param dln step in natural log units
     * @param c dimensionless Mellin exponent
     * @return transform values and independent output uncertainties.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_mellin_u")
    public static MellinUncertainty mellinU(double[] a, double[] stdDev, double dln, double c) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, Z, length);
            int deviations = Math.multiplyExact(length, 3);
            MemorySegment outStd = buffer(arena, D, deviations);
            MemorySegment aSegment = input(arena, a);
            MemorySegment stdDevSegment = input(arena, stdDev);
            long scratchLength = a.length == 0 ? 0 : mellinScratchLen(a.length);
            MemorySegment scratch = buffer(arena, Z, scratchLength);
            call(arena, "mellin_u", new MemoryLayout[] {ADDRESS, SIZE, ADDRESS, SIZE, D, D, ADDRESS, SIZE, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), stdDevSegment, size(stdDev.length), dln, c, out, size(length), outStd, size(deviations), scratch, size(scratchLength));
            return new MellinUncertainty(complex(out, length), outStd.asSlice(0, deviations * D.byteSize()).toArray(D));
        }
    }

    /** Inverse Mellin sum, returning real samples in sample units.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code inverseMellin(new Complex[] {new Complex(1, 0), new Complex(1, 0), new Complex(1, 0), new Complex(1, 0)}, 0.25, 0.0)}.
     * @param a input samples; not null
     * @param dln step in natural log units
     * @param c dimensionless Mellin exponent
     * @return inverse Mellin sum, returning real samples in sample units.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_inverse_mellin")
    public static double[] inverseMellin(Complex[] a, double dln, double c) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, D, length);
            MemorySegment aSegment = input(arena, a);
            long scratchLength = a.length == 0 ? 0 : mellinScratchLen(a.length);
            MemorySegment scratch = buffer(arena, Z, scratchLength);
            call(arena, "inverse_mellin", new MemoryLayout[] {ADDRESS, SIZE, D, D, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), dln, c, out, size(length), scratch, size(scratchLength));
            return out.asSlice(0, length * D.byteSize()).toArray(D);
        }
    }

    /** Amplitude and phase standard uncertainties, in sample units and radians.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code amplitudePhaseStd(3.0, 4.0, 0.01, 0.01, 0.0)}.
     * @param re re value
     * @param im im value
     * @param varRe var re value
     * @param varIm var im value
     * @param cov cov value
     * @return amplitude and phase standard uncertainties, in sample units and radians.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_amplitude_phase_std")
    public static double[] amplitudePhaseStd(double re, double im, double varRe, double varIm, double cov) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 2;
            MemorySegment out = buffer(arena, D, length);
            call(arena, "amplitude_phase_std", new MemoryLayout[] {D, D, D, D, D, ADDRESS},
                    re, im, varRe, varIm, cov, out);
            return out.asSlice(0, length * D.byteSize()).toArray(D);
        }
    }

    /** Complex scratch item count.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code mellinScratchLenF32(4)}.
     * @param n number of points; nonnegative
     * @return complex scratch item count.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_mellin_scratch_len_f32")
    public static long mellinScratchLenF32(long n) {
        size(n);
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, SIZE, length);
            call(arena, "mellin_scratch_len_f32", new MemoryLayout[] {SIZE, ADDRESS},
                    size(n), out);
            return readSize(out);
        }
    }

    /** Complex scratch item count.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code fhtUScratchLenF32(4)}.
     * @param n number of points; nonnegative
     * @return complex scratch item count.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_fht_u_scratch_len_f32")
    public static long fhtUScratchLenF32(long n) {
        size(n);
        try (Arena arena = Arena.ofConfined()) {
            int length = 1;
            MemorySegment out = buffer(arena, SIZE, length);
            call(arena, "fht_u_scratch_len_f32", new MemoryLayout[] {SIZE, ADDRESS},
                    size(n), out);
            return readSize(out);
        }
    }

    /** Transform values and independent output uncertainties.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code fhtU(new float[] {1, 2, 3, 4}, new float[] {0.1f}, 0.0f, 0.25f, 0.0f, 0.0f)}.
     * @param a input samples; not null
     * @param stdDev one standard uncertainty per sample, in sample units
     * @param mu kernel order
     * @param dln step in natural log units
     * @param offset shift in natural log units
     * @param bias power-law bias
     * @return transform values and independent output uncertainties.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_fht_u_f32")
    public static RealUncertaintyF32 fhtU(float[] a, float[] stdDev, float mu, float dln, float offset, float bias) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, F, length);
            int deviations = length;
            MemorySegment outStd = buffer(arena, F, deviations);
            MemorySegment aSegment = input(arena, a);
            MemorySegment stdDevSegment = input(arena, stdDev);
            long scratchLength = a.length == 0 ? 0 : fhtUScratchLenF32(a.length);
            MemorySegment scratch = buffer(arena, ZF, scratchLength);
            call(arena, "fht_u_f32", new MemoryLayout[] {ADDRESS, SIZE, ADDRESS, SIZE, F, F, F, F, ADDRESS, SIZE, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), stdDevSegment, size(stdDev.length), mu, dln, offset, bias, out, size(length), outStd, size(deviations), scratch, size(scratchLength));
            return new RealUncertaintyF32(out.asSlice(0, length * F.byteSize()).toArray(F), outStd.asSlice(0, deviations * F.byteSize()).toArray(F));
        }
    }

    /** Transform values and independent output uncertainties.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code ifhtU(new float[] {1, 2, 3, 4}, new float[] {0.1f}, 0.0f, 0.25f, 0.0f, 0.0f)}.
     * @param a input samples; not null
     * @param stdDev one standard uncertainty per sample, in sample units
     * @param mu kernel order
     * @param dln step in natural log units
     * @param offset shift in natural log units
     * @param bias power-law bias
     * @return transform values and independent output uncertainties.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_ifht_u_f32")
    public static RealUncertaintyF32 ifhtU(float[] a, float[] stdDev, float mu, float dln, float offset, float bias) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, F, length);
            int deviations = length;
            MemorySegment outStd = buffer(arena, F, deviations);
            MemorySegment aSegment = input(arena, a);
            MemorySegment stdDevSegment = input(arena, stdDev);
            long scratchLength = a.length == 0 ? 0 : fhtUScratchLenF32(a.length);
            MemorySegment scratch = buffer(arena, ZF, scratchLength);
            call(arena, "ifht_u_f32", new MemoryLayout[] {ADDRESS, SIZE, ADDRESS, SIZE, F, F, F, F, ADDRESS, SIZE, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), stdDevSegment, size(stdDev.length), mu, dln, offset, bias, out, size(length), outStd, size(deviations), scratch, size(scratchLength));
            return new RealUncertaintyF32(out.asSlice(0, length * F.byteSize()).toArray(F), outStd.asSlice(0, deviations * F.byteSize()).toArray(F));
        }
    }

    /** Transform values and independent output uncertainties.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code sphericalBesselU(new float[] {1, 2, 3, 4}, new float[] {0.1f}, 0.0f, 0.25f, 0.0f, 0.0f)}.
     * @param a input samples; not null
     * @param stdDev one standard uncertainty per sample, in sample units
     * @param mu kernel order
     * @param dln step in natural log units
     * @param offset shift in natural log units
     * @param bias power-law bias
     * @return transform values and independent output uncertainties.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_spherical_bessel_u_f32")
    public static RealUncertaintyF32 sphericalBesselU(float[] a, float[] stdDev, float mu, float dln, float offset, float bias) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, F, length);
            int deviations = length;
            MemorySegment outStd = buffer(arena, F, deviations);
            MemorySegment aSegment = input(arena, a);
            MemorySegment stdDevSegment = input(arena, stdDev);
            long scratchLength = a.length == 0 ? 0 : fhtUScratchLenF32(a.length);
            MemorySegment scratch = buffer(arena, ZF, scratchLength);
            call(arena, "spherical_bessel_u_f32", new MemoryLayout[] {ADDRESS, SIZE, ADDRESS, SIZE, F, F, F, F, ADDRESS, SIZE, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), stdDevSegment, size(stdDev.length), mu, dln, offset, bias, out, size(length), outStd, size(deviations), scratch, size(scratchLength));
            return new RealUncertaintyF32(out.asSlice(0, length * F.byteSize()).toArray(F), outStd.asSlice(0, deviations * F.byteSize()).toArray(F));
        }
    }

    /** Transform values and independent output uncertainties.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code isphericalBesselU(new float[] {1, 2, 3, 4}, new float[] {0.1f}, 0.0f, 0.25f, 0.0f, 0.0f)}.
     * @param a input samples; not null
     * @param stdDev one standard uncertainty per sample, in sample units
     * @param mu kernel order
     * @param dln step in natural log units
     * @param offset shift in natural log units
     * @param bias power-law bias
     * @return transform values and independent output uncertainties.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_ispherical_bessel_u_f32")
    public static RealUncertaintyF32 isphericalBesselU(float[] a, float[] stdDev, float mu, float dln, float offset, float bias) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, F, length);
            int deviations = length;
            MemorySegment outStd = buffer(arena, F, deviations);
            MemorySegment aSegment = input(arena, a);
            MemorySegment stdDevSegment = input(arena, stdDev);
            long scratchLength = a.length == 0 ? 0 : fhtUScratchLenF32(a.length);
            MemorySegment scratch = buffer(arena, ZF, scratchLength);
            call(arena, "ispherical_bessel_u_f32", new MemoryLayout[] {ADDRESS, SIZE, ADDRESS, SIZE, F, F, F, F, ADDRESS, SIZE, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), stdDevSegment, size(stdDev.length), mu, dln, offset, bias, out, size(length), outStd, size(deviations), scratch, size(scratchLength));
            return new RealUncertaintyF32(out.asSlice(0, length * F.byteSize()).toArray(F), outStd.asSlice(0, deviations * F.byteSize()).toArray(F));
        }
    }

    /** Mellin sum of real log-grid samples, in sample units.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code mellin(new float[] {1, 2, 3, 4}, 0.25f, 0.0f)}.
     * @param a input samples; not null
     * @param dln step in natural log units
     * @param c dimensionless Mellin exponent
     * @return mellin sum of real log-grid samples, in sample units.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_mellin_f32")
    public static ComplexF32[] mellin(float[] a, float dln, float c) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, ZF, length);
            MemorySegment aSegment = input(arena, a);
            long scratchLength = a.length == 0 ? 0 : mellinScratchLenF32(a.length);
            MemorySegment scratch = buffer(arena, ZF, scratchLength);
            call(arena, "mellin_f32", new MemoryLayout[] {ADDRESS, SIZE, F, F, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), dln, c, out, size(length), scratch, size(scratchLength));
            return complexF32(out, length);
        }
    }

    /** Transform values and independent output uncertainties.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code mellinU(new float[] {1, 2, 3, 4}, new float[] {0.1f}, 0.25f, 0.0f)}.
     * @param a input samples; not null
     * @param stdDev one standard uncertainty per sample, in sample units
     * @param dln step in natural log units
     * @param c dimensionless Mellin exponent
     * @return transform values and independent output uncertainties.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_mellin_u_f32")
    public static MellinUncertaintyF32 mellinU(float[] a, float[] stdDev, float dln, float c) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, ZF, length);
            int deviations = Math.multiplyExact(length, 3);
            MemorySegment outStd = buffer(arena, F, deviations);
            MemorySegment aSegment = input(arena, a);
            MemorySegment stdDevSegment = input(arena, stdDev);
            long scratchLength = a.length == 0 ? 0 : mellinScratchLenF32(a.length);
            MemorySegment scratch = buffer(arena, ZF, scratchLength);
            call(arena, "mellin_u_f32", new MemoryLayout[] {ADDRESS, SIZE, ADDRESS, SIZE, F, F, ADDRESS, SIZE, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), stdDevSegment, size(stdDev.length), dln, c, out, size(length), outStd, size(deviations), scratch, size(scratchLength));
            return new MellinUncertaintyF32(complexF32(out, length), outStd.asSlice(0, deviations * F.byteSize()).toArray(F));
        }
    }

    /** Inverse Mellin sum, returning real samples in sample units.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code inverseMellin(new ComplexF32[] {new ComplexF32(1, 0), new ComplexF32(1, 0), new ComplexF32(1, 0), new ComplexF32(1, 0)}, 0.25f, 0.0f)}.
     * @param a input samples; not null
     * @param dln step in natural log units
     * @param c dimensionless Mellin exponent
     * @return inverse Mellin sum, returning real samples in sample units.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_inverse_mellin_f32")
    public static float[] inverseMellin(ComplexF32[] a, float dln, float c) {
        try (Arena arena = Arena.ofConfined()) {
            int length = a.length;
            MemorySegment out = buffer(arena, F, length);
            MemorySegment aSegment = input(arena, a);
            long scratchLength = a.length == 0 ? 0 : mellinScratchLenF32(a.length);
            MemorySegment scratch = buffer(arena, ZF, scratchLength);
            call(arena, "inverse_mellin_f32", new MemoryLayout[] {ADDRESS, SIZE, F, F, ADDRESS, SIZE, ADDRESS, SIZE},
                    aSegment, size(a.length), dln, c, out, size(length), scratch, size(scratchLength));
            return out.asSlice(0, length * F.byteSize()).toArray(F);
        }
    }

    /** Amplitude and phase standard uncertainties, in sample units and radians.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code amplitudePhaseStd(3.0f, 4.0f, 0.01f, 0.01f, 0.0f)}.
     * @param re re value
     * @param im im value
     * @param varRe var re value
     * @param varIm var im value
     * @param cov cov value
     * @return amplitude and phase standard uncertainties, in sample units and radians.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_amplitude_phase_std_f32")
    public static float[] amplitudePhaseStd(float re, float im, float varRe, float varIm, float cov) {
        try (Arena arena = Arena.ofConfined()) {
            int length = 2;
            MemorySegment out = buffer(arena, F, length);
            call(arena, "amplitude_phase_std_f32", new MemoryLayout[] {F, F, F, F, F, ADDRESS},
                    re, im, varRe, varIm, cov, out);
            return out.asSlice(0, length * F.byteSize()).toArray(F);
        }
    }

    /** Ogata sample positions, in reciprocal k units.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code hankelOgataNodes(0, 1.0, 4, 0.05)}.
     * @param nu nonnegative integer Bessel order
     * @param k positive wave number, in inverse coordinate units
     * @param n number of points; nonnegative
     * @param h positive dimensionless quadrature step
     * @return ogata sample positions, in reciprocal k units.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_hankel_ogata_nodes")
    public static double[] hankelOgataNodes(int nu, double k, long n, double h) {
        count(n);
        try (Arena arena = Arena.ofConfined()) {
            int length = count(n);
            MemorySegment out = buffer(arena, D, length);
            call(arena, "hankel_ogata_nodes", new MemoryLayout[] {I, D, SIZE, D, ADDRESS, SIZE},
                    nu, k, size(n), h, out, size(length));
            return out.asSlice(0, length * D.byteSize()).toArray(D);
        }
    }

    /** Ogata integral and truncation estimate, in sample times squared coordinate units.
     * Grid step, bias, order and offset are dimensionless.
     * Example: {@code hankelOgata(new double[] {1, 2, 3, 4}, 0, 1.0, 4, 0.05)}.
     * @param a input samples; not null
     * @param nu nonnegative integer Bessel order
     * @param k positive wave number, in inverse coordinate units
     * @param n number of points; nonnegative
     * @param h positive dimensionless quadrature step
     * @return ogata integral and truncation estimate, in sample times squared coordinate units.
     * @throws FftlogException if the C library rejects an input or a size cannot fit
     */
    @NativeFunction("rm_fftlog_hankel_ogata")
    public static double[] hankelOgata(double[] a, int nu, double k, long n, double h) {
        count(n);
        try (Arena arena = Arena.ofConfined()) {
            int length = 2;
            MemorySegment out = buffer(arena, D, length);
            MemorySegment aSegment = input(arena, a);
            call(arena, "hankel_ogata", new MemoryLayout[] {ADDRESS, SIZE, I, D, SIZE, D, ADDRESS, SIZE},
                    aSegment, size(a.length), nu, k, size(n), h, out, size(length));
            return out.asSlice(0, length * D.byteSize()).toArray(D);
        }
    }

    /** A real function of a coordinate. */
    @FunctionalInterface
    public interface Integrand {
        /** Evaluate one node.
         * @param x coordinate in reciprocal k units
         * @return function value at x
         */
        double evaluate(double x);
    }

    /** Integrate a Java function with Ogata quadrature.
     * The function runs before the native solve. Its exception is rethrown unchanged.
     * Example: {@code hankelOgata(x -> Math.exp(-x*x/2), 0, 1.0, 2000, 0.005)}.
     * @param function integrand; must be finite at every node
     * @param nu nonnegative integer order
     * @param k positive wave number in inverse coordinate units
     * @param n positive term count
     * @param h positive dimensionless quadrature step
     * @return integral and truncation estimate, in function times squared coordinate units
     * @throws FftlogException if the C library rejects an input
     */
    public static double[] hankelOgata(Integrand function, int nu, double k, long n, double h) {
        double[] nodes = hankelOgataNodes(nu, k, n, h);
        double[] samples = new double[nodes.length];
        for (int i = 0; i < nodes.length; i++) {
            samples[i] = function.evaluate(nodes[i]);
        }
        return hankelOgata(samples, nu, k, n, h);
    }
}
