using System.Runtime.InteropServices;

namespace RiceMath.Czt;

internal static unsafe partial class Native
{
    internal const string Library = "ricemath_czt_capi";

    [LibraryImport(Library)]
    internal static partial int rm_czt_czt_direct(Complex64* x, nuint xLen, double start, double step, Complex64* output, nuint outputLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_czt(Complex64* x, nuint xLen, double start, double step, Complex64* output, nuint outputLen, Complex64* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_czt_spiral(Complex64* x, nuint xLen, Complex64 a, Complex64 w, Complex64* output, nuint outputLen, Complex64* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_zoom_fft(double* x, nuint xLen, double low, double high, double rate, int includeHigh, Complex64* output, nuint outputLen, Complex64* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_frft(Complex64* x, nuint xLen, double alpha, Complex64* output, nuint outputLen, Complex64* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_frft_inverse(Complex64* x, nuint xLen, Complex64* output, nuint outputLen, Complex64* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_dtft_band(Complex64* x, nuint xLen, double start, double step, Complex64* output, nuint outputLen, Complex64* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_dtft_band_real(double* x, nuint xLen, double start, double step, Complex64* output, nuint outputLen, Complex64* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_czt_batch(Complex64* x, nuint xLen, nuint n, double start, double step, Complex64* output, nuint outputLen, Complex64* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_czt_u(Complex64* x, nuint xLen, Complex64* stdDev, nuint stdDevLen, double start, double step, Complex64* output, nuint outputLen, Variance64* variance, nuint varianceLen, Complex64* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_frft_u(Complex64* x, nuint xLen, Complex64* stdDev, nuint stdDevLen, double alpha, Complex64* output, nuint outputLen, Variance64* variance, nuint varianceLen, Complex64* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_dtft_band_u(Complex64* x, nuint xLen, Complex64* stdDev, nuint stdDevLen, double start, double step, Complex64* output, nuint outputLen, Variance64* variance, nuint varianceLen, Complex64* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_dtft_band_real_u(double* x, nuint xLen, double* stdDev, nuint stdDevLen, double start, double step, Complex64* output, nuint outputLen, Variance64* variance, nuint varianceLen, Complex64* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_zoom_fft_u(double* x, nuint xLen, double* stdDev, nuint stdDevLen, double low, double high, double rate, int includeHigh, Complex64* output, nuint outputLen, Variance64* variance, nuint varianceLen, Complex64* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_band_frequencies(double low, double high, int includeHigh, double* output, nuint outputLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_amplitude_phase_u(Complex64 value, Variance64 variance, double* amplitude, double* phase, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_czt_direct_f32(Complex32* x, nuint xLen, float start, float step, Complex32* output, nuint outputLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_czt_f32(Complex32* x, nuint xLen, float start, float step, Complex32* output, nuint outputLen, Complex32* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_czt_spiral_f32(Complex32* x, nuint xLen, Complex32 a, Complex32 w, Complex32* output, nuint outputLen, Complex32* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_zoom_fft_f32(float* x, nuint xLen, float low, float high, float rate, int includeHigh, Complex32* output, nuint outputLen, Complex32* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_frft_f32(Complex32* x, nuint xLen, float alpha, Complex32* output, nuint outputLen, Complex32* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_frft_inverse_f32(Complex32* x, nuint xLen, Complex32* output, nuint outputLen, Complex32* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_dtft_band_f32(Complex32* x, nuint xLen, float start, float step, Complex32* output, nuint outputLen, Complex32* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_dtft_band_real_f32(float* x, nuint xLen, float start, float step, Complex32* output, nuint outputLen, Complex32* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_czt_batch_f32(Complex32* x, nuint xLen, nuint n, float start, float step, Complex32* output, nuint outputLen, Complex32* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_czt_u_f32(Complex32* x, nuint xLen, Complex32* stdDev, nuint stdDevLen, float start, float step, Complex32* output, nuint outputLen, Variance32* variance, nuint varianceLen, Complex32* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_frft_u_f32(Complex32* x, nuint xLen, Complex32* stdDev, nuint stdDevLen, float alpha, Complex32* output, nuint outputLen, Variance32* variance, nuint varianceLen, Complex32* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_dtft_band_u_f32(Complex32* x, nuint xLen, Complex32* stdDev, nuint stdDevLen, float start, float step, Complex32* output, nuint outputLen, Variance32* variance, nuint varianceLen, Complex32* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_dtft_band_real_u_f32(float* x, nuint xLen, float* stdDev, nuint stdDevLen, float start, float step, Complex32* output, nuint outputLen, Variance32* variance, nuint varianceLen, Complex32* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_zoom_fft_u_f32(float* x, nuint xLen, float* stdDev, nuint stdDevLen, float low, float high, float rate, int includeHigh, Complex32* output, nuint outputLen, Variance32* variance, nuint varianceLen, Complex32* scratch, nuint scratchLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_band_frequencies_f32(float low, float high, int includeHigh, float* output, nuint outputLen, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_amplitude_phase_u_f32(Complex32 value, Variance32 variance, float* amplitude, float* phase, byte* detail);

    [LibraryImport(Library)]
    internal static partial int rm_czt_czt_scratch_len(nuint n, nuint m, nuint* output, byte* detail);

    [LibraryImport(Library)]
    internal static partial nuint rm_czt_status_message(int status, byte* buffer, nuint size);
}
