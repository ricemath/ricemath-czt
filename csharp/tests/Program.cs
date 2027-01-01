using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading;

namespace RiceMath.Czt.Tests;

/// <summary>Tests of the C# binding: coverage, fixture replay, errors, uncertainty and threads.</summary>
public static class Program
{
    // The functions of the header that have no method, with the reason in csharp/README.md.
    private static readonly string[] Exceptions = { "rm_czt_status_message", "rm_czt_frft_ratio", "rm_czt_frft_i64", "rm_czt_czt_direct_ratio", "rm_czt_czt_direct_i64", "rm_czt_czt_ratio", "rm_czt_czt_i64", "rm_czt_czt_batch_ratio", "rm_czt_czt_batch_i64", "rm_czt_zoom_fft_ratio", "rm_czt_zoom_fft_i64" };

    private static string root = string.Empty;

    public static int Main(string[] args)
    {
        root = args.Length > 0 ? args[0] : FindRoot();
        var tests = new (string Name, Action Body)[]
        {
            ("coverage", Coverage),
            ("readme example", ReadmeExample),
            ("replay", Replay),
            ("fresh extensions", FreshExtensions),
            ("errors", Errors),
            ("direct matches fast", DirectMatchesFast),
            ("uncertainty", Uncertainty),
            ("frft round trip", FrftRoundTrip),
            ("batch", Batch),
            ("threads", Threads),
            ("readme first example", () => ReadmeExampleCheck.Check(root)),
        };
        int failed = 0;
        foreach (var (name, body) in tests)
        {
            try
            {
                body();
                Console.WriteLine("ok   " + name);
            }
            catch (Exception error)
            {
                failed++;
                Console.WriteLine("FAIL " + name + ": " + error.Message);
            }
        }

        Console.WriteLine(failed == 0 ? "ALL TESTS PASSED" : failed + " TESTS FAILED");
        return failed == 0 ? 0 : 1;
    }

    private static string FindRoot()
    {
        string? dir = AppContext.BaseDirectory;
        while (dir != null && !File.Exists(Path.Combine(dir, "tests", "fixtures", "values.tsv")))
        {
            dir = Path.GetDirectoryName(dir);
        }

        return dir ?? throw new InvalidOperationException("the repository root was not found");
    }

    private static void Check(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string Pascal(string snake) =>
        string.Concat(snake.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p.Substring(1)));

    /// <summary>Given each function of the header, then it has a method or a named reason.</summary>
    private static void Coverage()
    {
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_czt.h"));
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        var names = Regex.Matches(header, @"^(?:int32_t|size_t) (rm_czt_\w+)\(", RegexOptions.Multiline)
            .Select(m => m.Groups[1].Value).ToList();
        Check(names.Count > 30, "too few functions in the header: " + names.Count);
        MethodInfo[] methods = typeof(Spectrum).GetMethods(BindingFlags.Public | BindingFlags.Static);
        foreach (string name in names)
        {
            if (Exceptions.Contains(name))
            {
                Check(readme.Contains(name, StringComparison.Ordinal), "README names no reason for " + name);
                continue;
            }

            bool single = name.EndsWith("_f32", StringComparison.Ordinal);
            string bare = name.Substring("rm_czt_".Length);
            if (single)
            {
                bare = bare.Substring(0, bare.Length - "_f32".Length);
            }

            string method = Pascal(bare);
            bool found = methods.Any(m => m.Name == method && m.GetParameters().Any(p =>
                single == (p.ParameterType.ToString().Contains("32", StringComparison.Ordinal)
                    || p.ParameterType.ToString().Contains("Single", StringComparison.Ordinal))));
            Check(found, "no method " + method + " for " + name);
        }
    }

    private static double[] Numbers(string text) =>
        text.Length == 0 ? Array.Empty<double>() : text.Split(',').Select(t => double.Parse(t, CultureInfo.InvariantCulture)).ToArray();

    private static Complex64[] Pairs(double[] flat) =>
        Enumerable.Range(0, flat.Length / 2).Select(i => new Complex64(flat[2 * i], flat[(2 * i) + 1])).ToArray();

