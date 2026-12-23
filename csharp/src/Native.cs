using System;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Fftlog;

internal static partial class Native
{
    internal const string Variable = "RICEMATH_FFTLOG_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_fftlog_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_fftlog_capi.dylib"
        : "libricemath_fftlog_capi.so";

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Library)
        {
            return IntPtr.Zero;
        }

        string? explicitPath = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(explicitPath))
        {
            if (NativeLibrary.TryLoad(explicitPath, out IntPtr handle))
            {
                return handle;
            }

            throw Missing($"the file named by {Variable} ({explicitPath}) cannot be loaded");
        }

        string rid = RuntimeInformation.RuntimeIdentifier;
        foreach (string candidate in new[]
        {
            Path.Combine(AppContext.BaseDirectory, "runtimes", rid, "native", FileName),
            Path.Combine(AppContext.BaseDirectory, FileName),
        })
        {
            if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out IntPtr handle))
            {
                return handle;
            }
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out IntPtr system))
        {
            return system;
        }

        throw Missing("no library was found in the package or on the system search path");
    }

    private static DllNotFoundException Missing(string detail) =>
        new($"RiceMath.Fftlog: cannot load the C library: {detail}. Set the environment variable {Variable} to the full path of the file {FileName}.");
}
