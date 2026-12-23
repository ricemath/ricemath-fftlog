using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading;
using RiceMath.Fftlog;

namespace RiceMath.Fftlog.Tests;

internal static class Program
{
    private static readonly CultureInfo Inv = CultureInfo.InvariantCulture;
    private static int failures;

    private static int Main()
    {
        string root = FindRoot();
        Run("header coverage", () => Coverage(root));
        Run("fixture replay", () => Fixtures(root));
        Run("single precision", SinglePrecision);
        Run("uncertainty and mellin", Uncertainty);
        Run("errors", Errors);
        Run("four threads", Threads);
        Run("page example", PageExample);
        Console.WriteLine(failures == 0 ? "CSHARP TESTS GREEN" : $"CSHARP TESTS FAILED: {failures}");
        return failures == 0 ? 0 : 1;
    }

    private static void Run(string name, Action test)
    {
        try
        {
            test();
            Console.WriteLine("ok   " + name);
        }
        catch (Exception error)
        {
            failures++;
            Console.WriteLine("FAIL " + name + ": " + error.Message);
        }
    }

    private static void Check(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string FindRoot()
    {
        string? dir = AppContext.BaseDirectory;
        while (dir is not null && !File.Exists(Path.Combine(dir, "capi", "include", "ricemath_fftlog.h")))
        {
            dir = Path.GetDirectoryName(dir);
        }

        return dir ?? throw new InvalidOperationException("repository root not found");
    }

    private static double[] Numbers(string text) =>
        text.Length == 0 ? [] : text.Split(',').Select(x => double.Parse(x, Inv)).ToArray();

    private static double[] Flatten(Complex[] values) =>
        values.SelectMany(v => new[] { v.Re, v.Im }).ToArray();

    private static void Near(double[] got, double[] want, double tolerance, string context)
    {
        Check(got.Length == want.Length, context + " length");
        for (int i = 0; i < got.Length; i++)
        {
            Check(Math.Abs(got[i] - want[i]) <= tolerance, $"{context} [{i}]: {got[i]} != {want[i]}");
        }
    }

    private static void Coverage(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_fftlog.h"));
        string page = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        var methods = typeof(Fftlog).GetMethods(BindingFlags.Public | BindingFlags.Static)
            .Select(m => (m, a: m.GetCustomAttribute<NativeFunctionAttribute>()))
            .Where(x => x.a is not null)
            .ToDictionary(x => x.a!.Symbol, x => x.m);
        int count = 0;
        foreach (Match match in Regex.Matches(header, @"int32_t (rm_fftlog_\w+)\("))
        {
            string symbol = match.Groups[1].Value;
            bool has = methods.Remove(symbol, out MethodInfo? method);
            Check(has || page.Contains("Unavailable: `" + symbol + "`", StringComparison.Ordinal), "no method or reason for " + symbol);
            if (method is not null)
            {
                Check(page.Contains("`" + symbol + "`", StringComparison.Ordinal), "page omits " + symbol);
            }

            count++;
        }

        Check(count >= 56, "header function count " + count);
        Check(methods.Count == 0, "methods without a header function: " + string.Join(",", methods.Keys));
        Check(page.Contains("<!-- user-page -->", StringComparison.Ordinal)
            && page.Contains("## Example", StringComparison.Ordinal)
            && page.Contains("Output:", StringComparison.Ordinal)
            && page.Contains("## How to read an error", StringComparison.Ordinal), "user page parts");
    }

    private static void Fixtures(string root)
    {
        var counts = new Dictionary<string, int>();
        string[] rows = File.ReadAllLines(Path.Combine(root, "tests", "fixtures", "values.tsv"));
        foreach (string line in rows.Skip(2).Where(l => l.Length > 0))
        {
            string[] row = line.Split('\t');
            string[] a = row[1].Split(';');
            double scale = row[4].Length == 0 ? 1 : double.Parse(row[4], Inv);
            double D(int i) => double.Parse(a[i], Inv);
            counts[row[0]] = counts.GetValueOrDefault(row[0]) + 1;
            double[] got;
            switch (row[0])
            {
                case "ln_gamma":
                    got = Flatten([Fftlog.LnGamma(new Complex(D(0), D(1)))]);
                    break;
                case "low_ringing_offset":
                    got = [Fftlog.LowRingingOffset(D(0), D(1), D(2), D(3))];
                    break;
                case "coefficients":
                    got = Flatten(Fftlog.Coefficients(D(0), D(1), long.Parse(a[2], Inv), D(3), D(4)));
                    break;
                case "fht":
                    got = Fftlog.Fht(Numbers(a[4]), D(0), D(2), D(3), D(1));
                    break;
                case "gaussian_pair":
                    double[] actual = Fftlog.Fht(Numbers(a[2]), D(0), D(1), 0.0, 0.0);
                    var selected = new List<double>();
                    double x = -127.5 * D(1);
                    foreach (double value in actual)
                    {
                        double k = Math.Exp(x);
                        x += D(1);
                        if (k > 0.1 && k < 5.0)
                        {
                            selected.Add(value);
                        }
                    }

                    Near(selected.ToArray(), Numbers(row[3]), (1.6e-6 + (8 * double.Epsilon * 0) + (8 * 2.220446049250313e-16)) * scale, "gaussian pair");
                    continue;
                default:
                    throw new InvalidOperationException("unknown fixture " + row[0]);
            }

            Near(got, Numbers(row[3]), 512 * 2.220446049250313e-16 * scale, row[0]);
        }

        Check(counts["ln_gamma"] == 72 && counts["low_ringing_offset"] == 18 && counts["coefficients"] == 36
            && counts["fht"] == 18 && counts["gaussian_pair"] == 2, "fixture counts");
    }

    private static void SinglePrecision()
    {
        double[] data = [1, 2, 3, 4, 5, 6, 7, 8];
        float[] single = data.Select(v => (float)v).ToArray();
        double[] d = Fftlog.Fht(data, 0.0, 0.25, 0.0, 0.0);
        float[] f = Fftlog.Fht(single, 0f, 0.25f, 0f, 0f);
        for (int i = 0; i < d.Length; i++)
        {
            Check(Math.Abs(d[i] - f[i]) <= 1e-4 * (1 + Math.Abs(d[i])), "f32 against f64 at " + i);
        }

        Check(Fftlog.IsFinite(1.0f) && !Fftlog.IsFinite(float.NaN), "IsFinite f32");
        Check(Math.Abs(Fftlog.Hypot(3.0, 4.0) - 5.0) < 1e-12, "hypot");
        Check(Fftlog.LogGrid(1.0f, 0.25f, 4).Length == 4, "log grid f32");
    }

    private static void Uncertainty()
    {
        double[] data = [1, 2, 3, 4, 5, 6, 7, 8];
        double[] sd = [0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1];
        RealUncertainty u = Fftlog.FhtU(data, sd, 0.0, 0.25, 0.0, 0.0);
        Near(u.Values, Fftlog.Fht(data, 0.0, 0.25, 0.0, 0.0), 1e-12, "fht_u values");
        Check(u.StdDev.All(s => s > 0), "positive uncertainties");
        MellinUncertainty m = Fftlog.MellinU(data, sd, 0.25, 0.0);
        Check(m.Values.Length == 8 && m.Covariance.Length == 24, "mellin_u sizes");
        double[] back = Fftlog.InverseMellin(Fftlog.Mellin(data, 0.25, 0.0), 0.25, 0.0);
        Near(back, data, 1e-9, "mellin round trip");
        AmplitudePhaseStd ap = Fftlog.AmplitudePhaseStd(3.0, 4.0, 0.01, 0.01, 0.0);
        Check(ap.Amplitude > 0 && ap.Phase > 0, "amplitude phase");
        OgataResult o = Fftlog.HankelOgata(x => Math.Exp(-x * x / 2), 0, 1.0, 2000, 0.005);
        Check(Math.Abs(o.Value - Math.Exp(-0.5)) < 1e-6, "ogata");
        try
        {
            Fftlog.HankelOgata(_ => throw new ArithmeticException("callback"), 0, 1.0, 4, 0.05);
            Check(false, "callback error lost");
        }
        catch (ArithmeticException)
        {
        }
    }

    private static void Errors()
    {
        FftlogException e = Assert(() => Fftlog.LogGrid(-1.0, 0.5, 4));
        Check(e.Kind == FftlogErrorKind.Invalid && e.Argument == "center" && e.Reason.Length > 0, "invalid center: " + e.Message);
        FftlogException e2 = Assert(() => Fftlog.FhtU([1, 2], [0.1, 0.1, 0.1], 0.0, 0.25, 0.0, 0.0));
        Check(e2.Reason.Length > 0 && e2.Argument.Length > 0, "length error: " + e2.Message);
        FftlogException e3 = Assert(() => Fftlog.FhtScratchLen(-1));
        Check(e3.Kind == FftlogErrorKind.Invalid, "negative size");
    }

    private static FftlogException Assert(Action action)
    {
        try
        {
            action();
        }
        catch (FftlogException error)
        {
            return error;
        }

        throw new InvalidOperationException("no exception");
    }

    private static void Threads()
    {
        double[] data = Enumerable.Range(1, 64).Select(i => Math.Sin(i) + 2).ToArray();
        double[] expected = Fftlog.Fht(data, 0.0, 0.1, 0.0, 0.0);
        int bad = 0;
        var pool = Enumerable.Range(0, 4).Select(_ => new Thread(() =>
        {
            for (int i = 0; i < 200; i++)
            {
                if (!Fftlog.Fht(data, 0.0, 0.1, 0.0, 0.0).SequenceEqual(expected))
                {
                    Interlocked.Increment(ref bad);
                }
            }
        })).ToList();
        pool.ForEach(t => t.Start());
        pool.ForEach(t => t.Join());
        Check(bad == 0, "threads disagree");
    }

    private static void PageExample()
    {
        string page = File.ReadAllText(Path.Combine(FindRoot(), "csharp", "README.md"));
        double[] grid = Fftlog.LogGrid(1.0, 0.25, 4);
        double[] transform = Fftlog.Fht([1, 2, 3, 4], 0.0, 0.25, 0.0, 0.0);
        string text = "grid: " + string.Join(" ", grid.Select(v => v.ToString("F4", Inv)))
            + "\nfht: " + string.Join(" ", transform.Select(v => v.ToString("F4", Inv)));
        Check(page.Contains(text.Replace("\r", string.Empty), StringComparison.Ordinal), "README output differs: " + text);
        FftlogException error = Assert(() => Fftlog.LogGrid(-1.0, 0.25, 4));
        Check(page.Contains($"{error.Kind} {error.Argument}: {error.Reason}", StringComparison.Ordinal), "README error line differs");
    }
}
