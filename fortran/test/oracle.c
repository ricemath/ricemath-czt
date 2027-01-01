/* C ABI comparisons for the Fortran boundary tests, not mathematical references. */
#include "../../capi/include/ricemath_czt.h"
int32_t oracle64(int32_t op, int32_t bad, rm_czt_complex64 *out,
    rm_czt_variance64 *variance, double *values, size_t *count, rm_czt_detail *detail, char *text);
int32_t oracle64(int32_t op, int32_t bad, rm_czt_complex64 *out,
    rm_czt_variance64 *variance, double *values, size_t *count, rm_czt_detail *detail, char *text) {
  const rm_czt_complex64 x[4] = {{1, 0}, {2, -1}, {3, 0.5}, {4, 2}};
  const double real_x[4] = {1, 2, 3, 4};
  const rm_czt_complex64 sigma[4] = {{0.1, 0.2}, {0.2, 0.3}, {0.3, 0.4}, {0.4, 0.5}};
  const double real_sigma[4] = {0.1, 0.2, 0.3, 0.4};
  rm_czt_complex64 scratch[256];
  switch (op) {
  case 1:
    return rm_czt_czt_scratch_len((bad ? 0 : 2), 4, count, detail);
  case 2:
    *count = rm_czt_status_message(RM_CZT_STATUS_LENGTH, text, 64); return 0;
  case 3:
    return rm_czt_czt_direct(x, (bad ? 0 : 4), 0.125, 0.0625, out, 4, detail);
  case 4:
    return rm_czt_czt(x, (bad ? 0 : 4), 0.125, 0.0625, out, 4, scratch, 256, detail);
  case 5:
    return rm_czt_czt_spiral(x, (bad ? 0 : 4), (rm_czt_complex64){(bad ? 0 : 1.1), 0}, (rm_czt_complex64){0.9, 0.1}, out, 4, scratch, 256, detail);
  case 6:
    return rm_czt_band_frequencies((bad ? -1 : 0.5), 1.5, 1, values, 4, detail);
  case 7:
    return rm_czt_zoom_fft(real_x, (bad ? 0 : 4), (bad ? -1 : 0.5), 1.5, 4, 1, out, 4, scratch, 256, detail);
  case 8:
    return rm_czt_frft(x, (bad ? 0 : 4), 0.25, out, 4, scratch, 256, detail);
  case 9:
    return rm_czt_frft_inverse(x, (bad ? 0 : 4), out, 4, scratch, 256, detail);
  case 10:
    return rm_czt_dtft_band(x, (bad ? 0 : 4), 0.125, 0.0625, out, 4, scratch, 256, detail);
  case 11:
    return rm_czt_dtft_band_real(real_x, (bad ? 0 : 4), 0.125, 0.0625, out, 4, scratch, 256, detail);
  case 12:
    return rm_czt_czt_batch(x, (bad ? 0 : 4), (bad ? 0 : 2), 0.125, 0.0625, out, 4, scratch, 256, detail);
  case 13:
    return rm_czt_czt_u(x, (bad ? 0 : 4), sigma, 4, 0.125, 0.0625, out, 4, variance, 4, scratch, 256, detail);
  case 14:
    return rm_czt_frft_u(x, (bad ? 0 : 4), sigma, 4, 0.25, out, 4, variance, 4, scratch, 256, detail);
  case 15:
    return rm_czt_dtft_band_u(x, (bad ? 0 : 4), sigma, 4, 0.125, 0.0625, out, 4, variance, 4, scratch, 256, detail);
  case 16:
    return rm_czt_dtft_band_real_u(real_x, (bad ? 0 : 4), real_sigma, 4, 0.125, 0.0625, out, 4, variance, 4, scratch, 256, detail);
  case 17:
    return rm_czt_zoom_fft_u(real_x, (bad ? 0 : 4), real_sigma, 4, (bad ? -1 : 0.5), 1.5, 4, 1, out, 4, variance, 4, scratch, 256, detail);
  case 18:
    return rm_czt_amplitude_phase_u((rm_czt_complex64){(bad ? 0 : 10), 0}, (rm_czt_variance64){0.01, 0.04, 0}, values, values + 1, detail);
  default: return RM_CZT_STATUS_INTERNAL;
  }
}
int32_t oracle32(int32_t op, int32_t bad, rm_czt_complex32 *out,
    rm_czt_variance32 *variance, float *values, size_t *count, rm_czt_detail *detail, char *text);
