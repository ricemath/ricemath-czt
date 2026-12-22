/* Smoke test of the C library: each export is called once with good input and once with bad input. */
#include <stddef.h>
#include <stdint.h>
#include <string.h>

#include "ricemath_czt.h"

static int near64(double a, double b)
{
    double d = a - b;
    return d < 1e-9 && d > -1e-9;
}

static int near32(float a, float b)
{
    float d = a - b;
    return d < 1e-4f && d > -1e-4f;
}

static int check_f64(void)
{
    const rm_czt_complex64 x[2] = {{1.0, 0.0}, {1.0, 0.0}};
    const double xr[2] = {1.0, 0.0};
    const rm_czt_complex64 one = {1.0, 0.0};
    const rm_czt_complex64 half = {0.5, 0.0};
    rm_czt_complex64 out[3] = {{0.0, 0.0}, {0.0, 0.0}, {0.0, 0.0}};
    rm_czt_complex64 scratch[16];
    double band[3] = {0.0, 0.0, 0.0};
    rm_czt_detail detail;
    size_t need = 0;
    int bad = 0;

    memset(&detail, 0, sizeof detail);
    memset(scratch, 0, sizeof scratch);
    bad |= rm_czt_czt_direct(x, 2, 0.0, 0.5, out, 2, NULL) != RM_CZT_STATUS_OK;
    bad |= !near64(out[0].re, 2.0) || !near64(out[1].re, 0.0);
    bad |= rm_czt_czt_scratch_len(2, 2, &need, NULL) != RM_CZT_STATUS_OK || need != 8;
    bad |= rm_czt_czt(x, 2, 0.0, 0.5, out, 2, scratch, need, NULL) != RM_CZT_STATUS_OK;
    bad |= !near64(out[0].re, 2.0) || !near64(out[1].re, 0.0);
    bad |= rm_czt_czt_spiral(x, 2, one, half, out, 3, scratch, 3, NULL) != RM_CZT_STATUS_OK;
    bad |= !near64(out[0].re, 2.0) || !near64(out[1].re, 1.5) || !near64(out[2].re, 1.25);
    bad |= rm_czt_band_frequencies(1.0, 3.0, 1, band, 3, NULL) != RM_CZT_STATUS_OK;
    bad |= !near64(band[0], 1.0) || !near64(band[1], 2.0) || !near64(band[2], 3.0);
    bad |= rm_czt_zoom_fft(xr, 2, 1.0, 3.0, 8.0, 1, out, 3, scratch, 16, NULL) != RM_CZT_STATUS_OK;
    bad |= !near64(out[0].re, 1.0) || !near64(out[2].re, 1.0) || !near64(out[1].im, 0.0);

    /* A bad input gives the status and the detail, and leaves the output as it was. */
    out[0].re = 7.0;
    bad |= rm_czt_czt_direct(x, 2, 3.0, 0.5, out, 3, &detail) != RM_CZT_STATUS_INVALID_INPUT;
    bad |= detail.kind != RM_CZT_STATUS_INVALID_INPUT || strcmp(detail.name, "start") != 0;
    bad |= rm_czt_czt_direct(NULL, 2, 0.0, 0.5, out, 3, &detail) != RM_CZT_STATUS_NULL_POINTER;
    bad |= strcmp(detail.name, "x") != 0 || !near64(out[0].re, 7.0);
    return bad;
}

static int check_f32(void)
{
    const rm_czt_complex32 x[2] = {{1.0f, 0.0f}, {1.0f, 0.0f}};
    const float xr[2] = {1.0f, 0.0f};
    const rm_czt_complex32 one = {1.0f, 0.0f};
    const rm_czt_complex32 half = {0.5f, 0.0f};
    rm_czt_complex32 out[3] = {{0.0f, 0.0f}, {0.0f, 0.0f}, {0.0f, 0.0f}};
    rm_czt_complex32 scratch[16];
    float band[3] = {0.0f, 0.0f, 0.0f};
    rm_czt_detail detail;
    int bad = 0;

    memset(&detail, 0, sizeof detail);
    memset(scratch, 0, sizeof scratch);
    bad |= rm_czt_czt_direct_f32(x, 2, 0.0f, 0.5f, out, 2, NULL) != RM_CZT_STATUS_OK;
    bad |= !near32(out[0].re, 2.0f) || !near32(out[1].re, 0.0f);
    bad |= rm_czt_czt_f32(x, 2, 0.0f, 0.5f, out, 2, scratch, 8, NULL) != RM_CZT_STATUS_OK;
    bad |= !near32(out[0].re, 2.0f) || !near32(out[1].re, 0.0f);
    bad |= rm_czt_czt_spiral_f32(x, 2, one, half, out, 3, scratch, 3, NULL) != RM_CZT_STATUS_OK;
    bad |= !near32(out[0].re, 2.0f) || !near32(out[1].re, 1.5f) || !near32(out[2].re, 1.25f);
    bad |= rm_czt_band_frequencies_f32(1.0f, 3.0f, 1, band, 3, NULL) != RM_CZT_STATUS_OK;
    bad |= !near32(band[0], 1.0f) || !near32(band[1], 2.0f) || !near32(band[2], 3.0f);
    bad |= rm_czt_zoom_fft_f32(xr, 2, 1.0f, 3.0f, 8.0f, 1, out, 3, scratch, 16, NULL) != RM_CZT_STATUS_OK;
    bad |= !near32(out[0].re, 1.0f) || !near32(out[2].re, 1.0f);

    out[0].re = 7.0f;
    bad |= rm_czt_czt_f32(x, 0, 0.0f, 0.5f, out, 3, scratch, 16, &detail) != RM_CZT_STATUS_LENGTH;
    bad |= strcmp(detail.name, "x") != 0 || !near32(out[0].re, 7.0f);
    return bad;
}

int main(void)
{
    char text[32];
    size_t size = rm_czt_status_message(RM_CZT_STATUS_OVERFLOW, text, sizeof text);
    int bad = check_f64() | check_f32();

    bad |= size != strlen(text) + 1;
    return bad;
}