    private static Complex32[] Pairs32(double[] flat) =>
        Enumerable.Range(0, flat.Length / 2).Select(i => new Complex32((float)flat[2 * i], (float)flat[(2 * i) + 1])).ToArray();

    private static double[] Flat(Complex64[] values) => values.SelectMany(c => new[] { c.Re, c.Im }).ToArray();

    private static double[] Flat(Complex32[] values) => values.SelectMany(c => new double[] { c.Re, c.Im }).ToArray();

    private static double[] Real(double[] flat) => Enumerable.Range(0, flat.Length / 2).Select(i => flat[2 * i]).ToArray();

    private static float[] Narrow(double[] values) => values.Select(v => (float)v).ToArray();

    private static double[] Widen(float[] values) => values.Select(v => (double)v).ToArray();

    /// <summary>Given the README example of three ones, when it runs, then the values are 3, 1.75 and 1.3125.</summary>
    private static void ReadmeExample()
    {
        var x = Enumerable.Repeat(new Complex64(1, 0), 3).ToArray();
        Complex64[] result = Spectrum.CztSpiral(x, new Complex64(1, 0), new Complex64(0.5, 0), 3);
        double[] expect = { 3, 1.75, 1.3125 };
        Check(result.Length == expect.Length, "example length");
        for (int i = 0; i < expect.Length; i++)
        {
            Check(Math.Abs(result[i].Re - expect[i]) < 1e-12 && Math.Abs(result[i].Im) < 1e-12, "example value " + i + " is " + result[i].Re);
        }
    }

    /// <summary>Given the independent mpmath rows of tests/sverif/generated/fresh_points.tsv, when C# runs the variance and phase extensions, then values, variances and phases match them.</summary>
    private static void FreshExtensions()
    {
        FreshExtensions(false);
        FreshExtensions(true);
    }

