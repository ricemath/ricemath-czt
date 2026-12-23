package com.ricemath.czt;

import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.reflect.Array;
import java.util.ArrayList;
import java.util.List;
import java.util.OptionalLong;

/**
 * The functions of the chirp z-transform library.
 *
 * <p>A complex array holds pairs: the real part, then the imaginary part. A variance array holds
 * triples: the real part, the imaginary part and the covariance. Each function has a form for
 * {@code double} and a form for {@code float}. A function with the name end {@code U} takes the
 * standard uncertainty of each sample and gives the variance of each output. The functions are safe
 * to call from more than one thread.
 */
public final class Czt {
    /** A complex number that is passed by value. */
    private record Cx(double re, double im) {
    }

    private Czt() {
    }

    private static Object sc(boolean f32, double value) {
        return f32 ? (Object) (float) value : (Object) value;
    }

    private static MemorySegment in(Arena arena, boolean f32, Object array) {
        return f32 ? arena.allocateFrom(ValueLayout.JAVA_FLOAT, (float[]) array)
                : arena.allocateFrom(ValueLayout.JAVA_DOUBLE, (double[]) array);
    }

    private static Object back(MemorySegment segment, boolean f32) {
        return f32 ? (Object) segment.toArray(ValueLayout.JAVA_FLOAT)
                : (Object) segment.toArray(ValueLayout.JAVA_DOUBLE);
    }

    private static Native.Struct struct(Arena arena, boolean f32, Cx value) {
        MemoryLayout layout = f32
                ? MemoryLayout.structLayout(ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT)
                : MemoryLayout.structLayout(ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE);
        MemorySegment segment = arena.allocate(layout);
        if (f32) {
            segment.set(ValueLayout.JAVA_FLOAT, 0, (float) value.re());
            segment.set(ValueLayout.JAVA_FLOAT, 4, (float) value.im());
        } else {
            segment.set(ValueLayout.JAVA_DOUBLE, 0, value.re());
            segment.set(ValueLayout.JAVA_DOUBLE, 8, value.im());
        }
        return new Native.Struct(segment, layout);
    }

    private static CztException bad(String name, String reason) {
        return new CztException(ErrorKind.INVALID_INPUT, name, reason);
    }

    private static long scratchOf(long n, long m) {
        OptionalLong need = cztScratchLen(n, m);
        return need.isPresent() ? need.getAsLong() : 0;
    }

    private static Object[] run(String base, boolean f32, Object x, boolean xComplex, Object sd,
            Object[] mid, int m, int width, boolean withVariance, long scratchN) {
        if (m < 0) {
            throw bad("m", "must not be negative");
        }
        int size = f32 ? 4 : 8;
        int xLen = x == null ? 0 : Array.getLength(x);
        if (xComplex && xLen % 2 != 0) {
            throw new CztException(ErrorKind.LENGTH, "x", "must hold pairs of numbers");
        }
        long items = xComplex ? xLen / 2 : xLen;
        try (Arena arena = Arena.ofConfined()) {
            List<Object> args = new ArrayList<>();
            if (x != null) {
                args.add(in(arena, f32, x));
                args.add(items);
            }
            if (sd != null) {
                int sdLen = Array.getLength(sd);
                args.add(in(arena, f32, sd));
                args.add((long) (xComplex ? sdLen / 2 : sdLen));
            }
            for (Object item : mid) {
                args.add(item instanceof Cx c ? struct(arena, f32, c) : item);
            }
            MemorySegment out = arena.allocate((long) m * width * size, size);
            args.add(out);
            args.add((long) m);
            MemorySegment variance = null;
            if (withVariance) {
                variance = arena.allocate((long) m * 3 * size, size);
                args.add(variance);
                args.add((long) m);
            }
            if (scratchN >= 0) {
                long count = scratchN + m + (m == 0 ? 0 : scratchOf(scratchN, m));
                args.add(arena.allocate(count * 2 * size, size));
                args.add(count);
            }
            Native.call(arena, "rm_czt_" + base + (f32 ? "_f32" : ""), args.toArray());
            return new Object[] {back(out, f32), variance == null ? null : back(variance, f32)};
        }
    }

