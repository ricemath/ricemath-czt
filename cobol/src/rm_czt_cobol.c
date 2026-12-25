/* Pointer-argument entry points of the C library for COBOL.
 * GnuCOBOL passes a float BY VALUE as a double and cannot pass a struct by value,
 * so each function with a float or struct scalar takes that scalar by pointer here. */
#include "ricemath_czt.h"

int32_t rmcobol_czt_spiral(const rm_czt_complex64 *x, size_t x_len, const rm_czt_complex64 *a, const rm_czt_complex64 *w, rm_czt_complex64 *out, size_t out_len, rm_czt_complex64 *scratch, size_t scratch_len, rm_czt_detail *detail);
int32_t rmcobol_czt_spiral(const rm_czt_complex64 *x, size_t x_len, const rm_czt_complex64 *a, const rm_czt_complex64 *w, rm_czt_complex64 *out, size_t out_len, rm_czt_complex64 *scratch, size_t scratch_len, rm_czt_detail *detail)
{
    return rm_czt_czt_spiral(x, x_len, *a, *w, out, out_len, scratch, scratch_len, detail);
}

int32_t rmcobol_czt_direct_f32(const rm_czt_complex32 *x, size_t x_len, const float *start, const float *step, rm_czt_complex32 *out, size_t out_len, rm_czt_detail *detail);
int32_t rmcobol_czt_direct_f32(const rm_czt_complex32 *x, size_t x_len, const float *start, const float *step, rm_czt_complex32 *out, size_t out_len, rm_czt_detail *detail)
{
    return rm_czt_czt_direct_f32(x, x_len, *start, *step, out, out_len, detail);
}

int32_t rmcobol_czt_f32(const rm_czt_complex32 *x, size_t x_len, const float *start, const float *step, rm_czt_complex32 *out, size_t out_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail);
int32_t rmcobol_czt_f32(const rm_czt_complex32 *x, size_t x_len, const float *start, const float *step, rm_czt_complex32 *out, size_t out_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail)
{
    return rm_czt_czt_f32(x, x_len, *start, *step, out, out_len, scratch, scratch_len, detail);
}

int32_t rmcobol_czt_spiral_f32(const rm_czt_complex32 *x, size_t x_len, const rm_czt_complex32 *a, const rm_czt_complex32 *w, rm_czt_complex32 *out, size_t out_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail);
int32_t rmcobol_czt_spiral_f32(const rm_czt_complex32 *x, size_t x_len, const rm_czt_complex32 *a, const rm_czt_complex32 *w, rm_czt_complex32 *out, size_t out_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail)
{
    return rm_czt_czt_spiral_f32(x, x_len, *a, *w, out, out_len, scratch, scratch_len, detail);
}

int32_t rmcobol_band_frequencies_f32(const float *low, const float *high, int32_t include_high, float *out, size_t out_len, rm_czt_detail *detail);
int32_t rmcobol_band_frequencies_f32(const float *low, const float *high, int32_t include_high, float *out, size_t out_len, rm_czt_detail *detail)
{
    return rm_czt_band_frequencies_f32(*low, *high, include_high, out, out_len, detail);
}

int32_t rmcobol_zoom_fft_f32(const float *x, size_t x_len, const float *low, const float *high, const float *rate, int32_t include_high, rm_czt_complex32 *out, size_t out_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail);
int32_t rmcobol_zoom_fft_f32(const float *x, size_t x_len, const float *low, const float *high, const float *rate, int32_t include_high, rm_czt_complex32 *out, size_t out_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail)
{
    return rm_czt_zoom_fft_f32(x, x_len, *low, *high, *rate, include_high, out, out_len, scratch, scratch_len, detail);
}

int32_t rmcobol_frft_f32(const rm_czt_complex32 *x, size_t x_len, const float *alpha, rm_czt_complex32 *out, size_t out_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail);
int32_t rmcobol_frft_f32(const rm_czt_complex32 *x, size_t x_len, const float *alpha, rm_czt_complex32 *out, size_t out_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail)
{
    return rm_czt_frft_f32(x, x_len, *alpha, out, out_len, scratch, scratch_len, detail);
}

int32_t rmcobol_dtft_band_f32(const rm_czt_complex32 *x, size_t x_len, const float *start, const float *step, rm_czt_complex32 *out, size_t out_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail);
int32_t rmcobol_dtft_band_f32(const rm_czt_complex32 *x, size_t x_len, const float *start, const float *step, rm_czt_complex32 *out, size_t out_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail)
{
    return rm_czt_dtft_band_f32(x, x_len, *start, *step, out, out_len, scratch, scratch_len, detail);
}

int32_t rmcobol_dtft_band_real_f32(const float *x, size_t x_len, const float *start, const float *step, rm_czt_complex32 *out, size_t out_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail);
int32_t rmcobol_dtft_band_real_f32(const float *x, size_t x_len, const float *start, const float *step, rm_czt_complex32 *out, size_t out_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail)
{
    return rm_czt_dtft_band_real_f32(x, x_len, *start, *step, out, out_len, scratch, scratch_len, detail);
}

