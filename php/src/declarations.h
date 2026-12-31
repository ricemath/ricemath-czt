/* Made by tools/gen_php.py from capi/include/ricemath_czt.h. Do not edit. */
typedef struct rm_ratio {
    int64_t num;
    int64_t den;
} rm_ratio;

typedef struct rm_czt_complex64 {
    double re;
    double im;
} rm_czt_complex64;

typedef struct rm_czt_complex32 {
    float re;
    float im;
} rm_czt_complex32;

typedef struct rm_czt_variance64 {
    double re;
    double im;
    double cov;
} rm_czt_variance64;

typedef struct rm_czt_variance32 {
    float re;
    float im;
    float cov;
} rm_czt_variance32;

typedef struct rm_czt_detail {
    int32_t kind;
    char name[32];
    char reason[64];
} rm_czt_detail;

int32_t rm_czt_czt_scratch_len(
    size_t n,
    size_t m,
    size_t *out,
    rm_czt_detail *detail);

size_t rm_czt_status_message(
    int32_t status,
    char *buffer,
    size_t size);

int32_t rm_czt_czt_direct(
    const rm_czt_complex64 *x,
    size_t x_len,
    double start,
    double step,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_detail *detail);

int32_t rm_czt_czt(
    const rm_czt_complex64 *x,
    size_t x_len,
    double start,
    double step,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_complex64 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_czt_spiral(
    const rm_czt_complex64 *x,
    size_t x_len,
    rm_czt_complex64 a,
    rm_czt_complex64 w,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_complex64 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_band_frequencies(
    double low,
    double high,
    int32_t include_high,
    double *out,
    size_t out_len,
    rm_czt_detail *detail);

int32_t rm_czt_zoom_fft(
    const double *x,
    size_t x_len,
    double low,
    double high,
    double rate,
    int32_t include_high,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_complex64 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_czt_direct_f32(
    const rm_czt_complex32 *x,
    size_t x_len,
    float start,
    float step,
    rm_czt_complex32 *out,
    size_t out_len,
    rm_czt_detail *detail);

int32_t rm_czt_czt_f32(
    const rm_czt_complex32 *x,
    size_t x_len,
    float start,
    float step,
    rm_czt_complex32 *out,
    size_t out_len,
    rm_czt_complex32 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_czt_spiral_f32(
    const rm_czt_complex32 *x,
    size_t x_len,
    rm_czt_complex32 a,
    rm_czt_complex32 w,
    rm_czt_complex32 *out,
    size_t out_len,
    rm_czt_complex32 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_band_frequencies_f32(
    float low,
    float high,
    int32_t include_high,
    float *out,
    size_t out_len,
    rm_czt_detail *detail);

int32_t rm_czt_zoom_fft_f32(
    const float *x,
    size_t x_len,
    float low,
    float high,
    float rate,
    int32_t include_high,
    rm_czt_complex32 *out,
    size_t out_len,
    rm_czt_complex32 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_frft(
    const rm_czt_complex64 *x,
    size_t x_len,
    double alpha,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_complex64 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_frft_f32(
    const rm_czt_complex32 *x,
    size_t x_len,
    float alpha,
    rm_czt_complex32 *out,
    size_t out_len,
    rm_czt_complex32 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_frft_inverse(
    const rm_czt_complex64 *x,
    size_t x_len,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_complex64 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_frft_inverse_f32(
    const rm_czt_complex32 *x,
    size_t x_len,
    rm_czt_complex32 *out,
    size_t out_len,
    rm_czt_complex32 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_dtft_band(
    const rm_czt_complex64 *x,
    size_t x_len,
    double start,
    double step,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_complex64 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_dtft_band_f32(
    const rm_czt_complex32 *x,
    size_t x_len,
    float start,
    float step,
    rm_czt_complex32 *out,
    size_t out_len,
    rm_czt_complex32 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_dtft_band_real(
    const double *x,
    size_t x_len,
    double start,
    double step,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_complex64 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_dtft_band_real_f32(
    const float *x,
    size_t x_len,
    float start,
    float step,
    rm_czt_complex32 *out,
    size_t out_len,
    rm_czt_complex32 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_czt_batch(
    const rm_czt_complex64 *x,
    size_t x_len,
    size_t n,
    double start,
    double step,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_complex64 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_czt_batch_f32(
    const rm_czt_complex32 *x,
    size_t x_len,
    size_t n,
    float start,
    float step,
    rm_czt_complex32 *out,
    size_t out_len,
    rm_czt_complex32 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_czt_u(
    const rm_czt_complex64 *x,
    size_t x_len,
    const rm_czt_complex64 *std_dev,
    size_t std_dev_len,
    double start,
    double step,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_variance64 *variance,
    size_t variance_len,
    rm_czt_complex64 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_czt_u_f32(
    const rm_czt_complex32 *x,
    size_t x_len,
    const rm_czt_complex32 *std_dev,
    size_t std_dev_len,
    float start,
    float step,
    rm_czt_complex32 *out,
    size_t out_len,
    rm_czt_variance32 *variance,
    size_t variance_len,
    rm_czt_complex32 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_frft_u(
    const rm_czt_complex64 *x,
    size_t x_len,
    const rm_czt_complex64 *std_dev,
    size_t std_dev_len,
    double alpha,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_variance64 *variance,
    size_t variance_len,
    rm_czt_complex64 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_frft_u_f32(
    const rm_czt_complex32 *x,
    size_t x_len,
    const rm_czt_complex32 *std_dev,
    size_t std_dev_len,
    float alpha,
    rm_czt_complex32 *out,
    size_t out_len,
    rm_czt_variance32 *variance,
    size_t variance_len,
    rm_czt_complex32 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_dtft_band_u(
    const rm_czt_complex64 *x,
    size_t x_len,
    const rm_czt_complex64 *std_dev,
    size_t std_dev_len,
    double start,
    double step,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_variance64 *variance,
    size_t variance_len,
    rm_czt_complex64 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_dtft_band_u_f32(
    const rm_czt_complex32 *x,
    size_t x_len,
    const rm_czt_complex32 *std_dev,
    size_t std_dev_len,
    float start,
    float step,
    rm_czt_complex32 *out,
    size_t out_len,
    rm_czt_variance32 *variance,
    size_t variance_len,
    rm_czt_complex32 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_dtft_band_real_u(
    const double *x,
    size_t x_len,
    const double *std_dev,
    size_t std_dev_len,
    double start,
    double step,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_variance64 *variance,
    size_t variance_len,
    rm_czt_complex64 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_dtft_band_real_u_f32(
    const float *x,
    size_t x_len,
    const float *std_dev,
    size_t std_dev_len,
    float start,
    float step,
    rm_czt_complex32 *out,
    size_t out_len,
    rm_czt_variance32 *variance,
    size_t variance_len,
    rm_czt_complex32 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_zoom_fft_u(
    const double *x,
    size_t x_len,
    const double *std_dev,
    size_t std_dev_len,
    double low,
    double high,
    double rate,
    int32_t include_high,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_variance64 *variance,
    size_t variance_len,
    rm_czt_complex64 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_zoom_fft_u_f32(
    const float *x,
    size_t x_len,
    const float *std_dev,
    size_t std_dev_len,
    float low,
    float high,
    float rate,
    int32_t include_high,
    rm_czt_complex32 *out,
    size_t out_len,
    rm_czt_variance32 *variance,
    size_t variance_len,
    rm_czt_complex32 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_amplitude_phase_u(
    rm_czt_complex64 value,
    rm_czt_variance64 variance,
    double *amplitude,
    double *phase,
    rm_czt_detail *detail);

int32_t rm_czt_amplitude_phase_u_f32(
    rm_czt_complex32 value,
    rm_czt_variance32 variance,
    float *amplitude,
    float *phase,
    rm_czt_detail *detail);

int32_t rm_czt_frft_ratio(
    const rm_czt_complex64 *x,
    size_t x_len,
    rm_ratio alpha,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_complex64 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_frft_i64(
    const rm_czt_complex64 *x,
    size_t x_len,
    int64_t alpha,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_complex64 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_czt_direct_ratio(
    const rm_czt_complex64 *x,
    size_t x_len,
    rm_ratio start,
    rm_ratio step,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_detail *detail);

int32_t rm_czt_czt_direct_i64(
    const rm_czt_complex64 *x,
    size_t x_len,
    int64_t start,
    int64_t step,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_detail *detail);

int32_t rm_czt_czt_ratio(
    const rm_czt_complex64 *x,
    size_t x_len,
    rm_ratio start,
    rm_ratio step,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_complex64 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_czt_i64(
    const rm_czt_complex64 *x,
    size_t x_len,
    int64_t start,
    int64_t step,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_complex64 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_czt_batch_ratio(
    const rm_czt_complex64 *x,
    size_t x_len,
    size_t n,
    rm_ratio start,
    rm_ratio step,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_complex64 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_czt_batch_i64(
    const rm_czt_complex64 *x,
    size_t x_len,
    size_t n,
    int64_t start,
    int64_t step,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_complex64 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_zoom_fft_ratio(
    const double *x,
    size_t x_len,
    rm_ratio low,
    rm_ratio high,
    rm_ratio rate,
    int32_t include_high,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_complex64 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);

int32_t rm_czt_zoom_fft_i64(
    const double *x,
    size_t x_len,
    int64_t low,
    int64_t high,
    int64_t rate,
    int32_t include_high,
    rm_czt_complex64 *out,
    size_t out_len,
    rm_czt_complex64 *scratch,
    size_t scratch_len,
    rm_czt_detail *detail);
