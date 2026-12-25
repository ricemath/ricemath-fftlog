// Generated from capi/include/ricemath_fftlog.h by the layout rules of this binding.
using System;
using System.Runtime.InteropServices;

namespace RiceMath.Fftlog;

internal static partial class Native
{
    internal const string Library = "ricemath_fftlog_capi";

    [LibraryImport(Library, EntryPoint = "rm_fftlog_ln_gamma")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int LnGamma(Complex z, out Complex output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_reciprocal_center")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ReciprocalCenter(double center, double offset, out double output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_low_ringing_offset")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int LowRingingOffset(double mu, double bias, double dln, double initial, out double output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_fht_scratch_len")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FhtScratchLen(nuint n, out nuint output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_new")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int New(double re, double im, out Complex output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_from_f64")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FromF64(double v, out double output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_to_f64")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ToF64(double v, out double output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_is_finite")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int IsFinite(double v, out int output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_ln")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int Ln(double v, out double output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_atan2")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int Atan2(double v, double x, out double output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_hypot")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int Hypot(double v, double y, out double output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_log_grid")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int LogGrid(double center, double dln, Span<double> output, nuint outputLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_coefficients")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int Coefficients(double mu, double bias, nuint n, double dln, double offset, Span<Complex> output, nuint outputLen, Span<Complex> work, nuint workLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_fht")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int Fht(ReadOnlySpan<double> a, nuint aLen, double mu, double dln, double offset, double bias, Span<double> output, nuint outputLen, Span<Complex> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_ifht")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int Ifht(ReadOnlySpan<double> a, nuint aLen, double mu, double dln, double offset, double bias, Span<double> output, nuint outputLen, Span<Complex> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_ln_gamma_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int LnGammaF32(ComplexF32 z, out ComplexF32 output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_reciprocal_center_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ReciprocalCenterF32(float center, float offset, out float output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_low_ringing_offset_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int LowRingingOffsetF32(float mu, float bias, float dln, float initial, out float output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_fht_scratch_len_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FhtScratchLenF32(nuint n, out nuint output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_new_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int NewF32(float re, float im, out ComplexF32 output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_from_f64_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FromF64F32(double v, out float output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_to_f64_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int ToF64F32(float v, out double output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_is_finite_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int IsFiniteF32(float v, out int output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_ln_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int LnF32(float v, out float output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_atan2_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int Atan2F32(float v, float x, out float output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_hypot_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int HypotF32(float v, float y, out float output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_log_grid_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int LogGridF32(float center, float dln, Span<float> output, nuint outputLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_coefficients_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int CoefficientsF32(float mu, float bias, nuint n, float dln, float offset, Span<ComplexF32> output, nuint outputLen, Span<ComplexF32> work, nuint workLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_fht_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FhtF32(ReadOnlySpan<float> a, nuint aLen, float mu, float dln, float offset, float bias, Span<float> output, nuint outputLen, Span<ComplexF32> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_ifht_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int IfhtF32(ReadOnlySpan<float> a, nuint aLen, float mu, float dln, float offset, float bias, Span<float> output, nuint outputLen, Span<ComplexF32> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_spherical_bessel")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int SphericalBessel(ReadOnlySpan<double> a, nuint aLen, double mu, double dln, double offset, double bias, Span<double> output, nuint outputLen, Span<Complex> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_ispherical_bessel")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int IsphericalBessel(ReadOnlySpan<double> a, nuint aLen, double mu, double dln, double offset, double bias, Span<double> output, nuint outputLen, Span<Complex> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_spherical_bessel_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int SphericalBesselF32(ReadOnlySpan<float> a, nuint aLen, float mu, float dln, float offset, float bias, Span<float> output, nuint outputLen, Span<ComplexF32> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_ispherical_bessel_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int IsphericalBesselF32(ReadOnlySpan<float> a, nuint aLen, float mu, float dln, float offset, float bias, Span<float> output, nuint outputLen, Span<ComplexF32> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_mellin_scratch_len")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int MellinScratchLen(nuint n, out nuint output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_fht_u_scratch_len")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FhtUScratchLen(nuint n, out nuint output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_fht_u")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FhtU(ReadOnlySpan<double> a, nuint aLen, ReadOnlySpan<double> stdDev, nuint stdDevLen, double mu, double dln, double offset, double bias, Span<double> output, nuint outputLen, Span<double> outStd, nuint outStdLen, Span<Complex> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_ifht_u")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int IfhtU(ReadOnlySpan<double> a, nuint aLen, ReadOnlySpan<double> stdDev, nuint stdDevLen, double mu, double dln, double offset, double bias, Span<double> output, nuint outputLen, Span<double> outStd, nuint outStdLen, Span<Complex> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_spherical_bessel_u")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int SphericalBesselU(ReadOnlySpan<double> a, nuint aLen, ReadOnlySpan<double> stdDev, nuint stdDevLen, double mu, double dln, double offset, double bias, Span<double> output, nuint outputLen, Span<double> outStd, nuint outStdLen, Span<Complex> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_ispherical_bessel_u")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int IsphericalBesselU(ReadOnlySpan<double> a, nuint aLen, ReadOnlySpan<double> stdDev, nuint stdDevLen, double mu, double dln, double offset, double bias, Span<double> output, nuint outputLen, Span<double> outStd, nuint outStdLen, Span<Complex> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_mellin")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int Mellin(ReadOnlySpan<double> a, nuint aLen, double dln, double c, Span<Complex> output, nuint outputLen, Span<Complex> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_mellin_u")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int MellinU(ReadOnlySpan<double> a, nuint aLen, ReadOnlySpan<double> stdDev, nuint stdDevLen, double dln, double c, Span<Complex> output, nuint outputLen, Span<double> outStd, nuint outStdLen, Span<Complex> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_inverse_mellin")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int InverseMellin(ReadOnlySpan<Complex> a, nuint aLen, double dln, double c, Span<double> output, nuint outputLen, Span<Complex> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_amplitude_phase_std")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int AmplitudePhaseStd(double re, double im, double varRe, double varIm, double cov, Span<double> output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_mellin_scratch_len_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int MellinScratchLenF32(nuint n, out nuint output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_fht_u_scratch_len_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FhtUScratchLenF32(nuint n, out nuint output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_fht_u_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int FhtUF32(ReadOnlySpan<float> a, nuint aLen, ReadOnlySpan<float> stdDev, nuint stdDevLen, float mu, float dln, float offset, float bias, Span<float> output, nuint outputLen, Span<float> outStd, nuint outStdLen, Span<ComplexF32> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_ifht_u_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int IfhtUF32(ReadOnlySpan<float> a, nuint aLen, ReadOnlySpan<float> stdDev, nuint stdDevLen, float mu, float dln, float offset, float bias, Span<float> output, nuint outputLen, Span<float> outStd, nuint outStdLen, Span<ComplexF32> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_spherical_bessel_u_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int SphericalBesselUF32(ReadOnlySpan<float> a, nuint aLen, ReadOnlySpan<float> stdDev, nuint stdDevLen, float mu, float dln, float offset, float bias, Span<float> output, nuint outputLen, Span<float> outStd, nuint outStdLen, Span<ComplexF32> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_ispherical_bessel_u_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int IsphericalBesselUF32(ReadOnlySpan<float> a, nuint aLen, ReadOnlySpan<float> stdDev, nuint stdDevLen, float mu, float dln, float offset, float bias, Span<float> output, nuint outputLen, Span<float> outStd, nuint outStdLen, Span<ComplexF32> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_mellin_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int MellinF32(ReadOnlySpan<float> a, nuint aLen, float dln, float c, Span<ComplexF32> output, nuint outputLen, Span<ComplexF32> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_mellin_u_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int MellinUF32(ReadOnlySpan<float> a, nuint aLen, ReadOnlySpan<float> stdDev, nuint stdDevLen, float dln, float c, Span<ComplexF32> output, nuint outputLen, Span<float> outStd, nuint outStdLen, Span<ComplexF32> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_inverse_mellin_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int InverseMellinF32(ReadOnlySpan<ComplexF32> a, nuint aLen, float dln, float c, Span<float> output, nuint outputLen, Span<ComplexF32> scratch, nuint scratchLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_amplitude_phase_std_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int AmplitudePhaseStdF32(float re, float im, float varRe, float varIm, float cov, Span<float> output, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_hankel_ogata_nodes")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int HankelOgataNodes(int nu, double k, nuint n, double h, Span<double> output, nuint outputLen, ref Detail detail);

    [LibraryImport(Library, EntryPoint = "rm_fftlog_hankel_ogata")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int HankelOgata(ReadOnlySpan<double> a, nuint aLen, int nu, double k, nuint n, double h, Span<double> output, nuint outputLen, ref Detail detail);

}