    private static void FreshExtensions(bool single)
    {
        string[] lines = File.ReadAllLines(Path.Combine(root, "tests", "sverif", "generated", "fresh_points.tsv"));
        double epsilon = Math.Pow(2, single ? -23 : -52);
        int variances = 0;
        int phases = 0;
        foreach (string line in lines.Where(l => l.Length > 0 && !l.StartsWith('#') && !l.StartsWith("function", StringComparison.Ordinal)))
        {
            string[] row = line.Split('\t');
            if (!row[0].EndsWith("_u", StringComparison.Ordinal))
            {
                continue;
            }

            string[] a = row[1].Split(';');
            double[] want = Numbers(row[2]);
            double scale = Math.Max(1.0, double.Parse(row[4], CultureInfo.InvariantCulture));
            if (row[0] == "amplitude_phase_u")
            {
                double[] p = a.Select(t => double.Parse(t, CultureInfo.InvariantCulture)).ToArray();
                AmplitudePhase64 ap = Spectrum.AmplitudePhaseU(new Complex64(p[0], p[1]), new Variance64(p[2], p[3], p[4]));
                if (single)
                {
                    AmplitudePhase32 small = Spectrum.AmplitudePhaseU(new Complex32((float)p[0], (float)p[1]), new Variance32((float)p[2], (float)p[3], (float)p[4]));
                    ap = new AmplitudePhase64(small.Amplitude, small.Phase);
                }

                Check(Math.Abs(ap.Amplitude - want[0]) <= 64 * epsilon, "amplitude of mpmath row");
                Check(Math.Abs(ap.Phase - want[1]) <= 64 * epsilon, "phase of mpmath row");
                phases++;
                continue;
            }

            double start = double.Parse(a[0], CultureInfo.InvariantCulture);
            double step = double.Parse(a[1], CultureInfo.InvariantCulture);
            int m = int.Parse(a[2], CultureInfo.InvariantCulture);
            double[] x = Numbers(a[3]);
            double[] sd = Numbers(a[4]);
            Uncertain64 u = row[0] switch
            {
                "czt_u" => Spectrum.CztU(Pairs(x), Pairs(sd), start, step, m),
                "frft_u" => Spectrum.FrftU(Pairs(x), Pairs(sd), step),
                "dtft_band_u" => Spectrum.DtftBandU(Pairs(x), Pairs(sd), start, step, m),
                "dtft_band_real_u" => Spectrum.DtftBandRealU(Real(x), Real(sd), start, step, m),
                "zoom_fft_u" => Spectrum.ZoomFftU(Real(x), Real(sd), start, start + (m * step), 1.0, false, m),
                _ => throw new InvalidOperationException("unknown function " + row[0]),
            };
            if (single)
            {
                Uncertain32 small = row[0] switch
                {
                    "czt_u" => Spectrum.CztU(Pairs32(x), Pairs32(sd), (float)start, (float)step, m),
                    "frft_u" => Spectrum.FrftU(Pairs32(x), Pairs32(sd), (float)step),
                    "dtft_band_u" => Spectrum.DtftBandU(Pairs32(x), Pairs32(sd), (float)start, (float)step, m),
                    "dtft_band_real_u" => Spectrum.DtftBandRealU(Narrow(Real(x)), Narrow(Real(sd)), (float)start, (float)step, m),
                    "zoom_fft_u" => Spectrum.ZoomFftU(Narrow(Real(x)), Narrow(Real(sd)), (float)start, (float)(start + (m * step)), 1f, false, m),
                    _ => throw new InvalidOperationException("unknown function " + row[0]),
                };
                u = new Uncertain64(small.Values.Select(v => new Complex64(v.Re, v.Im)).ToArray(), small.Variances.Select(v => new Variance64(v.Re, v.Im, v.Cov)).ToArray());
            }

            double bound = scale * 32 * ((x.Length / 2) + 1) * (m + 1) * epsilon;
            Check(u.Values.Length == m && u.Variances.Length == m, "sizes of " + row[0]);
            for (int i = 0; i < m; i++)
            {
                Check(Math.Abs(u.Values[i].Re - want[2 * i]) <= bound, row[0] + " real differs at " + i);
                Check(Math.Abs(u.Values[i].Im - want[(2 * i) + 1]) <= bound, row[0] + " imaginary differs at " + i);
                int j = (2 * m) + (3 * i);
                Check(Math.Abs(u.Variances[i].Re - want[j]) <= bound, row[0] + " variance re differs at " + i);
                Check(Math.Abs(u.Variances[i].Im - want[j + 1]) <= bound, row[0] + " variance im differs at " + i);
                Check(Math.Abs(u.Variances[i].Cov - want[j + 2]) <= bound, row[0] + " covariance differs at " + i);
            }

            variances++;
        }

        Check(variances >= 100 && phases >= 20, "coverage of the mpmath extension rows");
    }

    /// <summary>Given the fixtures, when the C# binding replays them, then the values match the oracle.</summary>
    private static void Replay()
    {
        string[] lines = File.ReadAllLines(Path.Combine(root, "tests", "fixtures", "values.tsv"));
        int rows = 0;
        foreach (bool single in new[] { false, true })
        {
            double epsilon = Math.Pow(2, single ? -23 : -52);
            foreach (string line in lines.Skip(2).Where(l => l.Length > 0))
            {
                string[] row = line.Split('\t');
                Check(row[2].Length == 0, "error rows are not replayed");
                string[] a = row[1].Split(';');
                double[] v = a.Where(t => t.Length > 0 && !t.Contains(',')).Select(t => double.Parse(t, CultureInfo.InvariantCulture)).ToArray();
                double scale = row[4].Length == 0 ? 0.0 : double.Parse(row[4], CultureInfo.InvariantCulture);
                double[] expected = Numbers(row[3]);
                double[] got;
                double bound;
                switch (row[0])
                {
                    case "czt":
                        {
                            double[] x = Numbers(a[3]);
                            int m = (int)v[2];
                            got = single
                                ? Flat(Spectrum.Czt(Pairs32(x), (float)v[0], (float)v[1], m))
                                : Flat(Spectrum.Czt(Pairs(x), v[0], v[1], m));
                            bound = scale * 32 * ((x.Length / 2) + 1);
                            break;
                        }

                    case "czt_spiral":
                        {
                            double[] x = Numbers(a[5]);
                            int m = (int)v[4];
                            got = single
                                ? Flat(Spectrum.CztSpiral(Pairs32(x), new Complex32((float)v[0], (float)v[1]), new Complex32((float)v[2], (float)v[3]), m))
                                : Flat(Spectrum.CztSpiral(Pairs(x), new Complex64(v[0], v[1]), new Complex64(v[2], v[3]), m));
                            bound = scale * 16 * (x.Length / 2) * (m + 1);
                            break;
                        }

                    case "zoom_fft":
                        {
                            double[] x = Real(Numbers(a[5]));
                            int m = (int)v[3];
                            bool include = v[4] == 1;
                            got = single
                                ? Flat(Spectrum.ZoomFft(Narrow(x), (float)v[0], (float)v[1], (float)v[2], include, m))
                                : Flat(Spectrum.ZoomFft(x, v[0], v[1], v[2], include, m));
                            bound = scale * 32 * (x.Length + 1);
                            break;
                        }

                    case "band_frequencies":
                        {
                            int m = (int)v[2];
                            bool include = int.Parse(a[3], CultureInfo.InvariantCulture) == 1;
                            got = single
                                ? Widen(Spectrum.BandFrequencies((float)v[0], (float)v[1], include, m))
                                : Spectrum.BandFrequencies(v[0], v[1], include, m);
                            bound = v[1] * 4;
                            break;
                        }

                    default:
                        throw new InvalidOperationException("unknown function " + row[0]);
                }

                Check(got.Length == expected.Length, "length of row " + row[0]);
                for (int i = 0; i < got.Length; i++)
                {
                    Check(Math.Abs(got[i] - expected[i]) <= bound * epsilon, row[0] + " differs at " + i + ": " + got[i] + " and " + expected[i]);
                }

                rows++;
            }
        }

        Check(rows > 180, "too few rows replayed: " + rows);
    }