    private static Object[] runBatch(boolean f32, Object x, int n, Object start, Object step, int m) {
        if (n <= 0) {
            throw bad("n", "must be above zero");
        }
        if (m < 0) {
            throw bad("m", "must not be negative");
        }
        long rows = Array.getLength(x) / 2 / n;
        long total = rows * m;
        if (total > Integer.MAX_VALUE) {
            throw new CztException(ErrorKind.OVERFLOW, "m", "the result is too large");
        }
        return run("czt_batch", f32, x, true, null, new Object[] {(long) n, start, step}, (int) total,
                2, false, n);
    }

    /**
     * Return the scratch size that {@code czt} needs.
     *
     * @param n the number of samples
     * @param m the number of outputs
     * @return the size in complex items, or empty when the size does not fit
     */
    public static OptionalLong cztScratchLen(long n, long m) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            try {
                Native.call(arena, "rm_czt_czt_scratch_len", n, m, out);
            } catch (CztException error) {
                return OptionalLong.empty();
            }
            return OptionalLong.of(out.get(ValueLayout.JAVA_LONG, 0));
        }
    }

    /**
     * Compute the uncertainty of the amplitude and of the phase of a value from its variance.
     *
     * @param re the real part of the value
     * @param im the imaginary part of the value
     * @param varRe the variance of the real part
     * @param varIm the variance of the imaginary part
     * @param cov the covariance of the two parts
     * @return the uncertainty of the amplitude and of the phase
     * @throws CztException when the C library rejects an input
     */
    public static AmplitudePhase amplitudePhaseU(double re, double im, double varRe, double varIm,
            double cov) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment amplitude = arena.allocate(8, 8);
            MemorySegment phase = arena.allocate(8, 8);
            Native.call(arena, "rm_czt_amplitude_phase_u", struct(arena, false, new Cx(re, im)),
                    varianceStruct(arena, varRe, varIm, cov), amplitude, phase);
            return new AmplitudePhase(amplitude.get(ValueLayout.JAVA_DOUBLE, 0),
                    phase.get(ValueLayout.JAVA_DOUBLE, 0));
        }
    }

    /**
     * Compute the uncertainty of the amplitude and of the phase of a value from its variance, for floats.
     *
     * @param re the real part of the value
     * @param im the imaginary part of the value
     * @param varRe the variance of the real part
     * @param varIm the variance of the imaginary part
     * @param cov the covariance of the two parts
     * @return the uncertainty of the amplitude and of the phase
     * @throws CztException when the C library rejects an input
     */
    public static AmplitudePhase32 amplitudePhaseU(float re, float im, float varRe, float varIm,
            float cov) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment amplitude = arena.allocate(4, 4);
            MemorySegment phase = arena.allocate(4, 4);
            MemoryLayout layout = MemoryLayout.structLayout(ValueLayout.JAVA_FLOAT,
                    ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT);
            MemorySegment variance = arena.allocate(layout);
            variance.set(ValueLayout.JAVA_FLOAT, 0, varRe);
            variance.set(ValueLayout.JAVA_FLOAT, 4, varIm);
            variance.set(ValueLayout.JAVA_FLOAT, 8, cov);
            Native.call(arena, "rm_czt_amplitude_phase_u_f32", struct(arena, true, new Cx(re, im)),
                    new Native.Struct(variance, layout), amplitude, phase);
            return new AmplitudePhase32(amplitude.get(ValueLayout.JAVA_FLOAT, 0),
                    phase.get(ValueLayout.JAVA_FLOAT, 0));
        }
    }

    private static Native.Struct varianceStruct(Arena arena, double re, double im, double cov) {
        MemoryLayout layout = MemoryLayout.structLayout(ValueLayout.JAVA_DOUBLE,
                ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE);
        MemorySegment segment = arena.allocate(layout);
        segment.set(ValueLayout.JAVA_DOUBLE, 0, re);
        segment.set(ValueLayout.JAVA_DOUBLE, 8, im);
        segment.set(ValueLayout.JAVA_DOUBLE, 16, cov);
        return new Native.Struct(segment, layout);
    }

    /**
     * Transform the samples by the defining sum.
     *
     * @param x the complex samples as pairs: real part, imaginary part
     * @param start the first frequency, in cycles per sample
     * @param step the distance between frequencies, in cycles per sample
     * @param m the number of outputs, not negative
     * @return the outputs as pairs: real part, imaginary part
     * @throws CztException when the C library rejects an input
     */
    public static double[] cztDirect(double[] x, double start, double step, int m) {
        return (double[]) run("czt_direct", false, x, true, null, new Object[] {sc(false, start), sc(false, step)}, m, 2, false, -1)[0];
    }

    /**
     * Transform the samples by the defining sum.
     *
     * @param x the complex samples as pairs: real part, imaginary part
     * @param start the first frequency, in cycles per sample
     * @param step the distance between frequencies, in cycles per sample
     * @param m the number of outputs, not negative
     * @return the outputs as pairs: real part, imaginary part
     * @throws CztException when the C library rejects an input
     */
    public static float[] cztDirect(float[] x, float start, float step, int m) {
        return (float[]) run("czt_direct", true, x, true, null, new Object[] {sc(true, start), sc(true, step)}, m, 2, false, -1)[0];
    }

    /**
     * Transform the samples by the fast method of Bluestein.
     *
     * @param x the complex samples as pairs: real part, imaginary part
     * @param start the first frequency, in cycles per sample
     * @param step the distance between frequencies, in cycles per sample
     * @param m the number of outputs, not negative
     * @return the outputs as pairs: real part, imaginary part
     * @throws CztException when the C library rejects an input
     */
    public static double[] czt(double[] x, double start, double step, int m) {
        return (double[]) run("czt", false, x, true, null, new Object[] {sc(false, start), sc(false, step)}, m, 2, false, x.length / 2)[0];
    }

    /**
     * Transform the samples by the fast method of Bluestein.
     *
     * @param x the complex samples as pairs: real part, imaginary part
     * @param start the first frequency, in cycles per sample
     * @param step the distance between frequencies, in cycles per sample
     * @param m the number of outputs, not negative
     * @return the outputs as pairs: real part, imaginary part
     * @throws CztException when the C library rejects an input
     */
    public static float[] czt(float[] x, float start, float step, int m) {
        return (float[]) run("czt", true, x, true, null, new Object[] {sc(true, start), sc(true, step)}, m, 2, false, x.length / 2)[0];
    }

    /**
     * Transform the samples on a spiral, at the points a times w to the power minus k.
     *
     * @param x the complex samples as pairs: real part, imaginary part
     * @param aRe the real part of the start point of the spiral, not zero with aIm
     * @param aIm the imaginary part of the start point of the spiral
     * @param wRe the real part of the ratio of the spiral
     * @param wIm the imaginary part of the ratio of the spiral
     * @param m the number of outputs, not negative
     * @return the outputs as pairs: real part, imaginary part
     * @throws CztException when the C library rejects an input
     */
    public static double[] cztSpiral(double[] x, double aRe, double aIm, double wRe, double wIm, int m) {
        return (double[]) run("czt_spiral", false, x, true, null, new Object[] {new Cx(aRe, aIm), new Cx(wRe, wIm)}, m, 2, false, x.length / 2)[0];
    }

    /**
     * Transform the samples on a spiral, at the points a times w to the power minus k.
     *
     * @param x the complex samples as pairs: real part, imaginary part
     * @param aRe the real part of the start point of the spiral, not zero with aIm
     * @param aIm the imaginary part of the start point of the spiral
     * @param wRe the real part of the ratio of the spiral
     * @param wIm the imaginary part of the ratio of the spiral
     * @param m the number of outputs, not negative
     * @return the outputs as pairs: real part, imaginary part
     * @throws CztException when the C library rejects an input
     */
    public static float[] cztSpiral(float[] x, float aRe, float aIm, float wRe, float wIm, int m) {
        return (float[]) run("czt_spiral", true, x, true, null, new Object[] {new Cx(aRe, aIm), new Cx(wRe, wIm)}, m, 2, false, x.length / 2)[0];
    }

    /**
     * Return equally spaced frequencies of a band.
     *
     * @param low the lowest frequency of the band
     * @param high the highest frequency of the band
     * @param includeHigh true to include the frequency high
     * @param m the number of outputs, not negative
     * @return the frequencies
     * @throws CztException when the C library rejects an input
     */
    public static double[] bandFrequencies(double low, double high, boolean includeHigh, int m) {
        return (double[]) run("band_frequencies", false, null, false, null, new Object[] {sc(false, low), sc(false, high), includeHigh ? 1 : 0}, m, 1, false, -1)[0];
    }

    /**
     * Return equally spaced frequencies of a band.
     *
     * @param low the lowest frequency of the band
     * @param high the highest frequency of the band
     * @param includeHigh true to include the frequency high
     * @param m the number of outputs, not negative
     * @return the frequencies
     * @throws CztException when the C library rejects an input
     */
    public static float[] bandFrequencies(float low, float high, boolean includeHigh, int m) {
        return (float[]) run("band_frequencies", true, null, false, null, new Object[] {sc(true, low), sc(true, high), includeHigh ? 1 : 0}, m, 1, false, -1)[0];
    }

    /**
     * Transform a real signal in a band.
     *
     * @param x the real samples
     * @param low the lowest frequency of the band
     * @param high the highest frequency of the band
     * @param rate the sample rate, in the unit of the band
     * @param includeHigh true to include the frequency high
     * @param m the number of outputs, not negative
     * @return the outputs as pairs: real part, imaginary part
     * @throws CztException when the C library rejects an input
     */
    public static double[] zoomFft(double[] x, double low, double high, double rate, boolean includeHigh, int m) {
        return (double[]) run("zoom_fft", false, x, false, null, new Object[] {sc(false, low), sc(false, high), sc(false, rate), includeHigh ? 1 : 0}, m, 2, false, x.length)[0];
    }

    /**
     * Transform a real signal in a band.
     *
     * @param x the real samples
     * @param low the lowest frequency of the band
     * @param high the highest frequency of the band
     * @param rate the sample rate, in the unit of the band
     * @param includeHigh true to include the frequency high
     * @param m the number of outputs, not negative
     * @return the outputs as pairs: real part, imaginary part
     * @throws CztException when the C library rejects an input
     */
    public static float[] zoomFft(float[] x, float low, float high, float rate, boolean includeHigh, int m) {
        return (float[]) run("zoom_fft", true, x, false, null, new Object[] {sc(true, low), sc(true, high), sc(true, rate), includeHigh ? 1 : 0}, m, 2, false, x.length)[0];
    }

    /**
     * Compute the fractional Fourier sum of the samples.
     *
     * @param x the complex samples as pairs: real part, imaginary part
     * @param alpha the fractional step, in cycles per sample and output index
     * @return the outputs as pairs: real part, imaginary part
     * @throws CztException when the C library rejects an input
     */
    public static double[] frft(double[] x, double alpha) {
        return (double[]) run("frft", false, x, true, null, new Object[] {sc(false, alpha)}, x.length / 2, 2, false, x.length / 2)[0];
    }

    /**
     * Compute the fractional Fourier sum of the samples.
     *
     * @param x the complex samples as pairs: real part, imaginary part
     * @param alpha the fractional step, in cycles per sample and output index
     * @return the outputs as pairs: real part, imaginary part
     * @throws CztException when the C library rejects an input
     */
    public static float[] frft(float[] x, float alpha) {
        return (float[]) run("frft", true, x, true, null, new Object[] {sc(true, alpha)}, x.length / 2, 2, false, x.length / 2)[0];
    }

    /**
     * Compute the inverse of the fractional sum at alpha equal to one over n.
     *
     * @param x the complex samples as pairs: real part, imaginary part
     * @return the outputs as pairs: real part, imaginary part
     * @throws CztException when the C library rejects an input
     */
    public static double[] frftInverse(double[] x) {
        return (double[]) run("frft_inverse", false, x, true, null, new Object[] {}, x.length / 2, 2, false, x.length / 2)[0];
    }

    /**
     * Compute the inverse of the fractional sum at alpha equal to one over n.
     *
     * @param x the complex samples as pairs: real part, imaginary part
     * @return the outputs as pairs: real part, imaginary part
     * @throws CztException when the C library rejects an input
     */
    public static float[] frftInverse(float[] x) {
        return (float[]) run("frft_inverse", true, x, true, null, new Object[] {}, x.length / 2, 2, false, x.length / 2)[0];
    }

    /**
     * Compute the spectrum of complex samples in a band, in cycles per sample.
     *
     * @param x the complex samples as pairs: real part, imaginary part
     * @param start the first frequency, in cycles per sample
     * @param step the distance between frequencies, in cycles per sample
     * @param m the number of outputs, not negative
     * @return the outputs as pairs: real part, imaginary part
     * @throws CztException when the C library rejects an input
     */
    public static double[] dtftBand(double[] x, double start, double step, int m) {
        return (double[]) run("dtft_band", false, x, true, null, new Object[] {sc(false, start), sc(false, step)}, m, 2, false, x.length / 2)[0];
    }

    /**
     * Compute the spectrum of complex samples in a band, in cycles per sample.
     *
     * @param x the complex samples as pairs: real part, imaginary part
     * @param start the first frequency, in cycles per sample
     * @param step the distance between frequencies, in cycles per sample
     * @param m the number of outputs, not negative
     * @return the outputs as pairs: real part, imaginary part
     * @throws CztException when the C library rejects an input
     */
    public static float[] dtftBand(float[] x, float start, float step, int m) {
        return (float[]) run("dtft_band", true, x, true, null, new Object[] {sc(true, start), sc(true, step)}, m, 2, false, x.length / 2)[0];
    }

    /**
     * Compute the spectrum of real samples in a band, in cycles per sample.
     *
     * @param x the real samples
     * @param start the first frequency, in cycles per sample
     * @param step the distance between frequencies, in cycles per sample
     * @param m the number of outputs, not negative
     * @return the outputs as pairs: real part, imaginary part
     * @throws CztException when the C library rejects an input
     */
    public static double[] dtftBandReal(double[] x, double start, double step, int m) {
        return (double[]) run("dtft_band_real", false, x, false, null, new Object[] {sc(false, start), sc(false, step)}, m, 2, false, x.length)[0];
    }

    /**
     * Compute the spectrum of real samples in a band, in cycles per sample.
     *
     * @param x the real samples
     * @param start the first frequency, in cycles per sample
     * @param step the distance between frequencies, in cycles per sample
     * @param m the number of outputs, not negative
     * @return the outputs as pairs: real part, imaginary part
     * @throws CztException when the C library rejects an input
     */
    public static float[] dtftBandReal(float[] x, float start, float step, int m) {
        return (float[]) run("dtft_band_real", true, x, false, null, new Object[] {sc(true, start), sc(true, step)}, m, 2, false, x.length)[0];
    }

    /**
     * Transform rows of n samples that share one chirp. The rows follow one another.
     *
     * @param x the complex samples as pairs: real part, imaginary part
     * @param n the number of samples in one row, above zero
     * @param start the first frequency, in cycles per sample
     * @param step the distance between frequencies, in cycles per sample
     * @param m the number of outputs, not negative
     * @return the outputs as pairs: real part, imaginary part
     * @throws CztException when the C library rejects an input
     */
    public static double[] cztBatch(double[] x, int n, double start, double step, int m) {
        return (double[]) runBatch(false, x, n, sc(false, start), sc(false, step), m)[0];
    }

    /**
     * Transform rows of n samples that share one chirp. The rows follow one another.
     *
     * @param x the complex samples as pairs: real part, imaginary part
     * @param n the number of samples in one row, above zero
     * @param start the first frequency, in cycles per sample
     * @param step the distance between frequencies, in cycles per sample
     * @param m the number of outputs, not negative
     * @return the outputs as pairs: real part, imaginary part
     * @throws CztException when the C library rejects an input
     */
    public static float[] cztBatch(float[] x, int n, float start, float step, int m) {
        return (float[]) runBatch(true, x, n, sc(true, start), sc(true, step), m)[0];
    }

    /**
     * Transform the samples and give the variance of each output.
     *
     * @param x the complex samples as pairs: real part, imaginary part
     * @param sd the standard uncertainty of each sample, in the same layout as x
     * @param start the first frequency, in cycles per sample
     * @param step the distance between frequencies, in cycles per sample
     * @param m the number of outputs, not negative
     * @return the outputs and their variances
     * @throws CztException when the C library rejects an input
     */
    public static Uncertain cztU(double[] x, double[] sd, double start, double step, int m) {
        Object[] r = run("czt_u", false, x, true, sd, new Object[] {sc(false, start), sc(false, step)}, m, 2, true, x.length / 2);
        return new Uncertain((double[]) r[0], (double[]) r[1]);
    }

    /**
     * Transform the samples and give the variance of each output.
     *
     * @param x the complex samples as pairs: real part, imaginary part
     * @param sd the standard uncertainty of each sample, in the same layout as x
     * @param start the first frequency, in cycles per sample
     * @param step the distance between frequencies, in cycles per sample
     * @param m the number of outputs, not negative
     * @return the outputs and their variances
     * @throws CztException when the C library rejects an input
     */
    public static Uncertain32 cztU(float[] x, float[] sd, float start, float step, int m) {
        Object[] r = run("czt_u", true, x, true, sd, new Object[] {sc(true, start), sc(true, step)}, m, 2, true, x.length / 2);
        return new Uncertain32((float[]) r[0], (float[]) r[1]);
    }

    /**
     * Compute the fractional Fourier sum and the variance of each output.
     *
     * @param x the complex samples as pairs: real part, imaginary part
     * @param sd the standard uncertainty of each sample, in the same layout as x
     * @param alpha the fractional step, in cycles per sample and output index
     * @return the outputs and their variances
     * @throws CztException when the C library rejects an input
     */
    public static Uncertain frftU(double[] x, double[] sd, double alpha) {
        Object[] r = run("frft_u", false, x, true, sd, new Object[] {sc(false, alpha)}, x.length / 2, 2, true, x.length / 2);
        return new Uncertain((double[]) r[0], (double[]) r[1]);
    }

    /**
     * Compute the fractional Fourier sum and the variance of each output.
     *
     * @param x the complex samples as pairs: real part, imaginary part
     * @param sd the standard uncertainty of each sample, in the same layout as x
     * @param alpha the fractional step, in cycles per sample and output index
     * @return the outputs and their variances
     * @throws CztException when the C library rejects an input
     */
    public static Uncertain32 frftU(float[] x, float[] sd, float alpha) {
        Object[] r = run("frft_u", true, x, true, sd, new Object[] {sc(true, alpha)}, x.length / 2, 2, true, x.length / 2);
        return new Uncertain32((float[]) r[0], (float[]) r[1]);
    }

    /**
     * Compute the band spectrum of complex samples and the variance of each output.
     *
     * @param x the complex samples as pairs: real part, imaginary part
     * @param sd the standard uncertainty of each sample, in the same layout as x
     * @param start the first frequency, in cycles per sample
     * @param step the distance between frequencies, in cycles per sample
     * @param m the number of outputs, not negative
     * @return the outputs and their variances
     * @throws CztException when the C library rejects an input
     */
    public static Uncertain dtftBandU(double[] x, double[] sd, double start, double step, int m) {
        Object[] r = run("dtft_band_u", false, x, true, sd, new Object[] {sc(false, start), sc(false, step)}, m, 2, true, x.length / 2);
        return new Uncertain((double[]) r[0], (double[]) r[1]);
    }

    /**
     * Compute the band spectrum of complex samples and the variance of each output.
     *
     * @param x the complex samples as pairs: real part, imaginary part
     * @param sd the standard uncertainty of each sample, in the same layout as x
     * @param start the first frequency, in cycles per sample
     * @param step the distance between frequencies, in cycles per sample
     * @param m the number of outputs, not negative
     * @return the outputs and their variances
     * @throws CztException when the C library rejects an input
     */
    public static Uncertain32 dtftBandU(float[] x, float[] sd, float start, float step, int m) {
        Object[] r = run("dtft_band_u", true, x, true, sd, new Object[] {sc(true, start), sc(true, step)}, m, 2, true, x.length / 2);
        return new Uncertain32((float[]) r[0], (float[]) r[1]);
    }

    /**
     * Compute the band spectrum of real samples and the variance of each output.
     *
     * @param x the real samples
     * @param sd the standard uncertainty of each sample, in the same layout as x
     * @param start the first frequency, in cycles per sample
     * @param step the distance between frequencies, in cycles per sample
     * @param m the number of outputs, not negative
     * @return the outputs and their variances
     * @throws CztException when the C library rejects an input
     */
    public static Uncertain dtftBandRealU(double[] x, double[] sd, double start, double step, int m) {
        Object[] r = run("dtft_band_real_u", false, x, false, sd, new Object[] {sc(false, start), sc(false, step)}, m, 2, true, x.length);
        return new Uncertain((double[]) r[0], (double[]) r[1]);
    }

    /**
     * Compute the band spectrum of real samples and the variance of each output.
     *
     * @param x the real samples
     * @param sd the standard uncertainty of each sample, in the same layout as x
     * @param start the first frequency, in cycles per sample
     * @param step the distance between frequencies, in cycles per sample
     * @param m the number of outputs, not negative
     * @return the outputs and their variances
     * @throws CztException when the C library rejects an input
     */
    public static Uncertain32 dtftBandRealU(float[] x, float[] sd, float start, float step, int m) {
        Object[] r = run("dtft_band_real_u", true, x, false, sd, new Object[] {sc(true, start), sc(true, step)}, m, 2, true, x.length);
        return new Uncertain32((float[]) r[0], (float[]) r[1]);
    }

    /**
     * Transform a real signal in a band and give the variance of each output.
     *
     * @param x the real samples
     * @param sd the standard uncertainty of each sample, in the same layout as x
     * @param low the lowest frequency of the band
     * @param high the highest frequency of the band
     * @param rate the sample rate, in the unit of the band
     * @param includeHigh true to include the frequency high
     * @param m the number of outputs, not negative
     * @return the outputs and their variances
     * @throws CztException when the C library rejects an input
     */
    public static Uncertain zoomFftU(double[] x, double[] sd, double low, double high, double rate, boolean includeHigh, int m) {
        Object[] r = run("zoom_fft_u", false, x, false, sd, new Object[] {sc(false, low), sc(false, high), sc(false, rate), includeHigh ? 1 : 0}, m, 2, true, x.length);
        return new Uncertain((double[]) r[0], (double[]) r[1]);
    }

    /**
     * Transform a real signal in a band and give the variance of each output.
     *
     * @param x the real samples
     * @param sd the standard uncertainty of each sample, in the same layout as x
     * @param low the lowest frequency of the band
     * @param high the highest frequency of the band
     * @param rate the sample rate, in the unit of the band
     * @param includeHigh true to include the frequency high
     * @param m the number of outputs, not negative
     * @return the outputs and their variances
     * @throws CztException when the C library rejects an input
     */
    public static Uncertain32 zoomFftU(float[] x, float[] sd, float low, float high, float rate, boolean includeHigh, int m) {
        Object[] r = run("zoom_fft_u", true, x, false, sd, new Object[] {sc(true, low), sc(true, high), sc(true, rate), includeHigh ? 1 : 0}, m, 2, true, x.length);
        return new Uncertain32((float[]) r[0], (float[]) r[1]);
    }

}