int32_t rmcobol_czt_batch_f32(const rm_czt_complex32 *x, size_t x_len, size_t n, const float *start, const float *step, rm_czt_complex32 *out, size_t out_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail);
int32_t rmcobol_czt_batch_f32(const rm_czt_complex32 *x, size_t x_len, size_t n, const float *start, const float *step, rm_czt_complex32 *out, size_t out_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail)
{
    return rm_czt_czt_batch_f32(x, x_len, n, *start, *step, out, out_len, scratch, scratch_len, detail);
}

int32_t rmcobol_czt_u_f32(const rm_czt_complex32 *x, size_t x_len, const rm_czt_complex32 *std_dev, size_t std_dev_len, const float *start, const float *step, rm_czt_complex32 *out, size_t out_len, rm_czt_variance32 *variance, size_t variance_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail);
int32_t rmcobol_czt_u_f32(const rm_czt_complex32 *x, size_t x_len, const rm_czt_complex32 *std_dev, size_t std_dev_len, const float *start, const float *step, rm_czt_complex32 *out, size_t out_len, rm_czt_variance32 *variance, size_t variance_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail)
{
    return rm_czt_czt_u_f32(x, x_len, std_dev, std_dev_len, *start, *step, out, out_len, variance, variance_len, scratch, scratch_len, detail);
}

int32_t rmcobol_frft_u_f32(const rm_czt_complex32 *x, size_t x_len, const rm_czt_complex32 *std_dev, size_t std_dev_len, const float *alpha, rm_czt_complex32 *out, size_t out_len, rm_czt_variance32 *variance, size_t variance_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail);
int32_t rmcobol_frft_u_f32(const rm_czt_complex32 *x, size_t x_len, const rm_czt_complex32 *std_dev, size_t std_dev_len, const float *alpha, rm_czt_complex32 *out, size_t out_len, rm_czt_variance32 *variance, size_t variance_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail)
{
    return rm_czt_frft_u_f32(x, x_len, std_dev, std_dev_len, *alpha, out, out_len, variance, variance_len, scratch, scratch_len, detail);
}

int32_t rmcobol_dtft_band_u_f32(const rm_czt_complex32 *x, size_t x_len, const rm_czt_complex32 *std_dev, size_t std_dev_len, const float *start, const float *step, rm_czt_complex32 *out, size_t out_len, rm_czt_variance32 *variance, size_t variance_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail);
int32_t rmcobol_dtft_band_u_f32(const rm_czt_complex32 *x, size_t x_len, const rm_czt_complex32 *std_dev, size_t std_dev_len, const float *start, const float *step, rm_czt_complex32 *out, size_t out_len, rm_czt_variance32 *variance, size_t variance_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail)
{
    return rm_czt_dtft_band_u_f32(x, x_len, std_dev, std_dev_len, *start, *step, out, out_len, variance, variance_len, scratch, scratch_len, detail);
}

int32_t rmcobol_dtft_band_real_u_f32(const float *x, size_t x_len, const float *std_dev, size_t std_dev_len, const float *start, const float *step, rm_czt_complex32 *out, size_t out_len, rm_czt_variance32 *variance, size_t variance_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail);
int32_t rmcobol_dtft_band_real_u_f32(const float *x, size_t x_len, const float *std_dev, size_t std_dev_len, const float *start, const float *step, rm_czt_complex32 *out, size_t out_len, rm_czt_variance32 *variance, size_t variance_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail)
{
    return rm_czt_dtft_band_real_u_f32(x, x_len, std_dev, std_dev_len, *start, *step, out, out_len, variance, variance_len, scratch, scratch_len, detail);
}

int32_t rmcobol_zoom_fft_u_f32(const float *x, size_t x_len, const float *std_dev, size_t std_dev_len, const float *low, const float *high, const float *rate, int32_t include_high, rm_czt_complex32 *out, size_t out_len, rm_czt_variance32 *variance, size_t variance_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail);
int32_t rmcobol_zoom_fft_u_f32(const float *x, size_t x_len, const float *std_dev, size_t std_dev_len, const float *low, const float *high, const float *rate, int32_t include_high, rm_czt_complex32 *out, size_t out_len, rm_czt_variance32 *variance, size_t variance_len, rm_czt_complex32 *scratch, size_t scratch_len, rm_czt_detail *detail)
{
    return rm_czt_zoom_fft_u_f32(x, x_len, std_dev, std_dev_len, *low, *high, *rate, include_high, out, out_len, variance, variance_len, scratch, scratch_len, detail);
}

int32_t rmcobol_amplitude_phase_u(const rm_czt_complex64 *value, const rm_czt_variance64 *variance, double *amplitude, double *phase, rm_czt_detail *detail);
int32_t rmcobol_amplitude_phase_u(const rm_czt_complex64 *value, const rm_czt_variance64 *variance, double *amplitude, double *phase, rm_czt_detail *detail)
{
    return rm_czt_amplitude_phase_u(*value, *variance, amplitude, phase, detail);
}

int32_t rmcobol_amplitude_phase_u_f32(const rm_czt_complex32 *value, const rm_czt_variance32 *variance, float *amplitude, float *phase, rm_czt_detail *detail);
int32_t rmcobol_amplitude_phase_u_f32(const rm_czt_complex32 *value, const rm_czt_variance32 *variance, float *amplitude, float *phase, rm_czt_detail *detail)
{
    return rm_czt_amplitude_phase_u_f32(*value, *variance, amplitude, phase, detail);
}