int32_t oracle32(int32_t op, int32_t bad, rm_czt_complex32 *out,
    rm_czt_variance32 *variance, float *values, size_t *count, rm_czt_detail *detail, char *text) {
  (void)count;
  (void)text;
  const rm_czt_complex32 x[4] = {{1, 0}, {2, -1}, {3, 0.5}, {4, 2}};
  const float real_x[4] = {1, 2, 3, 4};
  const rm_czt_complex32 sigma[4] = {{0.1, 0.2}, {0.2, 0.3}, {0.3, 0.4}, {0.4, 0.5}};
  const float real_sigma[4] = {0.1, 0.2, 0.3, 0.4};
  rm_czt_complex32 scratch[256];
  switch (op) {
  case 1:
    return rm_czt_czt_direct_f32(x, (bad ? 0 : 4), 0.125, 0.0625, out, 4, detail);
  case 2:
    return rm_czt_czt_f32(x, (bad ? 0 : 4), 0.125, 0.0625, out, 4, scratch, 256, detail);
  case 3:
    return rm_czt_czt_spiral_f32(x, (bad ? 0 : 4), (rm_czt_complex32){(bad ? 0 : 1.1), 0}, (rm_czt_complex32){0.9, 0.1}, out, 4, scratch, 256, detail);
  case 4:
    return rm_czt_band_frequencies_f32((bad ? -1 : 0.5), 1.5, 1, values, 4, detail);
  case 5:
    return rm_czt_zoom_fft_f32(real_x, (bad ? 0 : 4), (bad ? -1 : 0.5), 1.5, 4, 1, out, 4, scratch, 256, detail);
  case 6:
    return rm_czt_frft_f32(x, (bad ? 0 : 4), 0.25, out, 4, scratch, 256, detail);
  case 7:
    return rm_czt_frft_inverse_f32(x, (bad ? 0 : 4), out, 4, scratch, 256, detail);
  case 8:
    return rm_czt_dtft_band_f32(x, (bad ? 0 : 4), 0.125, 0.0625, out, 4, scratch, 256, detail);
  case 9:
    return rm_czt_dtft_band_real_f32(real_x, (bad ? 0 : 4), 0.125, 0.0625, out, 4, scratch, 256, detail);
  case 10:
    return rm_czt_czt_batch_f32(x, (bad ? 0 : 4), (bad ? 0 : 2), 0.125, 0.0625, out, 4, scratch, 256, detail);
  case 11:
    return rm_czt_czt_u_f32(x, (bad ? 0 : 4), sigma, 4, 0.125, 0.0625, out, 4, variance, 4, scratch, 256, detail);
  case 12:
    return rm_czt_frft_u_f32(x, (bad ? 0 : 4), sigma, 4, 0.25, out, 4, variance, 4, scratch, 256, detail);
  case 13:
    return rm_czt_dtft_band_u_f32(x, (bad ? 0 : 4), sigma, 4, 0.125, 0.0625, out, 4, variance, 4, scratch, 256, detail);
  case 14:
    return rm_czt_dtft_band_real_u_f32(real_x, (bad ? 0 : 4), real_sigma, 4, 0.125, 0.0625, out, 4, variance, 4, scratch, 256, detail);
  case 15:
    return rm_czt_zoom_fft_u_f32(real_x, (bad ? 0 : 4), real_sigma, 4, (bad ? -1 : 0.5), 1.5, 4, 1, out, 4, variance, 4, scratch, 256, detail);
  case 16:
    return rm_czt_amplitude_phase_u_f32((rm_czt_complex32){(bad ? 0 : 10), 0}, (rm_czt_variance32){0.01, 0.04, 0}, values, values + 1, detail);
  default: return RM_CZT_STATUS_INTERNAL;
  }
}