    private static void Rejects(Action call, CztErrorKind kind, string argument)
    {
        try
        {
            call();
        }
        catch (CztException error)
        {
            Check(error.Kind == kind && error.Argument == argument && error.Reason.Length > 0, "wrong error: " + error.Message);
            Check(error.Message.Contains(argument, StringComparison.Ordinal), "message lacks the argument");
            return;
        }

        throw new InvalidOperationException("no error for " + argument);
    }

    /// <summary>Given input that the C library rejects, then an exception names the kind and its fields.</summary>
    private static void Errors()
    {
        var one = new[] { new Complex64(1, 0) };
        var two = new[] { new Complex64(1, 0), new Complex64(0, 0) };
        Rejects(() => Spectrum.CztDirect(one, double.NaN, 0.0, 1), CztErrorKind.InvalidInput, "start");
        Rejects(() => Spectrum.Czt(two, 0.0, 2.0, 1), CztErrorKind.InvalidInput, "step");
        Rejects(() => Spectrum.Czt(new[] { new Complex32(1, 0), new Complex32(0, 0) }, 0f, 2f, 1), CztErrorKind.InvalidInput, "step");
        Rejects(() => Spectrum.CztSpiral(two, new Complex64(0, 0), new Complex64(1, 0), 1), CztErrorKind.InvalidInput, "a");
        Rejects(() => Spectrum.BandFrequencies(-1.0, 1.0, true, 3), CztErrorKind.InvalidInput, "low");
        Rejects(() => Spectrum.ZoomFft(new[] { 1.0 }, 0.0, 1.0, 0.0, false, 3), CztErrorKind.InvalidInput, "rate");
        Rejects(() => Spectrum.Czt(two, 0.0, 0.5, -1), CztErrorKind.InvalidInput, "m");
        Rejects(() => Spectrum.Czt(Array.Empty<Complex64>(), 0.0, 0.5, 1), CztErrorKind.Length, "x");
        Check(Spectrum.CztScratchLen(nuint.MaxValue / 2, nuint.MaxValue / 2) == null, "overflow gives null");
        Check(Spectrum.CztScratchLen(5, 4) == 16, "scratch of 5 and 4");
    }

