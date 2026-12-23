// Public API of the binding. One method for each function of the C header.
using System;

namespace RiceMath.Fftlog;

/// <summary>Functions of the FFTLog C library.</summary>
public static partial class Fftlog
{
    private static nuint Size(long n)
    {
        if (n < 0)
        {
            throw new FftlogException(FftlogErrorKind.Invalid, "n", "must not be negative");
        }

        return checked((nuint)n);
    }

    private static int Count(long n)
    {
        if (n < 0 || n > int.MaxValue)
        {
            throw new FftlogException(FftlogErrorKind.Overflow, "n", "does not fit in an array");
        }

        return (int)n;
    }

    private static void Check(int status, in Detail detail)
    {
        if (status != 0)
        {
            throw FftlogException.FromStatus(status, detail);
        }
    }

    [NativeFunction("rm_fftlog_ln_gamma")]
    public static Complex LnGamma(Complex z)
    {
        Detail d = default;
        int s = Native.LnGamma(z, out Complex o, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_reciprocal_center")]
    public static double ReciprocalCenter(double center, double offset)
    {
        Detail d = default;
        int s = Native.ReciprocalCenter(center, offset, out double o, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_low_ringing_offset")]
    public static double LowRingingOffset(double mu, double bias, double dln, double initial)
    {
        Detail d = default;
        int s = Native.LowRingingOffset(mu, bias, dln, initial, out double o, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_fht_scratch_len")]
    public static long FhtScratchLen(long n)
    {
        Detail d = default;
        int s = Native.FhtScratchLen(Size(n), out nuint o, ref d);
        Check(s, d);
        return checked((long)o);
    }

    [NativeFunction("rm_fftlog_mellin_scratch_len")]
    public static long MellinScratchLen(long n)
    {
        Detail d = default;
        int s = Native.MellinScratchLen(Size(n), out nuint o, ref d);
        Check(s, d);
        return checked((long)o);
    }

    [NativeFunction("rm_fftlog_fht_u_scratch_len")]
    public static long FhtUScratchLen(long n)
    {
        Detail d = default;
        int s = Native.FhtUScratchLen(Size(n), out nuint o, ref d);
        Check(s, d);
        return checked((long)o);
    }

    [NativeFunction("rm_fftlog_new")]
    public static Complex NewComplex(double re, double im)
    {
        Detail d = default;
        int s = Native.New(re, im, out Complex o, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_from_f64")]
    public static double FromF64(double v)
    {
        Detail d = default;
        int s = Native.FromF64(v, out double o, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_to_f64")]
    public static double ToF64(double v)
    {
        Detail d = default;
        int s = Native.ToF64(v, out double o, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_is_finite")]
    public static bool IsFinite(double v)
    {
        Detail d = default;
        int s = Native.IsFinite(v, out int o, ref d);
        Check(s, d);
        return o != 0;
    }

    [NativeFunction("rm_fftlog_ln")]
    public static double Ln(double v)
    {
        Detail d = default;
        int s = Native.Ln(v, out double o, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_atan2")]
    public static double Atan2(double v, double x)
    {
        Detail d = default;
        int s = Native.Atan2(v, x, out double o, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_hypot")]
    public static double Hypot(double v, double y)
    {
        Detail d = default;
        int s = Native.Hypot(v, y, out double o, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_log_grid")]
    public static double[] LogGrid(double center, double dln, int n)
    {
        Detail d = default;
        var o = new double[Count(n)];
        int s = Native.LogGrid(center, dln, o, (nuint)o.Length, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_coefficients")]
    public static Complex[] Coefficients(double mu, double bias, long n, double dln, double offset)
    {
        Detail d = default;
        int len = Count(Size(n) / 2 + 1);
        var o = new Complex[len];
        var w = new Complex[len];
        int s = Native.Coefficients(mu, bias, Size(n), dln, offset, o, (nuint)len, w, (nuint)len, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_fht")]
    public static double[] Fht(ReadOnlySpan<double> a, double mu, double dln, double offset, double bias)
    {
        Detail d = default;
        var o = new double[a.Length];
        var w = new Complex[a.Length == 0 ? 0 : (int)FhtScratchLen(a.Length)];
        int s = Native.Fht(a, (nuint)a.Length, mu, dln, offset, bias, o, (nuint)o.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_ifht")]
    public static double[] Ifht(ReadOnlySpan<double> a, double mu, double dln, double offset, double bias)
    {
        Detail d = default;
        var o = new double[a.Length];
        var w = new Complex[a.Length == 0 ? 0 : (int)FhtScratchLen(a.Length)];
        int s = Native.Ifht(a, (nuint)a.Length, mu, dln, offset, bias, o, (nuint)o.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_spherical_bessel")]
    public static double[] SphericalBessel(ReadOnlySpan<double> a, double mu, double dln, double offset, double bias)
    {
        Detail d = default;
        var o = new double[a.Length];
        var w = new Complex[a.Length == 0 ? 0 : (int)FhtScratchLen(a.Length)];
        int s = Native.SphericalBessel(a, (nuint)a.Length, mu, dln, offset, bias, o, (nuint)o.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_ispherical_bessel")]
    public static double[] IsphericalBessel(ReadOnlySpan<double> a, double mu, double dln, double offset, double bias)
    {
        Detail d = default;
        var o = new double[a.Length];
        var w = new Complex[a.Length == 0 ? 0 : (int)FhtScratchLen(a.Length)];
        int s = Native.IsphericalBessel(a, (nuint)a.Length, mu, dln, offset, bias, o, (nuint)o.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_fht_u")]
    public static RealUncertainty FhtU(ReadOnlySpan<double> a, ReadOnlySpan<double> stdDev, double mu, double dln, double offset, double bias)
    {
        Detail d = default;
        var o = new double[a.Length];
        var e = new double[a.Length];
        var w = new Complex[a.Length == 0 ? 0 : (int)FhtUScratchLen(a.Length)];
        int s = Native.FhtU(a, (nuint)a.Length, stdDev, (nuint)stdDev.Length, mu, dln, offset, bias, o, (nuint)o.Length, e, (nuint)e.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return new RealUncertainty(o, e);
    }

    [NativeFunction("rm_fftlog_ifht_u")]
    public static RealUncertainty IfhtU(ReadOnlySpan<double> a, ReadOnlySpan<double> stdDev, double mu, double dln, double offset, double bias)
    {
        Detail d = default;
        var o = new double[a.Length];
        var e = new double[a.Length];
        var w = new Complex[a.Length == 0 ? 0 : (int)FhtUScratchLen(a.Length)];
        int s = Native.IfhtU(a, (nuint)a.Length, stdDev, (nuint)stdDev.Length, mu, dln, offset, bias, o, (nuint)o.Length, e, (nuint)e.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return new RealUncertainty(o, e);
    }

    [NativeFunction("rm_fftlog_spherical_bessel_u")]
    public static RealUncertainty SphericalBesselU(ReadOnlySpan<double> a, ReadOnlySpan<double> stdDev, double mu, double dln, double offset, double bias)
    {
        Detail d = default;
        var o = new double[a.Length];
        var e = new double[a.Length];
        var w = new Complex[a.Length == 0 ? 0 : (int)FhtUScratchLen(a.Length)];
        int s = Native.SphericalBesselU(a, (nuint)a.Length, stdDev, (nuint)stdDev.Length, mu, dln, offset, bias, o, (nuint)o.Length, e, (nuint)e.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return new RealUncertainty(o, e);
    }

    [NativeFunction("rm_fftlog_ispherical_bessel_u")]
    public static RealUncertainty IsphericalBesselU(ReadOnlySpan<double> a, ReadOnlySpan<double> stdDev, double mu, double dln, double offset, double bias)
    {
        Detail d = default;
        var o = new double[a.Length];
        var e = new double[a.Length];
        var w = new Complex[a.Length == 0 ? 0 : (int)FhtUScratchLen(a.Length)];
        int s = Native.IsphericalBesselU(a, (nuint)a.Length, stdDev, (nuint)stdDev.Length, mu, dln, offset, bias, o, (nuint)o.Length, e, (nuint)e.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return new RealUncertainty(o, e);
    }

    [NativeFunction("rm_fftlog_mellin")]
    public static Complex[] Mellin(ReadOnlySpan<double> a, double dln, double c)
    {
        Detail d = default;
        var o = new Complex[a.Length];
        var w = new Complex[a.Length == 0 ? 0 : (int)MellinScratchLen(a.Length)];
        int s = Native.Mellin(a, (nuint)a.Length, dln, c, o, (nuint)o.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_mellin_u")]
    public static MellinUncertainty MellinU(ReadOnlySpan<double> a, ReadOnlySpan<double> stdDev, double dln, double c)
    {
        Detail d = default;
        var o = new Complex[a.Length];
        var e = new double[checked(a.Length * 3)];
        var w = new Complex[a.Length == 0 ? 0 : (int)MellinScratchLen(a.Length)];
        int s = Native.MellinU(a, (nuint)a.Length, stdDev, (nuint)stdDev.Length, dln, c, o, (nuint)o.Length, e, (nuint)e.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return new MellinUncertainty(o, e);
    }

    [NativeFunction("rm_fftlog_inverse_mellin")]
    public static double[] InverseMellin(ReadOnlySpan<Complex> a, double dln, double c)
    {
        Detail d = default;
        var o = new double[a.Length];
        var w = new Complex[a.Length == 0 ? 0 : (int)MellinScratchLen(a.Length)];
        int s = Native.InverseMellin(a, (nuint)a.Length, dln, c, o, (nuint)o.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_amplitude_phase_std")]
    public static AmplitudePhaseStd AmplitudePhaseStd(double re, double im, double varRe, double varIm, double cov)
    {
        Detail d = default;
        var o = new double[2];
        int s = Native.AmplitudePhaseStd(re, im, varRe, varIm, cov, o, ref d);
        Check(s, d);
        return new AmplitudePhaseStd(o[0], o[1]);
    }

    [NativeFunction("rm_fftlog_ln_gamma_f32")]
    public static ComplexF32 LnGamma(ComplexF32 z)
    {
        Detail d = default;
        int s = Native.LnGammaF32(z, out ComplexF32 o, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_reciprocal_center_f32")]
    public static float ReciprocalCenter(float center, float offset)
    {
        Detail d = default;
        int s = Native.ReciprocalCenterF32(center, offset, out float o, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_low_ringing_offset_f32")]
    public static float LowRingingOffset(float mu, float bias, float dln, float initial)
    {
        Detail d = default;
        int s = Native.LowRingingOffsetF32(mu, bias, dln, initial, out float o, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_fht_scratch_len_f32")]
    public static long FhtScratchLenF32(long n)
    {
        Detail d = default;
        int s = Native.FhtScratchLenF32(Size(n), out nuint o, ref d);
        Check(s, d);
        return checked((long)o);
    }

    [NativeFunction("rm_fftlog_mellin_scratch_len_f32")]
    public static long MellinScratchLenF32(long n)
    {
        Detail d = default;
        int s = Native.MellinScratchLenF32(Size(n), out nuint o, ref d);
        Check(s, d);
        return checked((long)o);
    }

    [NativeFunction("rm_fftlog_fht_u_scratch_len_f32")]
    public static long FhtUScratchLenF32(long n)
    {
        Detail d = default;
        int s = Native.FhtUScratchLenF32(Size(n), out nuint o, ref d);
        Check(s, d);
        return checked((long)o);
    }

    [NativeFunction("rm_fftlog_new_f32")]
    public static ComplexF32 NewComplex(float re, float im)
    {
        Detail d = default;
        int s = Native.NewF32(re, im, out ComplexF32 o, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_from_f64_f32")]
    public static float FromF64F32(double v)
    {
        Detail d = default;
        int s = Native.FromF64F32(v, out float o, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_to_f64_f32")]
    public static double ToF64(float v)
    {
        Detail d = default;
        int s = Native.ToF64F32(v, out double o, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_is_finite_f32")]
    public static bool IsFinite(float v)
    {
        Detail d = default;
        int s = Native.IsFiniteF32(v, out int o, ref d);
        Check(s, d);
        return o != 0;
    }

    [NativeFunction("rm_fftlog_ln_f32")]
    public static float Ln(float v)
    {
        Detail d = default;
        int s = Native.LnF32(v, out float o, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_atan2_f32")]
    public static float Atan2(float v, float x)
    {
        Detail d = default;
        int s = Native.Atan2F32(v, x, out float o, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_hypot_f32")]
    public static float Hypot(float v, float y)
    {
        Detail d = default;
        int s = Native.HypotF32(v, y, out float o, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_log_grid_f32")]
    public static float[] LogGrid(float center, float dln, int n)
    {
        Detail d = default;
        var o = new float[Count(n)];
        int s = Native.LogGridF32(center, dln, o, (nuint)o.Length, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_coefficients_f32")]
    public static ComplexF32[] Coefficients(float mu, float bias, long n, float dln, float offset)
    {
        Detail d = default;
        int len = Count(Size(n) / 2 + 1);
        var o = new ComplexF32[len];
        var w = new ComplexF32[len];
        int s = Native.CoefficientsF32(mu, bias, Size(n), dln, offset, o, (nuint)len, w, (nuint)len, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_fht_f32")]
    public static float[] Fht(ReadOnlySpan<float> a, float mu, float dln, float offset, float bias)
    {
        Detail d = default;
        var o = new float[a.Length];
        var w = new ComplexF32[a.Length == 0 ? 0 : (int)FhtScratchLenF32(a.Length)];
        int s = Native.FhtF32(a, (nuint)a.Length, mu, dln, offset, bias, o, (nuint)o.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_ifht_f32")]
    public static float[] Ifht(ReadOnlySpan<float> a, float mu, float dln, float offset, float bias)
    {
        Detail d = default;
        var o = new float[a.Length];
        var w = new ComplexF32[a.Length == 0 ? 0 : (int)FhtScratchLenF32(a.Length)];
        int s = Native.IfhtF32(a, (nuint)a.Length, mu, dln, offset, bias, o, (nuint)o.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_spherical_bessel_f32")]
    public static float[] SphericalBessel(ReadOnlySpan<float> a, float mu, float dln, float offset, float bias)
    {
        Detail d = default;
        var o = new float[a.Length];
        var w = new ComplexF32[a.Length == 0 ? 0 : (int)FhtScratchLenF32(a.Length)];
        int s = Native.SphericalBesselF32(a, (nuint)a.Length, mu, dln, offset, bias, o, (nuint)o.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_ispherical_bessel_f32")]
    public static float[] IsphericalBessel(ReadOnlySpan<float> a, float mu, float dln, float offset, float bias)
    {
        Detail d = default;
        var o = new float[a.Length];
        var w = new ComplexF32[a.Length == 0 ? 0 : (int)FhtScratchLenF32(a.Length)];
        int s = Native.IsphericalBesselF32(a, (nuint)a.Length, mu, dln, offset, bias, o, (nuint)o.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_fht_u_f32")]
    public static RealUncertaintyF32 FhtU(ReadOnlySpan<float> a, ReadOnlySpan<float> stdDev, float mu, float dln, float offset, float bias)
    {
        Detail d = default;
        var o = new float[a.Length];
        var e = new float[a.Length];
        var w = new ComplexF32[a.Length == 0 ? 0 : (int)FhtUScratchLenF32(a.Length)];
        int s = Native.FhtUF32(a, (nuint)a.Length, stdDev, (nuint)stdDev.Length, mu, dln, offset, bias, o, (nuint)o.Length, e, (nuint)e.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return new RealUncertaintyF32(o, e);
    }

    [NativeFunction("rm_fftlog_ifht_u_f32")]
    public static RealUncertaintyF32 IfhtU(ReadOnlySpan<float> a, ReadOnlySpan<float> stdDev, float mu, float dln, float offset, float bias)
    {
        Detail d = default;
        var o = new float[a.Length];
        var e = new float[a.Length];
        var w = new ComplexF32[a.Length == 0 ? 0 : (int)FhtUScratchLenF32(a.Length)];
        int s = Native.IfhtUF32(a, (nuint)a.Length, stdDev, (nuint)stdDev.Length, mu, dln, offset, bias, o, (nuint)o.Length, e, (nuint)e.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return new RealUncertaintyF32(o, e);
    }

    [NativeFunction("rm_fftlog_spherical_bessel_u_f32")]
    public static RealUncertaintyF32 SphericalBesselU(ReadOnlySpan<float> a, ReadOnlySpan<float> stdDev, float mu, float dln, float offset, float bias)
    {
        Detail d = default;
        var o = new float[a.Length];
        var e = new float[a.Length];
        var w = new ComplexF32[a.Length == 0 ? 0 : (int)FhtUScratchLenF32(a.Length)];
        int s = Native.SphericalBesselUF32(a, (nuint)a.Length, stdDev, (nuint)stdDev.Length, mu, dln, offset, bias, o, (nuint)o.Length, e, (nuint)e.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return new RealUncertaintyF32(o, e);
    }

    [NativeFunction("rm_fftlog_ispherical_bessel_u_f32")]
    public static RealUncertaintyF32 IsphericalBesselU(ReadOnlySpan<float> a, ReadOnlySpan<float> stdDev, float mu, float dln, float offset, float bias)
    {
        Detail d = default;
        var o = new float[a.Length];
        var e = new float[a.Length];
        var w = new ComplexF32[a.Length == 0 ? 0 : (int)FhtUScratchLenF32(a.Length)];
        int s = Native.IsphericalBesselUF32(a, (nuint)a.Length, stdDev, (nuint)stdDev.Length, mu, dln, offset, bias, o, (nuint)o.Length, e, (nuint)e.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return new RealUncertaintyF32(o, e);
    }

    [NativeFunction("rm_fftlog_mellin_f32")]
    public static ComplexF32[] Mellin(ReadOnlySpan<float> a, float dln, float c)
    {
        Detail d = default;
        var o = new ComplexF32[a.Length];
        var w = new ComplexF32[a.Length == 0 ? 0 : (int)MellinScratchLenF32(a.Length)];
        int s = Native.MellinF32(a, (nuint)a.Length, dln, c, o, (nuint)o.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_mellin_u_f32")]
    public static MellinUncertaintyF32 MellinU(ReadOnlySpan<float> a, ReadOnlySpan<float> stdDev, float dln, float c)
    {
        Detail d = default;
        var o = new ComplexF32[a.Length];
        var e = new float[checked(a.Length * 3)];
        var w = new ComplexF32[a.Length == 0 ? 0 : (int)MellinScratchLenF32(a.Length)];
        int s = Native.MellinUF32(a, (nuint)a.Length, stdDev, (nuint)stdDev.Length, dln, c, o, (nuint)o.Length, e, (nuint)e.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return new MellinUncertaintyF32(o, e);
    }

    [NativeFunction("rm_fftlog_inverse_mellin_f32")]
    public static float[] InverseMellin(ReadOnlySpan<ComplexF32> a, float dln, float c)
    {
        Detail d = default;
        var o = new float[a.Length];
        var w = new ComplexF32[a.Length == 0 ? 0 : (int)MellinScratchLenF32(a.Length)];
        int s = Native.InverseMellinF32(a, (nuint)a.Length, dln, c, o, (nuint)o.Length, w, (nuint)w.Length, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_amplitude_phase_std_f32")]
    public static AmplitudePhaseStdF32 AmplitudePhaseStd(float re, float im, float varRe, float varIm, float cov)
    {
        Detail d = default;
        var o = new float[2];
        int s = Native.AmplitudePhaseStdF32(re, im, varRe, varIm, cov, o, ref d);
        Check(s, d);
        return new AmplitudePhaseStdF32(o[0], o[1]);
    }

    [NativeFunction("rm_fftlog_hankel_ogata_nodes")]
    public static double[] HankelOgataNodes(int nu, double k, long n, double h)
    {
        Detail d = default;
        var o = new double[Count(n)];
        int s = Native.HankelOgataNodes(nu, k, Size(n), h, o, (nuint)o.Length, ref d);
        Check(s, d);
        return o;
    }

    [NativeFunction("rm_fftlog_hankel_ogata")]
    public static OgataResult HankelOgata(ReadOnlySpan<double> a, int nu, double k, long n, double h)
    {
        Detail d = default;
        var o = new double[2];
        int s = Native.HankelOgata(a, (nuint)a.Length, nu, k, Size(n), h, o, (nuint)o.Length, ref d);
        Check(s, d);
        return new OgataResult(o[0], o[1]);
    }

    /// <summary>Integrate a function with Ogata quadrature. The function runs before the C call, so its exception never crosses the C boundary and is thrown unchanged.</summary>
    public static OgataResult HankelOgata(Func<double, double> function, int nu, double k, long n, double h)
    {
        ArgumentNullException.ThrowIfNull(function);
        double[] nodes = HankelOgataNodes(nu, k, n, h);
        var samples = new double[nodes.Length];
        for (int i = 0; i < nodes.Length; i++)
        {
            samples[i] = function(nodes[i]);
        }

        return HankelOgata(samples, nu, k, n, h);
    }
}
