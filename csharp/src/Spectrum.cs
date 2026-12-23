using System;

namespace RiceMath.Czt;

/// <summary>The transforms of the C library, in both precisions.</summary>
public static unsafe partial class Spectrum
{
    /// <summary>Call <c>rm_czt_czt_direct</c>.</summary>
    public static Complex64[] CztDirect(ReadOnlySpan<Complex64> x, double start, double step, int m)
    {
        int count = CheckCount(m, "m");
        int scratchN = x.Length;
        var output = new Complex64[Math.Max(count, 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (Complex64* px = x)
        fixed (Complex64* po = output)
        {
            status = Native.rm_czt_czt_direct(px, (nuint)x.Length, start, step, po, (nuint)count, detail);
        }

        Check(status, detail);
        return Trim(output, count);
    }

    /// <summary>Call <c>rm_czt_czt</c>.</summary>
    public static Complex64[] Czt(ReadOnlySpan<Complex64> x, double start, double step, int m)
    {
        int count = CheckCount(m, "m");
        int scratchN = x.Length;
        var output = new Complex64[Math.Max(count, 1)];
        var scratch = new Complex64[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (Complex64* px = x)
        fixed (Complex64* po = output)
        fixed (Complex64* pc = scratch)
        {
            status = Native.rm_czt_czt(px, (nuint)x.Length, start, step, po, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return Trim(output, count);
    }

    /// <summary>Call <c>rm_czt_czt_spiral</c>.</summary>
    public static Complex64[] CztSpiral(ReadOnlySpan<Complex64> x, Complex64 a, Complex64 w, int m)
    {
        int count = CheckCount(m, "m");
        int scratchN = x.Length;
        var output = new Complex64[Math.Max(count, 1)];
        var scratch = new Complex64[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (Complex64* px = x)
        fixed (Complex64* po = output)
        fixed (Complex64* pc = scratch)
        {
            status = Native.rm_czt_czt_spiral(px, (nuint)x.Length, a, w, po, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return Trim(output, count);
    }

    /// <summary>Call <c>rm_czt_zoom_fft</c>.</summary>
    public static Complex64[] ZoomFft(ReadOnlySpan<double> x, double low, double high, double rate, bool includeHigh, int m)
    {
        int count = CheckCount(m, "m");
        int scratchN = x.Length;
        var output = new Complex64[Math.Max(count, 1)];
        var scratch = new Complex64[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (double* px = x)
        fixed (Complex64* po = output)
        fixed (Complex64* pc = scratch)
        {
            status = Native.rm_czt_zoom_fft(px, (nuint)x.Length, low, high, rate, includeHigh ? 1 : 0, po, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return Trim(output, count);
    }

    /// <summary>Call <c>rm_czt_frft</c>.</summary>
    public static Complex64[] Frft(ReadOnlySpan<Complex64> x, double alpha)
    {
        int count = x.Length;
        int scratchN = x.Length;
        var output = new Complex64[Math.Max(count, 1)];
        var scratch = new Complex64[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (Complex64* px = x)
        fixed (Complex64* po = output)
        fixed (Complex64* pc = scratch)
        {
            status = Native.rm_czt_frft(px, (nuint)x.Length, alpha, po, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return Trim(output, count);
    }

    /// <summary>Call <c>rm_czt_frft_inverse</c>.</summary>
    public static Complex64[] FrftInverse(ReadOnlySpan<Complex64> x)
    {
        int count = x.Length;
        int scratchN = x.Length;
        var output = new Complex64[Math.Max(count, 1)];
        var scratch = new Complex64[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (Complex64* px = x)
        fixed (Complex64* po = output)
        fixed (Complex64* pc = scratch)
        {
            status = Native.rm_czt_frft_inverse(px, (nuint)x.Length, po, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return Trim(output, count);
    }

    /// <summary>Call <c>rm_czt_dtft_band</c>.</summary>
    public static Complex64[] DtftBand(ReadOnlySpan<Complex64> x, double start, double step, int m)
    {
        int count = CheckCount(m, "m");
        int scratchN = x.Length;
        var output = new Complex64[Math.Max(count, 1)];
        var scratch = new Complex64[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (Complex64* px = x)
        fixed (Complex64* po = output)
        fixed (Complex64* pc = scratch)
        {
            status = Native.rm_czt_dtft_band(px, (nuint)x.Length, start, step, po, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return Trim(output, count);
    }

    /// <summary>Call <c>rm_czt_dtft_band_real</c>.</summary>
    public static Complex64[] DtftBandReal(ReadOnlySpan<double> x, double start, double step, int m)
    {
        int count = CheckCount(m, "m");
        int scratchN = x.Length;
        var output = new Complex64[Math.Max(count, 1)];
        var scratch = new Complex64[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (double* px = x)
        fixed (Complex64* po = output)
        fixed (Complex64* pc = scratch)
        {
            status = Native.rm_czt_dtft_band_real(px, (nuint)x.Length, start, step, po, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return Trim(output, count);
    }

    /// <summary>Call <c>rm_czt_czt_batch</c>.</summary>
    public static Complex64[] CztBatch(ReadOnlySpan<Complex64> x, int n, double start, double step, int m)
    {
        if (n <= 0)
        {
            throw new CztException(CztErrorKind.InvalidInput, "n", "must be above zero");
        }

        CheckCount(m, "m");
        long total = (long)(x.Length / n) * m;
        if (total > int.MaxValue)
        {
            throw new CztException(CztErrorKind.Overflow, "m", "the result is too large");
        }

        int count = (int)total;
        int scratchN = n;
        var output = new Complex64[Math.Max(count, 1)];
        var scratch = new Complex64[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (Complex64* px = x)
        fixed (Complex64* po = output)
        fixed (Complex64* pc = scratch)
        {
            status = Native.rm_czt_czt_batch(px, (nuint)x.Length, (nuint)n, start, step, po, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return Trim(output, count);
    }

    /// <summary>Call <c>rm_czt_czt_u</c>.</summary>
    public static Uncertain64 CztU(ReadOnlySpan<Complex64> x, ReadOnlySpan<Complex64> stdDev, double start, double step, int m)
    {
        int count = CheckCount(m, "m");
        int scratchN = x.Length;
        var output = new Complex64[Math.Max(count, 1)];
        var variance = new Variance64[Math.Max(count, 1)];
        var scratch = new Complex64[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (Complex64* px = x)
        fixed (Complex64* ps = stdDev)
        fixed (Complex64* po = output)
        fixed (Variance64* pv = variance)
        fixed (Complex64* pc = scratch)
        {
            status = Native.rm_czt_czt_u(px, (nuint)x.Length, ps, (nuint)stdDev.Length, start, step, po, (nuint)count, pv, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return new Uncertain64(Trim(output, count), Trim(variance, count));
    }

    /// <summary>Call <c>rm_czt_frft_u</c>.</summary>
    public static Uncertain64 FrftU(ReadOnlySpan<Complex64> x, ReadOnlySpan<Complex64> stdDev, double alpha)
    {
        int count = x.Length;
        int scratchN = x.Length;
        var output = new Complex64[Math.Max(count, 1)];
        var variance = new Variance64[Math.Max(count, 1)];
        var scratch = new Complex64[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (Complex64* px = x)
        fixed (Complex64* ps = stdDev)
        fixed (Complex64* po = output)
        fixed (Variance64* pv = variance)
        fixed (Complex64* pc = scratch)
        {
            status = Native.rm_czt_frft_u(px, (nuint)x.Length, ps, (nuint)stdDev.Length, alpha, po, (nuint)count, pv, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return new Uncertain64(Trim(output, count), Trim(variance, count));
    }

    /// <summary>Call <c>rm_czt_dtft_band_u</c>.</summary>
    public static Uncertain64 DtftBandU(ReadOnlySpan<Complex64> x, ReadOnlySpan<Complex64> stdDev, double start, double step, int m)
    {
        int count = CheckCount(m, "m");
        int scratchN = x.Length;
        var output = new Complex64[Math.Max(count, 1)];
        var variance = new Variance64[Math.Max(count, 1)];
        var scratch = new Complex64[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (Complex64* px = x)
        fixed (Complex64* ps = stdDev)
        fixed (Complex64* po = output)
        fixed (Variance64* pv = variance)
        fixed (Complex64* pc = scratch)
        {
            status = Native.rm_czt_dtft_band_u(px, (nuint)x.Length, ps, (nuint)stdDev.Length, start, step, po, (nuint)count, pv, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return new Uncertain64(Trim(output, count), Trim(variance, count));
    }

    /// <summary>Call <c>rm_czt_dtft_band_real_u</c>.</summary>
    public static Uncertain64 DtftBandRealU(ReadOnlySpan<double> x, ReadOnlySpan<double> stdDev, double start, double step, int m)
    {
        int count = CheckCount(m, "m");
        int scratchN = x.Length;
        var output = new Complex64[Math.Max(count, 1)];
        var variance = new Variance64[Math.Max(count, 1)];
        var scratch = new Complex64[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (double* px = x)
        fixed (double* ps = stdDev)
        fixed (Complex64* po = output)
        fixed (Variance64* pv = variance)
        fixed (Complex64* pc = scratch)
        {
            status = Native.rm_czt_dtft_band_real_u(px, (nuint)x.Length, ps, (nuint)stdDev.Length, start, step, po, (nuint)count, pv, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return new Uncertain64(Trim(output, count), Trim(variance, count));
    }

    /// <summary>Call <c>rm_czt_zoom_fft_u</c>.</summary>
    public static Uncertain64 ZoomFftU(ReadOnlySpan<double> x, ReadOnlySpan<double> stdDev, double low, double high, double rate, bool includeHigh, int m)
    {
        int count = CheckCount(m, "m");
        int scratchN = x.Length;
        var output = new Complex64[Math.Max(count, 1)];
        var variance = new Variance64[Math.Max(count, 1)];
        var scratch = new Complex64[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (double* px = x)
        fixed (double* ps = stdDev)
        fixed (Complex64* po = output)
        fixed (Variance64* pv = variance)
        fixed (Complex64* pc = scratch)
        {
            status = Native.rm_czt_zoom_fft_u(px, (nuint)x.Length, ps, (nuint)stdDev.Length, low, high, rate, includeHigh ? 1 : 0, po, (nuint)count, pv, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return new Uncertain64(Trim(output, count), Trim(variance, count));
    }

    /// <summary>Call <c>rm_czt_band_frequencies</c>.</summary>
    public static double[] BandFrequencies(double low, double high, bool includeHigh, int m)
    {
        int count = CheckCount(m, "m");
        var output = new double[Math.Max(count, 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (double* po = output)
        {
            status = Native.rm_czt_band_frequencies(low, high, includeHigh ? 1 : 0, po, (nuint)count, detail);
        }

        Check(status, detail);
        return Trim(output, count);
    }

    /// <summary>Call <c>rm_czt_amplitude_phase_u</c>.</summary>
    public static AmplitudePhase64 AmplitudePhaseU(Complex64 value, Variance64 variance)
    {
        double amplitude;
        double phase;
        byte* detail = stackalloc byte[DetailSize];
        int status = Native.rm_czt_amplitude_phase_u(value, variance, &amplitude, &phase, detail);
        Check(status, detail);
        return new AmplitudePhase64(amplitude, phase);
    }

    /// <summary>Call <c>rm_czt_czt_direct_f32</c>.</summary>
    public static Complex32[] CztDirect(ReadOnlySpan<Complex32> x, float start, float step, int m)
    {
        int count = CheckCount(m, "m");
        int scratchN = x.Length;
        var output = new Complex32[Math.Max(count, 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (Complex32* px = x)
        fixed (Complex32* po = output)
        {
            status = Native.rm_czt_czt_direct_f32(px, (nuint)x.Length, start, step, po, (nuint)count, detail);
        }

        Check(status, detail);
        return Trim(output, count);
    }

    /// <summary>Call <c>rm_czt_czt_f32</c>.</summary>
    public static Complex32[] Czt(ReadOnlySpan<Complex32> x, float start, float step, int m)
    {
        int count = CheckCount(m, "m");
        int scratchN = x.Length;
        var output = new Complex32[Math.Max(count, 1)];
        var scratch = new Complex32[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (Complex32* px = x)
        fixed (Complex32* po = output)
        fixed (Complex32* pc = scratch)
        {
            status = Native.rm_czt_czt_f32(px, (nuint)x.Length, start, step, po, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return Trim(output, count);
    }

    /// <summary>Call <c>rm_czt_czt_spiral_f32</c>.</summary>
    public static Complex32[] CztSpiral(ReadOnlySpan<Complex32> x, Complex32 a, Complex32 w, int m)
    {
        int count = CheckCount(m, "m");
        int scratchN = x.Length;
        var output = new Complex32[Math.Max(count, 1)];
        var scratch = new Complex32[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (Complex32* px = x)
        fixed (Complex32* po = output)
        fixed (Complex32* pc = scratch)
        {
            status = Native.rm_czt_czt_spiral_f32(px, (nuint)x.Length, a, w, po, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return Trim(output, count);
    }

    /// <summary>Call <c>rm_czt_zoom_fft_f32</c>.</summary>
    public static Complex32[] ZoomFft(ReadOnlySpan<float> x, float low, float high, float rate, bool includeHigh, int m)
    {
        int count = CheckCount(m, "m");
        int scratchN = x.Length;
        var output = new Complex32[Math.Max(count, 1)];
        var scratch = new Complex32[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (float* px = x)
        fixed (Complex32* po = output)
        fixed (Complex32* pc = scratch)
        {
            status = Native.rm_czt_zoom_fft_f32(px, (nuint)x.Length, low, high, rate, includeHigh ? 1 : 0, po, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return Trim(output, count);
    }

    /// <summary>Call <c>rm_czt_frft_f32</c>.</summary>
    public static Complex32[] Frft(ReadOnlySpan<Complex32> x, float alpha)
    {
        int count = x.Length;
        int scratchN = x.Length;
        var output = new Complex32[Math.Max(count, 1)];
        var scratch = new Complex32[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (Complex32* px = x)
        fixed (Complex32* po = output)
        fixed (Complex32* pc = scratch)
        {
            status = Native.rm_czt_frft_f32(px, (nuint)x.Length, alpha, po, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return Trim(output, count);
    }

    /// <summary>Call <c>rm_czt_frft_inverse_f32</c>.</summary>
    public static Complex32[] FrftInverse(ReadOnlySpan<Complex32> x)
    {
        int count = x.Length;
        int scratchN = x.Length;
        var output = new Complex32[Math.Max(count, 1)];
        var scratch = new Complex32[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (Complex32* px = x)
        fixed (Complex32* po = output)
        fixed (Complex32* pc = scratch)
        {
            status = Native.rm_czt_frft_inverse_f32(px, (nuint)x.Length, po, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return Trim(output, count);
    }

    /// <summary>Call <c>rm_czt_dtft_band_f32</c>.</summary>
    public static Complex32[] DtftBand(ReadOnlySpan<Complex32> x, float start, float step, int m)
    {
        int count = CheckCount(m, "m");
        int scratchN = x.Length;
        var output = new Complex32[Math.Max(count, 1)];
        var scratch = new Complex32[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (Complex32* px = x)
        fixed (Complex32* po = output)
        fixed (Complex32* pc = scratch)
        {
            status = Native.rm_czt_dtft_band_f32(px, (nuint)x.Length, start, step, po, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return Trim(output, count);
    }

    /// <summary>Call <c>rm_czt_dtft_band_real_f32</c>.</summary>
    public static Complex32[] DtftBandReal(ReadOnlySpan<float> x, float start, float step, int m)
    {
        int count = CheckCount(m, "m");
        int scratchN = x.Length;
        var output = new Complex32[Math.Max(count, 1)];
        var scratch = new Complex32[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (float* px = x)
        fixed (Complex32* po = output)
        fixed (Complex32* pc = scratch)
        {
            status = Native.rm_czt_dtft_band_real_f32(px, (nuint)x.Length, start, step, po, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return Trim(output, count);
    }

    /// <summary>Call <c>rm_czt_czt_batch_f32</c>.</summary>
    public static Complex32[] CztBatch(ReadOnlySpan<Complex32> x, int n, float start, float step, int m)
    {
        if (n <= 0)
        {
            throw new CztException(CztErrorKind.InvalidInput, "n", "must be above zero");
        }

        CheckCount(m, "m");
        long total = (long)(x.Length / n) * m;
        if (total > int.MaxValue)
        {
            throw new CztException(CztErrorKind.Overflow, "m", "the result is too large");
        }

        int count = (int)total;
        int scratchN = n;
        var output = new Complex32[Math.Max(count, 1)];
        var scratch = new Complex32[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (Complex32* px = x)
        fixed (Complex32* po = output)
        fixed (Complex32* pc = scratch)
        {
            status = Native.rm_czt_czt_batch_f32(px, (nuint)x.Length, (nuint)n, start, step, po, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return Trim(output, count);
    }

    /// <summary>Call <c>rm_czt_czt_u_f32</c>.</summary>
    public static Uncertain32 CztU(ReadOnlySpan<Complex32> x, ReadOnlySpan<Complex32> stdDev, float start, float step, int m)
    {
        int count = CheckCount(m, "m");
        int scratchN = x.Length;
        var output = new Complex32[Math.Max(count, 1)];
        var variance = new Variance32[Math.Max(count, 1)];
        var scratch = new Complex32[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (Complex32* px = x)
        fixed (Complex32* ps = stdDev)
        fixed (Complex32* po = output)
        fixed (Variance32* pv = variance)
        fixed (Complex32* pc = scratch)
        {
            status = Native.rm_czt_czt_u_f32(px, (nuint)x.Length, ps, (nuint)stdDev.Length, start, step, po, (nuint)count, pv, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return new Uncertain32(Trim(output, count), Trim(variance, count));
    }

    /// <summary>Call <c>rm_czt_frft_u_f32</c>.</summary>
    public static Uncertain32 FrftU(ReadOnlySpan<Complex32> x, ReadOnlySpan<Complex32> stdDev, float alpha)
    {
        int count = x.Length;
        int scratchN = x.Length;
        var output = new Complex32[Math.Max(count, 1)];
        var variance = new Variance32[Math.Max(count, 1)];
        var scratch = new Complex32[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (Complex32* px = x)
        fixed (Complex32* ps = stdDev)
        fixed (Complex32* po = output)
        fixed (Variance32* pv = variance)
        fixed (Complex32* pc = scratch)
        {
            status = Native.rm_czt_frft_u_f32(px, (nuint)x.Length, ps, (nuint)stdDev.Length, alpha, po, (nuint)count, pv, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return new Uncertain32(Trim(output, count), Trim(variance, count));
    }

    /// <summary>Call <c>rm_czt_dtft_band_u_f32</c>.</summary>
    public static Uncertain32 DtftBandU(ReadOnlySpan<Complex32> x, ReadOnlySpan<Complex32> stdDev, float start, float step, int m)
    {
        int count = CheckCount(m, "m");
        int scratchN = x.Length;
        var output = new Complex32[Math.Max(count, 1)];
        var variance = new Variance32[Math.Max(count, 1)];
        var scratch = new Complex32[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (Complex32* px = x)
        fixed (Complex32* ps = stdDev)
        fixed (Complex32* po = output)
        fixed (Variance32* pv = variance)
        fixed (Complex32* pc = scratch)
        {
            status = Native.rm_czt_dtft_band_u_f32(px, (nuint)x.Length, ps, (nuint)stdDev.Length, start, step, po, (nuint)count, pv, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return new Uncertain32(Trim(output, count), Trim(variance, count));
    }

    /// <summary>Call <c>rm_czt_dtft_band_real_u_f32</c>.</summary>
    public static Uncertain32 DtftBandRealU(ReadOnlySpan<float> x, ReadOnlySpan<float> stdDev, float start, float step, int m)
    {
        int count = CheckCount(m, "m");
        int scratchN = x.Length;
        var output = new Complex32[Math.Max(count, 1)];
        var variance = new Variance32[Math.Max(count, 1)];
        var scratch = new Complex32[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (float* px = x)
        fixed (float* ps = stdDev)
        fixed (Complex32* po = output)
        fixed (Variance32* pv = variance)
        fixed (Complex32* pc = scratch)
        {
            status = Native.rm_czt_dtft_band_real_u_f32(px, (nuint)x.Length, ps, (nuint)stdDev.Length, start, step, po, (nuint)count, pv, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return new Uncertain32(Trim(output, count), Trim(variance, count));
    }

    /// <summary>Call <c>rm_czt_zoom_fft_u_f32</c>.</summary>
    public static Uncertain32 ZoomFftU(ReadOnlySpan<float> x, ReadOnlySpan<float> stdDev, float low, float high, float rate, bool includeHigh, int m)
    {
        int count = CheckCount(m, "m");
        int scratchN = x.Length;
        var output = new Complex32[Math.Max(count, 1)];
        var variance = new Variance32[Math.Max(count, 1)];
        var scratch = new Complex32[Math.Max(ScratchCount(scratchN, count), 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (float* px = x)
        fixed (float* ps = stdDev)
        fixed (Complex32* po = output)
        fixed (Variance32* pv = variance)
        fixed (Complex32* pc = scratch)
        {
            status = Native.rm_czt_zoom_fft_u_f32(px, (nuint)x.Length, ps, (nuint)stdDev.Length, low, high, rate, includeHigh ? 1 : 0, po, (nuint)count, pv, (nuint)count, pc, (nuint)scratch.Length, detail);
        }

        Check(status, detail);
        return new Uncertain32(Trim(output, count), Trim(variance, count));
    }

    /// <summary>Call <c>rm_czt_band_frequencies_f32</c>.</summary>
    public static float[] BandFrequencies(float low, float high, bool includeHigh, int m)
    {
        int count = CheckCount(m, "m");
        var output = new float[Math.Max(count, 1)];
        byte* detail = stackalloc byte[DetailSize];
        int status;
        fixed (float* po = output)
        {
            status = Native.rm_czt_band_frequencies_f32(low, high, includeHigh ? 1 : 0, po, (nuint)count, detail);
        }

        Check(status, detail);
        return Trim(output, count);
    }

    /// <summary>Call <c>rm_czt_amplitude_phase_u_f32</c>.</summary>
    public static AmplitudePhase32 AmplitudePhaseU(Complex32 value, Variance32 variance)
    {
        float amplitude;
        float phase;
        byte* detail = stackalloc byte[DetailSize];
        int status = Native.rm_czt_amplitude_phase_u_f32(value, variance, &amplitude, &phase, detail);
        Check(status, detail);
        return new AmplitudePhase32(amplitude, phase);
    }
}