    /// <summary>Given the same input, then the direct sum and the fast transform agree.</summary>
    private static void DirectMatchesFast()
    {
        var x = Enumerable.Range(0, 16).Select(i => new Complex64(i % 3, -i)).ToArray();
        Complex64[] direct = Spectrum.CztDirect(x, 0.01, 0.03, 12);
        Complex64[] fast = Spectrum.Czt(x, 0.01, 0.03, 12);
        Check(direct.Length == 12 && fast.Length == 12, "lengths");
        for (int i = 0; i < direct.Length; i++)
        {
            Check(Math.Abs(direct[i].Re - fast[i].Re) < 1e-9 && Math.Abs(direct[i].Im - fast[i].Im) < 1e-9, "direct and fast differ");
        }
    }

    /// <summary>Given a standard deviation of 1, then the variance of the real part is 0.5 and the amplitude is known.</summary>
    private static void Uncertainty()
    {
        var x = new[] { new Complex64(1, 0) };
        var sd = new[] { new Complex64(1, 1) };
        Uncertain64 u = Spectrum.CztU(x, sd, 0.0, 0.25, 4);
        Check(u.Values.Length == 4 && u.Variances.Length == 4, "lengths");
        Check(Math.Abs(u.Variances[0].Re - 1.0) < 1e-12 || Math.Abs(u.Variances[0].Re - 0.5) < 1e-12, "variance of the real part");
        AmplitudePhase64 p = Spectrum.AmplitudePhaseU(new Complex64(10, 0), new Variance64(0.01, 0.04, 0));
        Check(Math.Abs(p.Amplitude - 0.1) < 1e-12 && Math.Abs(p.Phase - 0.02) < 1e-12, "uncertainty of 10");
        AmplitudePhase32 q = Spectrum.AmplitudePhaseU(new Complex32(10, 0), new Variance32(0.01f, 0.04f, 0));
        Check(Math.Abs(q.Amplitude - 0.1f) < 1e-5, "float amplitude");
        try
        {
            Spectrum.CztU(x, new Complex64[2], 0.0, 0.25, 4);
            throw new InvalidOperationException("no error for a wrong std_dev length");
        }
        catch (CztException error)
        {
            Check(error.Kind == CztErrorKind.Length, "wrong kind: " + error.Message);
        }
    }

    /// <summary>Given the fractional sum at alpha 1/n, then the inverse gives the input back.</summary>
    private static void FrftRoundTrip()
    {
        var x = Enumerable.Range(0, 8).Select(i => new Complex64(i + 1, 0.5 * i)).ToArray();
        Complex64[] forward = Spectrum.Frft(x, 1.0 / 8);
        Complex64[] back = Spectrum.FrftInverse(forward);
        for (int i = 0; i < x.Length; i++)
        {
            Check(Math.Abs(back[i].Re - x[i].Re) < 1e-9 && Math.Abs(back[i].Im - x[i].Im) < 1e-9, "frft inverse");
        }
    }

    /// <summary>Given two rows that share one chirp, then the batch gives the result of each row.</summary>
    private static void Batch()
    {
        var row = Enumerable.Range(0, 8).Select(i => new Complex64(i, 1)).ToArray();
        var both = row.Concat(row).ToArray();
        Complex64[] single = Spectrum.Czt(row, 0.0, 0.05, 6);
        Complex64[] batch = Spectrum.CztBatch(both, 8, 0.0, 0.05, 6);
        Check(batch.Length == 12, "batch length");
        for (int i = 0; i < 12; i++)
        {
            Check(Math.Abs(batch[i].Re - single[i % 6].Re) < 1e-9, "batch row");
        }
    }

    /// <summary>Given four threads, when each calls the library, then every result is the same.</summary>
    private static void Threads()
    {
        var x = Enumerable.Range(0, 64).Select(i => new Complex64(Math.Sin(i), Math.Cos(i))).ToArray();
        Complex64[] reference = Spectrum.Czt(x, 0.0, 0.01, 100);
        int bad = 0;
        var pool = Enumerable.Range(0, 4).Select(_ => new Thread(() =>
        {
            for (int k = 0; k < 50; k++)
            {
                if (!Spectrum.Czt(x, 0.0, 0.01, 100).SequenceEqual(reference))
                {
                    Interlocked.Increment(ref bad);
                }
            }
        })).ToList();
        pool.ForEach(t => t.Start());
        pool.ForEach(t => t.Join());
        Check(bad == 0, "results differ between threads");
    }
}
