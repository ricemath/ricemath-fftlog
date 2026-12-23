using System.Diagnostics.CodeAnalysis;
using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Fftlog;

/// <summary>A complex number in double precision.</summary>
public readonly record struct Complex(double Re, double Im);

/// <summary>A complex number in single precision.</summary>
public readonly record struct ComplexF32(float Re, float Im);

/// <summary>Values and independent standard uncertainties, in double precision.</summary>
public readonly record struct RealUncertainty(double[] Values, double[] StdDev);

/// <summary>Values and independent standard uncertainties, in single precision.</summary>
public readonly record struct RealUncertaintyF32(float[] Values, float[] StdDev);

/// <summary>Mellin values and three numbers per value: variance of re, variance of im, covariance.</summary>
public readonly record struct MellinUncertainty(Complex[] Values, double[] Covariance);

/// <summary>Mellin values and three numbers per value, in single precision.</summary>
public readonly record struct MellinUncertaintyF32(ComplexF32[] Values, float[] Covariance);

/// <summary>Standard uncertainty of the amplitude and of the phase (radians).</summary>
public readonly record struct AmplitudePhaseStd(double Amplitude, double Phase);

/// <summary>Standard uncertainty of the amplitude and of the phase (radians), single precision.</summary>
public readonly record struct AmplitudePhaseStdF32(float Amplitude, float Phase);

/// <summary>The Ogata integral and its truncation estimate.</summary>
public readonly record struct OgataResult(double Value, double Truncation);

/// <summary>The kind of error that the C library reports.</summary>
public enum FftlogErrorKind
{
    /// <summary>An argument breaks a rule.</summary>
    Invalid = 1,

    /// <summary>A buffer has the wrong length.</summary>
    Length = 2,

    /// <summary>A size or result does not fit.</summary>
    Overflow = 3,

    /// <summary>A required address is null.</summary>
    Null = 4,

    /// <summary>An internal failure.</summary>
    Internal = 5,
}

/// <summary>The one exception of this library. It holds the fields of the C error detail.</summary>
public sealed class FftlogException : Exception
{
    /// <summary>Make an error with the fields of the C error detail.</summary>
    public FftlogException(FftlogErrorKind kind, string argument, string reason)
        : base($"{kind}: {argument}: {reason}")
    {
        Kind = kind;
        Argument = argument;
        Reason = reason;
    }

    /// <summary>The error kind.</summary>
    public FftlogErrorKind Kind { get; }

    /// <summary>The name of the argument that failed.</summary>
    public string Argument { get; }

    /// <summary>The rule that the argument broke.</summary>
    public string Reason { get; }

    internal static FftlogException FromStatus(int status, in Detail detail)
    {
        var kind = status is >= 1 and <= 5 ? (FftlogErrorKind)status : FftlogErrorKind.Internal;
        return new FftlogException(kind, Text(detail.Argument), Text(detail.Reason));
    }

    private static string Text(ReadOnlySpan<byte> bytes)
    {
        int end = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? bytes : bytes[..end]);
    }
}

/// <summary>Marks the method that wraps a C function. The tests read it.</summary>
[AttributeUsage(AttributeTargets.Method)]
public sealed class NativeFunctionAttribute(string symbol) : Attribute
{
    /// <summary>The C symbol.</summary>
    public string Symbol { get; } = symbol;
}

[InlineArray(32)]
internal struct Bytes32
{
    private byte element;
}

[InlineArray(80)]
internal struct Bytes80
{
    private byte element;
}

[StructLayout(LayoutKind.Sequential)]
internal struct Detail
{
    public int Kind;
    public Bytes32 ArgumentBytes;
    public Bytes80 ReasonBytes;

    [UnscopedRef]
    public readonly ReadOnlySpan<byte> Argument => ArgumentBytes;

    [UnscopedRef]
    public readonly ReadOnlySpan<byte> Reason => ReasonBytes;
}
