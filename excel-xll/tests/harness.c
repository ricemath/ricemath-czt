/* Console harness of the XLL: plays the part of Excel (exports MdCallBack12), loads the XLL, checks the
 * registration and calls each UDF. Usage: harness <xll path> [results file]. */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

#include "ricemath_czt.h"
#include "xll_abi.h"

#define MAX_CALLS 64U
#define BIG_SCRATCH 512U

typedef struct registered {
    char procedure[64];
    char types[32];
    char name[64];
    int args;
} registered;

static registered g_registered[MAX_CALLS];
static size_t g_register_count;
static int g_coerce_calls;
static int g_free_calls;
static int g_failures;
static XLOPER12 g_source[8];
static XLOPER12 g_source_array;
static XLOPER12 g_name_result;
static XCHAR g_name_text[16] = {5, 'd', 'l', 'l', '.', 'x'};

static void check(int condition, const char *what)
{
    if (!condition) {
        (void)printf("FAIL: %s\n", what);
        g_failures++;
    }
}

static void to_ascii(const XCHAR *text, char *out, size_t size)
{
    size_t i;
    size_t length = text[0];
    for (i = 0; i < length && i + 1U < size; i++) {
        out[i] = (char)text[i + 1U];
    }
    out[i] = '\0';
}

__declspec(dllexport) int __stdcall MdCallBack12(int xlfn, int coper, XLOPER12 **opers, XLOPER12 *res);
__declspec(dllexport) int __stdcall MdCallBack12(int xlfn, int coper, XLOPER12 **opers, XLOPER12 *res)
{
    if (xlfn == xlGetName) {
        g_name_result.val.str = g_name_text;
        g_name_result.xltype = xltypeStr | xlbitXLFree;
        *res = g_name_result;
        return xlretSuccess;
    }
    if (xlfn == xlfRegister && coper >= 10 && g_register_count < MAX_CALLS) {
        registered *entry = &g_registered[g_register_count++];
        to_ascii(opers[1]->val.str, entry->procedure, sizeof entry->procedure);
        to_ascii(opers[2]->val.str, entry->types, sizeof entry->types);
        to_ascii(opers[3]->val.str, entry->name, sizeof entry->name);
        entry->args = coper - 10;
        res->val.num = 1.0;
        res->xltype = xltypeNum;
        return xlretSuccess;
    }
    if (xlfn == xlCoerce && coper == 2 && opers[1]->val.w == xltypeMulti) {
        g_coerce_calls++;
        *res = g_source_array;
        res->xltype = xltypeMulti | xlbitXLFree;
        return xlretSuccess;
    }
    if (xlfn == xlFree && coper == 1) {
        g_free_calls++;
        return xlretSuccess;
    }
    return xlretInvXlfn;
}

typedef XLOPER12 *(*udf_direct)(XLOPER12 *, double, double, double);
typedef XLOPER12 *(*udf_len)(double, double);
typedef XLOPER12 *(*udf_batch)(XLOPER12 *, double, double, double, double);
typedef int (*auto_open)(void);

/* Copy a function address into a function pointer variable. */
static void load_proc(void *slot, FARPROC address)
{
    memcpy(slot, (const void *)&address, sizeof address);
}

static uint64_t bits(double value)
{
    uint64_t out;
    memcpy(&out, &value, sizeof out);
    return out;
}

static int is_error(const XLOPER12 *result, int32_t code)
{
    return result != NULL && (result->xltype & xltypeMask) == xltypeErr && result->val.err == code;
}

/* The cells of `result` hold exactly the complex values `want`. */
static int same_bits(const XLOPER12 *result, const rm_czt_complex64 *want, size_t rows)
{
    size_t i;
    if (result == NULL || (result->xltype & xltypeMask) != xltypeMulti || result->val.array.columns != 2 ||
        (size_t)result->val.array.rows != rows) {
        return 0;
    }
    for (i = 0; i < rows; i++) {
        const XLOPER12 *cells = result->val.array.lparray;
        if (bits(cells[2U * i].val.num) != bits(want[i].re) || bits(cells[2U * i + 1U].val.num) != bits(want[i].im)) {
            return 0;
        }
    }
    return 1;
}

#include "replay.c" // NOLINT(bugprone-suspicious-include)

static void fill_source(size_t samples)
{
    size_t i;
    memset(g_source, 0, sizeof g_source);
    for (i = 0; i < samples * 2U; i++) {
        g_source[i].val.num = (double)(i + 1U) * 0.25 - 0.5;
        g_source[i].xltype = xltypeNum;
    }
    memset(&g_source_array, 0, sizeof g_source_array);
    g_source_array.val.array.lparray = g_source;
    g_source_array.val.array.rows = (int32_t)samples;
    g_source_array.val.array.columns = 2;
    g_source_array.xltype = xltypeMulti;
}

/* The C functions of the header in scope (f64, no callback) and the C functions that the rows of udf_list.h call. */
static const char *const g_in_scope[] = {
    "rm_czt_czt_direct", "rm_czt_czt_scratch_len", "rm_czt_czt", "rm_czt_czt_batch", "rm_czt_czt_spiral",
    "rm_czt_band_frequencies", "rm_czt_zoom_fft", "rm_czt_frft", "rm_czt_frft_inverse", "rm_czt_dtft_band",
    "rm_czt_czt_u", "rm_czt_frft_u", "rm_czt_dtft_band_u", "rm_czt_dtft_band_real", "rm_czt_dtft_band_real_u", "rm_czt_zoom_fft_u", "rm_czt_amplitude_phase_u"};
static const char *const g_with_rows[] = {
#define UDF(u_name, u_cfn, u_id, u_shape, u_types, u_args, u_help, u_arg_help) #u_cfn,
#include "udf_list.h"
#undef UDF
};

static void check_exports_have_rows(void)
{
    size_t i;
    size_t k;
    for (i = 0; i < sizeof g_in_scope / sizeof g_in_scope[0]; i++) {
        int found = 0;
        for (k = 0; k < sizeof g_with_rows / sizeof g_with_rows[0]; k++) {
            found = found || strcmp(g_in_scope[i], g_with_rows[k]) == 0;
        }
        if (!found) {
            (void)printf("FAIL: the C export %s has no UDF row\n", g_in_scope[i]);
            g_failures++;
        }
    }
}

static void check_registration(HMODULE xll)
{
    auto_open open = NULL;
    FARPROC address = GetProcAddress(xll, "xlAutoOpen");
    size_t index = 0;
    check(address != NULL, "xlAutoOpen is exported");
    if (address == NULL) {
        return;
    }
    load_proc((void *)&open, address);
    check(open() == 1, "xlAutoOpen returns 1");
#define UDF(u_name, u_cfn, u_id, u_shape, u_types, u_args, u_help, u_arg_help)                    \
    check(index < g_register_count, "row " #u_name " is registered");                              \
    if (index < g_register_count) {                                                                \
        check(strcmp(g_registered[index].procedure, "xll_" #u_name) == 0, "procedure of " #u_name); \
        check(strcmp(g_registered[index].types, u_types) == 0, "type text of " #u_name);           \
        check(strcmp(g_registered[index].name, u_id) == 0, "Excel name of " #u_name);              \
        check(g_registered[index].args >= 1, "argument help of " #u_name);                         \
    }                                                                                              \
    index++;
#include "udf_list.h"
#undef UDF
    check(index == g_register_count, "each row is registered once");
    check_exports_have_rows();
}

static void check_udfs(HMODULE xll)
{
    rm_czt_complex64 input[4];
    rm_czt_complex64 want[6];
    rm_czt_complex64 scratch[64];
    rm_czt_complex64 want_batch[12];
    rm_czt_detail detail;
    udf_direct direct = NULL;
    udf_direct fast = NULL;
    udf_len scratch_len = NULL;
    udf_batch batch = NULL;
    size_t need = 0;
    size_t i;
    FARPROC a_direct = GetProcAddress(xll, "xll_direct");
    FARPROC a_fast = GetProcAddress(xll, "xll_czt");
    FARPROC a_len = GetProcAddress(xll, "xll_scratch_len");
    FARPROC a_batch = GetProcAddress(xll, "xll_czt_batch");
    XLOPER12 sref;
    const XLOPER12 *r;

    check(a_direct != NULL && a_fast != NULL && a_len != NULL && a_batch != NULL, "all UDFs are exported");
    if (a_direct == NULL || a_fast == NULL || a_len == NULL || a_batch == NULL) {
        return;
    }
    load_proc((void *)&direct, a_direct);
    load_proc((void *)&fast, a_fast);
    load_proc((void *)&scratch_len, a_len);
    load_proc((void *)&batch, a_batch);

    fill_source(4);
    for (i = 0; i < 4U; i++) {
        input[i].re = g_source[2U * i].val.num;
        input[i].im = g_source[2U * i + 1U].val.num;
    }
    check(rm_czt_czt_direct(input, 4, 0.1, 0.05, want, 6, &detail) == RM_CZT_STATUS_OK, "C direct runs");
    r = direct(&g_source_array, 0.1, 0.05, 6.0);
    check(same_bits(r, want, 6), "CZT.DIRECT bits equal the C function");
    check(is_error(direct(&g_source_array, 0.1, 2.0, 6.0), xlerrNum), "CZT.DIRECT step 2 gives #NUM!");
    check(is_error(direct(&g_source_array, 0.1, 0.05, 2.5), xlerrNum), "CZT.DIRECT m 2.5 gives #NUM!");
    check(is_error(direct(&g_source_array, 0.1, 0.05, -1.0), xlerrNum), "CZT.DIRECT m -1 gives #NUM!");
    check(is_error(direct(&g_source_array, 0.1, 0.05, 9.1e15), xlerrNum), "CZT.DIRECT m above 2^53 gives #NUM!");

    check(rm_czt_czt_scratch_len(4, 6, &need, &detail) == RM_CZT_STATUS_OK, "C scratch_len runs");
    r = scratch_len(4.0, 6.0);
    check(r != NULL && r->xltype == xltypeNum && bits(r->val.num) == bits((double)need), "CZT.SCRATCH_LEN value");
    check(is_error(scratch_len(0.0, 6.0), xlerrNum), "CZT.SCRATCH_LEN n 0 gives #NUM!");

    check(need <= 64U, "scratch fits the harness buffer");
    check(rm_czt_czt(input, 4, 0.1, 0.05, want, 6, scratch, need, &detail) == RM_CZT_STATUS_OK, "C czt runs");
    r = fast(&g_source_array, 0.1, 0.05, 6.0);
    check(same_bits(r, want, 6), "CZT.CZT bits equal the C function");
    check(is_error(fast(&g_source_array, 0.1, 2.0, 6.0), xlerrNum), "CZT.CZT step 2 gives #NUM!");

    sref.val.num = 0.0;
    sref.xltype = xltypeSRef;
    r = fast(&sref, 0.1, 0.05, 6.0);
    check(same_bits(r, want, 6), "CZT.CZT over a reference (xlCoerce) has the same bits");
    check(g_coerce_calls == 1 && g_free_calls == g_coerce_calls + 1, "each coerced value is freed once");

    g_source_array.val.array.rows = 3;
    g_source_array.val.array.columns = 3;
    check(is_error(direct(&g_source_array, 0.1, 0.05, 6.0), xlerrValue), "odd cell count gives #VALUE!");
    g_source_array.val.array.rows = 4;
    g_source_array.val.array.columns = 2;
    g_source[3].xltype = xltypeErr;
    check(is_error(direct(&g_source_array, 0.1, 0.05, 6.0), xlerrValue), "an error cell gives #VALUE!");
    g_source[3].xltype = xltypeNum;

    {
        size_t batch_need = 0;
        rm_czt_complex64 big[64];
        check(rm_czt_czt_scratch_len(2, 3, &batch_need, &detail) == RM_CZT_STATUS_OK, "C batch scratch");
        check(batch_need + 5U <= 64U, "batch scratch fits");
        check(rm_czt_czt_batch(input, 4, 2, 0.1, 0.05, want_batch, 6, big, batch_need + 5U, &detail) ==
                  RM_CZT_STATUS_OK,
              "C batch runs");
        r = batch(&g_source_array, 2.0, 0.1, 0.05, 3.0);
        check(same_bits(r, want_batch, 6), "CZT.CZT_BATCH bits equal the C function");
        check(is_error(batch(&g_source_array, 3.0, 0.1, 0.05, 3.0), xlerrNum), "CZT.CZT_BATCH n not dividing gives #NUM!");
        check(is_error(batch(&g_source_array, 0.0, 0.1, 0.05, 3.0), xlerrNum), "CZT.CZT_BATCH n 0 gives #NUM!");
    }
}

/* The numbers of `result` are exactly `want` (row by row), in `count` cells. */
static int same_flat(const XLOPER12 *result, const double *want, size_t count)
{
    size_t i;
    if (result == NULL || (result->xltype & xltypeMask) != xltypeMulti ||
        (size_t)result->val.array.rows * (size_t)result->val.array.columns != count) {
        return 0;
    }
    for (i = 0; i < count; i++) {
        if (bits(result->val.array.lparray[i].val.num) != bits(want[i])) {
            return 0;
        }
    }
    return 1;
}

static void unc_flat(const rm_czt_complex64 *out, const rm_czt_variance64 *var, size_t rows, double *flat)
{
    size_t i;
    for (i = 0; i < rows; i++) {
        flat[5U * i] = out[i].re;
        flat[5U * i + 1U] = out[i].im;
        flat[5U * i + 2U] = var[i].re;
        flat[5U * i + 3U] = var[i].im;
        flat[5U * i + 4U] = var[i].cov;
    }
}

static FARPROC need_proc(HMODULE xll, const char *name)
{
    FARPROC address = GetProcAddress(xll, name);
    if (address == NULL) {
        (void)printf("FAIL: %s is not exported\n", name);
        g_failures++;
    }
    return address;
}

typedef XLOPER12 *(*udf_frft)(XLOPER12 *, double, double);
typedef XLOPER12 *(*udf_one)(XLOPER12 *);
typedef XLOPER12 *(*udf_two)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(*udf_unc_czt)(XLOPER12 *, XLOPER12 *, double, double, double);
typedef XLOPER12 *(*udf_unc_frft)(XLOPER12 *, XLOPER12 *, double, double);
typedef XLOPER12 *(*udf_unc_zoom)(XLOPER12 *, XLOPER12 *, double, double, double, double, double);

#define NEW_N ((size_t)4U)
#define NEW_M ((size_t)3U)

static rm_czt_complex64 g_in[NEW_N];
static double g_sd_flat[2U * NEW_N];
static rm_czt_complex64 g_sd[NEW_N];
static rm_czt_complex64 g_want_c[NEW_N];
static rm_czt_variance64 g_want_v[NEW_N];
static rm_czt_complex64 g_scratch[BIG_SCRATCH];
static double g_flat[5U * NEW_N];

static void check_spectrum_udfs(HMODULE xll)
{
    rm_czt_detail detail;
    udf_frft frft = NULL;
    udf_one inverse = NULL;
    udf_direct band = NULL;
    udf_spiral spiral = NULL;
    rm_czt_complex64 a = {1.0, 0.0};
    rm_czt_complex64 w = {0.5, -0.5};
    const double a_cells[2] = {1.0, 0.0};
    double w_cells[2] = {0.5, -0.5};
    FARPROC p_frft = need_proc(xll, "xll_frft");
    FARPROC p_inverse = need_proc(xll, "xll_frft_inverse");
    FARPROC p_band = need_proc(xll, "xll_dtft_band");
    FARPROC p_spiral = need_proc(xll, "xll_czt_spiral");

    if (p_frft == NULL || p_inverse == NULL || p_band == NULL || p_spiral == NULL) {
        return;
    }
    load_proc((void *)&frft, p_frft);
    load_proc((void *)&inverse, p_inverse);
    load_proc((void *)&band, p_band);
    load_proc((void *)&spiral, p_spiral);

    check(rm_czt_frft(g_in, NEW_N, 0.25, g_want_c, NEW_M, g_scratch, BIG_SCRATCH, &detail) == RM_CZT_STATUS_OK,
          "C frft runs");
    check(same_bits(frft(&g_source_array, 0.25, 3.0), g_want_c, NEW_M), "CZT.FRFT bits equal the C function");
    check(is_error(frft(&g_source_array, 0.25, 0.0), xlerrNum), "CZT.FRFT m 0 gives #NUM!");

    check(rm_czt_frft_inverse(g_in, NEW_N, g_want_c, NEW_N, g_scratch, BIG_SCRATCH, &detail) == RM_CZT_STATUS_OK,
          "C frft_inverse runs");
    check(same_bits(inverse(&g_source_array), g_want_c, NEW_N), "CZT.FRFT_INVERSE bits equal the C function");

    check(rm_czt_dtft_band(g_in, NEW_N, 0.1, 0.05, g_want_c, NEW_M, g_scratch, BIG_SCRATCH, &detail) ==
              RM_CZT_STATUS_OK,
          "C dtft_band runs");
    check(same_bits(band(&g_source_array, 0.1, 0.05, 3.0), g_want_c, NEW_M), "CZT.DTFT_BAND bits equal the C function");
    check(is_error(band(&g_source_array, 0.1, 2.0, 3.0), xlerrNum), "CZT.DTFT_BAND step 2 gives #NUM!");

    check(rm_czt_czt_spiral(g_in, NEW_N, a, w, g_want_c, NEW_M, g_scratch, BIG_SCRATCH, &detail) == RM_CZT_STATUS_OK,
          "C czt_spiral runs");
    make_array(1, a_cells, 2U, 2U);
    make_array(2, w_cells, 2U, 2U);
    check(same_bits(spiral(&g_source_array, &g_replay_arrays[1], &g_replay_arrays[2], 3.0), g_want_c, NEW_M),
          "CZT.CZT_SPIRAL bits equal the C function");
    w_cells[0] = 0.0;
    w_cells[1] = 0.0;
    make_array(2, w_cells, 2U, 2U);
    check(is_error(spiral(&g_source_array, &g_replay_arrays[1], &g_replay_arrays[2], 3.0), xlerrNum),
          "CZT.CZT_SPIRAL w 0 gives #NUM!");
}

static void check_real_band_udf(HMODULE xll)
{
    rm_czt_detail detail;
    udf_direct real_band = NULL;
    const double real_in[NEW_N] = {1.0, 0.0, -1.0, 0.0};
    FARPROC p_real = need_proc(xll, "xll_dtft_band_real");

    if (p_real == NULL) {
        return;
    }
    load_proc((void *)&real_band, p_real);
    check(rm_czt_dtft_band_real(real_in, NEW_N, 0.1, 0.05, g_want_c, NEW_M, g_scratch, BIG_SCRATCH, &detail) ==
              RM_CZT_STATUS_OK,
          "C dtft_band_real runs");
    make_array(0, real_in, NEW_N, 1U);
    check(same_bits(real_band(&g_replay_arrays[0], 0.1, 0.05, 3.0), g_want_c, NEW_M),
          "CZT.DTFT_BAND_REAL bits equal the C function");
    check(is_error(real_band(&g_replay_arrays[0], 0.1, 2.0, 3.0), xlerrNum), "CZT.DTFT_BAND_REAL step 2 gives #NUM!");
}

static void check_real_band_u_udf(HMODULE xll)
{
    typedef XLOPER12 *(*udf_real_unc)(XLOPER12 *, XLOPER12 *, double, double, double);
    udf_real_unc real_unc = NULL;
    const XLOPER12 *ok_result = NULL;
    FARPROC p_unc = need_proc(xll, "xll_dtft_band_real_u");
    const double real_in[NEW_N] = {1.0, 0.0, -1.0, 0.0};
    const double dev[NEW_N] = {0.1, 0.1, 0.1, 0.1};

    if (p_unc == NULL) {
        return;
    }
    load_proc((void *)&real_unc, p_unc);
    make_array(0, real_in, NEW_N, 1U);
    make_array(1, dev, NEW_N, 1U);
    ok_result = real_unc(&g_replay_arrays[0], &g_replay_arrays[1], 0.1, 0.05, 3.0);
    check(ok_result != NULL && (ok_result->xltype & xltypeMask) != xltypeErr, "CZT.DTFT_BAND_REAL_U runs");
    check(is_error(real_unc(&g_replay_arrays[0], &g_replay_arrays[1], 0.1, 2.0, 3.0), xlerrNum),
          "CZT.DTFT_BAND_REAL_U step 2 gives #NUM!");
}

static void check_zoom_udfs(HMODULE xll)
{
    rm_czt_detail detail;
    udf_band band = NULL;
    udf_zoom zoom = NULL;
    udf_two amp = NULL;
    const double real_in[NEW_N] = {1.0, 0.0, -1.0, 0.0};
    double freqs[NEW_M];
    rm_czt_complex64 value = {3.0, 4.0};
    rm_czt_variance64 variance = {0.1, 0.2, 0.05};
    double pair[2];
    const double value_cells[2] = {3.0, 4.0};
    const double variance_cells[3] = {0.1, 0.2, 0.05};
    FARPROC p_band = need_proc(xll, "xll_band_frequencies");
    FARPROC p_zoom = need_proc(xll, "xll_zoom_fft");
    FARPROC p_amp = need_proc(xll, "xll_amplitude_phase_u");

    if (p_band == NULL || p_zoom == NULL || p_amp == NULL) {
        return;
    }
    load_proc((void *)&band, p_band);
    load_proc((void *)&zoom, p_zoom);
    load_proc((void *)&amp, p_amp);

    check(rm_czt_band_frequencies(0.5, 1.5, 1, freqs, NEW_M, &detail) == RM_CZT_STATUS_OK, "C band_frequencies runs");
    check(same_flat(band(0.5, 1.5, 3.0, 1.0), freqs, NEW_M), "CZT.BAND_FREQUENCIES bits equal the C function");
    check(is_error(band(1.5, 0.5, 3.0, 1.0), xlerrNum), "CZT.BAND_FREQUENCIES low above high gives #NUM!");

    make_array(1, real_in, NEW_N, 1U);
    check(rm_czt_zoom_fft(real_in, NEW_N, 0.5, 1.5, 4.0, 1, g_want_c, NEW_M, g_scratch, BIG_SCRATCH, &detail) ==
              RM_CZT_STATUS_OK,
          "C zoom_fft runs");
    check(same_bits(zoom(&g_replay_arrays[1], 0.5, 1.5, 4.0, 3.0, 1.0), g_want_c, NEW_M),
          "CZT.ZOOM_FFT bits equal the C function");
    check(is_error(zoom(&g_replay_arrays[1], 0.5, 1.5, 4.0, 0.0, 1.0), xlerrNum), "CZT.ZOOM_FFT m 0 gives #NUM!");

    check(rm_czt_amplitude_phase_u(value, variance, &pair[0], &pair[1], &detail) == RM_CZT_STATUS_OK,
          "C amplitude_phase_u runs");
    make_array(1, value_cells, 2U, 2U);
    make_array(2, variance_cells, 3U, 3U);
    check(same_flat(amp(&g_replay_arrays[1], &g_replay_arrays[2]), pair, 2U),
          "CZT.AMPLITUDE_PHASE_U bits equal the C function");
    check(is_error(amp(&g_replay_arrays[1], &g_replay_arrays[1]), xlerrValue),
          "CZT.AMPLITUDE_PHASE_U with 2 variance cells gives #VALUE!");
}

static void check_uncertainty_udfs(HMODULE xll)
{
    rm_czt_detail detail;
    udf_unc_czt unc_czt = NULL;
    udf_unc_czt unc_band = NULL;
    udf_unc_frft unc_frft = NULL;
    udf_unc_zoom unc_zoom = NULL;
    const double real_in[NEW_N] = {1.0, 0.0, -1.0, 0.0};
    const double real_sd[NEW_N] = {0.1, 0.1, 0.1, 0.1};
    FARPROC p_czt = need_proc(xll, "xll_czt_u");
    FARPROC p_band = need_proc(xll, "xll_dtft_band_u");
    FARPROC p_frft = need_proc(xll, "xll_frft_u");
    FARPROC p_zoom = need_proc(xll, "xll_zoom_fft_u");

    if (p_czt == NULL || p_band == NULL || p_frft == NULL || p_zoom == NULL) {
        return;
    }
    load_proc((void *)&unc_czt, p_czt);
    load_proc((void *)&unc_band, p_band);
    load_proc((void *)&unc_frft, p_frft);
    load_proc((void *)&unc_zoom, p_zoom);
    make_array(1, g_sd_flat, 2U * NEW_N, 2U);

    check(rm_czt_czt_u(g_in, NEW_N, g_sd, NEW_N, 0.1, 0.05, g_want_c, NEW_M, g_want_v, NEW_M, g_scratch,
                       BIG_SCRATCH, &detail) == RM_CZT_STATUS_OK,
          "C czt_u runs");
    unc_flat(g_want_c, g_want_v, NEW_M, g_flat);
    check(same_flat(unc_czt(&g_source_array, &g_replay_arrays[1], 0.1, 0.05, 3.0), g_flat, 5U * NEW_M),
          "CZT.CZT_U bits equal the C function");
    check(is_error(unc_czt(&g_source_array, &g_replay_arrays[1], 0.1, 2.0, 3.0), xlerrNum),
          "CZT.CZT_U step 2 gives #NUM!");

    check(rm_czt_dtft_band_u(g_in, NEW_N, g_sd, NEW_N, 0.1, 0.05, g_want_c, NEW_M, g_want_v, NEW_M, g_scratch,
                             BIG_SCRATCH, &detail) == RM_CZT_STATUS_OK,
          "C dtft_band_u runs");
    unc_flat(g_want_c, g_want_v, NEW_M, g_flat);
    check(same_flat(unc_band(&g_source_array, &g_replay_arrays[1], 0.1, 0.05, 3.0), g_flat, 5U * NEW_M),
          "CZT.DTFT_BAND_U bits equal the C function");

    check(rm_czt_frft_u(g_in, NEW_N, g_sd, NEW_N, 0.25, g_want_c, NEW_M, g_want_v, NEW_M, g_scratch, BIG_SCRATCH,
                        &detail) == RM_CZT_STATUS_OK,
          "C frft_u runs");
    unc_flat(g_want_c, g_want_v, NEW_M, g_flat);
    check(same_flat(unc_frft(&g_source_array, &g_replay_arrays[1], 0.25, 3.0), g_flat, 5U * NEW_M),
          "CZT.FRFT_U bits equal the C function");

    check(rm_czt_zoom_fft_u(real_in, NEW_N, real_sd, NEW_N, 0.5, 1.5, 4.0, 1, g_want_c, NEW_M, g_want_v, NEW_M,
                            g_scratch, BIG_SCRATCH, &detail) == RM_CZT_STATUS_OK,
          "C zoom_fft_u runs");
    unc_flat(g_want_c, g_want_v, NEW_M, g_flat);
    make_array(2, real_in, NEW_N, 1U);
    make_array(0, real_sd, NEW_N, 1U);
    check(same_flat(unc_zoom(&g_replay_arrays[2], &g_replay_arrays[0], 0.5, 1.5, 4.0, 3.0, 1.0), g_flat,
                    5U * NEW_M),
          "CZT.ZOOM_FFT_U bits equal the C function");
}

#include "docs.c" // NOLINT(bugprone-suspicious-include)

/* One valid input for each new UDF: the bits equal the C function. */
static void check_new_udfs(HMODULE xll)
{
    size_t i;
    fill_source(NEW_N);
    for (i = 0; i < NEW_N; i++) {
        g_in[i].re = g_source[2U * i].val.num;
        g_in[i].im = g_source[2U * i + 1U].val.num;
        g_sd[i].re = 0.1;
        g_sd[i].im = 0.2;
        g_sd_flat[2U * i] = 0.1;
        g_sd_flat[2U * i + 1U] = 0.2;
    }
    check_spectrum_udfs(xll);
    check_zoom_udfs(xll);
    check_real_band_udf(xll);
    check_real_band_u_udf(xll);
    check_uncertainty_udfs(xll);
}

/* Independent mpmath rows. This is separate from the C forwarding bit checks. */
#define FRESH_ITEMS 512U
static double g_fresh_x[FRESH_ITEMS];
static double g_fresh_sd[FRESH_ITEMS];
static double g_fresh_want[FRESH_ITEMS];

static size_t fresh_split(char *text, char separator, char **fields, size_t capacity)
{
    size_t count = 0U;
    char *at = text;
    while (at != NULL && count < capacity) {
        char *next = strchr(at, separator);
        fields[count++] = at;
        if (next != NULL) {
            *next = '\0';
        }
        at = next != NULL ? next + 1 : NULL;
    }
    check(at == NULL, "fresh field capacity");
    return count;
}

static size_t fresh_numbers(const char *text, double *out)
{
    size_t count = 0U;
    const char *at = text;
    while (*at != '\0' && count < FRESH_ITEMS) {
        char *end = NULL;
        out[count++] = strtod(at, &end);
        if (end == at || (*end != '\0' && *end != ',' && *end != '\r' && *end != '\n')) {
            check(0, "fresh number syntax");
            return 0U;
        }
        at = *end == ',' ? end + 1 : end;
        if (*at != ',') {
            if (*at == '\r' || *at == '\n') {
                break;
            }
        }
    }
    check(count < FRESH_ITEMS, "fresh number capacity");
    return count;
}

static void fresh_compare(const XLOPER12 *result, size_t m, size_t count, double bound, int phase)
{
    size_t i;
    size_t width = phase ? 2U : 5U;
    check(result != NULL, "fresh result is present");
    if (result == NULL) {
        return;
    }
    check((result->xltype & xltypeMask) == xltypeMulti, "fresh result is an array");
    if ((result->xltype & xltypeMask) != xltypeMulti) {
        return;
    }
    check(result->val.array.rows == (int32_t)m && result->val.array.columns == (int32_t)width,
          "fresh result shape");
    if (result->val.array.rows != (int32_t)m || result->val.array.columns != (int32_t)width) {
        return;
    }
    check(count == m * width, "fresh oracle shape");
    for (i = 0U; i < m * width && i < count; i++) {
        size_t index = i;
        double difference;
        if (!phase) {
            size_t column = i % 5U;
            size_t row = i / 5U;
            index = column < 2U ? 2U * row + column : 2U * m + 3U * row + column - 2U;
        }
        difference = result->val.array.lparray[i].val.num - g_fresh_want[index];
        check(result->val.array.lparray[i].xltype == xltypeNum && difference <= bound && difference >= -bound,
              "XLL independent extension field");
    }
}

static XLOPER12 *fresh_transform(HMODULE xll, const char *name, double start, double step, double m)
{
    char export_name[64];
    FARPROC address;
    (void)snprintf(export_name, sizeof export_name, "xll_%s", name);
    address = need_proc(xll, export_name);
    if (address == NULL) {
        return NULL;
    }
    if (strcmp(name, "frft_u") == 0) {
        udf_unc_frft fn = NULL;
        load_proc((void *)&fn, address);
        return fn(&g_replay_arrays[0], &g_replay_arrays[1], step, m);
    }
    if (strcmp(name, "zoom_fft_u") == 0) {
        udf_unc_zoom fn = NULL;
        load_proc((void *)&fn, address);
        return fn(&g_replay_arrays[0], &g_replay_arrays[1], start, start + m * step, 1.0, m, 0.0);
    }
    {
        udf_unc_czt fn = NULL;
        load_proc((void *)&fn, address);
        return fn(&g_replay_arrays[0], &g_replay_arrays[1], start, step, m);
    }
}

static void fresh_row(HMODULE xll, char **row, size_t *counts)
{
    const char *names[6] = {"czt_u", "frft_u", "dtft_band_u", "dtft_band_real_u", "zoom_fft_u", "amplitude_phase_u"};
    char *args[5];
    size_t kind;
    size_t count;
    size_t argc;
    for (kind = 0U; kind < 6U && strcmp(names[kind], row[0]) != 0; kind++) {
    }
    if (kind == 6U) {
        return;
    }
    argc = fresh_split(row[1], ';', args, 5U);
    check(argc == 5U, "fresh argument count");
    if (argc != 5U) {
        return;
    }
    count = fresh_numbers(row[2], g_fresh_want);
    if (kind == 5U) {
        const double value[2] = {strtod(args[0], NULL), strtod(args[1], NULL)};
        const double variance[3] = {strtod(args[2], NULL), strtod(args[3], NULL), strtod(args[4], NULL)};
        udf_two fn = NULL;
        FARPROC address = need_proc(xll, "xll_amplitude_phase_u");
        if (address == NULL) {
            return;
        }
        load_proc((void *)&fn, address);
        make_array(0U, value, 2U, 2U);
        make_array(1U, variance, 3U, 3U);
        fresh_compare(fn(&g_replay_arrays[0], &g_replay_arrays[1]), 1U, count, 64.0 * 0x1p-52, 1);
    } else {
        size_t length = fresh_numbers(args[3], g_fresh_x);
        size_t sd_length = fresh_numbers(args[4], g_fresh_sd);
        size_t n = length / 2U;
        double start = strtod(args[0], NULL);
        double step = strtod(args[1], NULL);
        double m = strtod(args[2], NULL);
        double scale = strtod(row[4], NULL);
        double bound = (scale > 1.0 ? scale : 1.0) * 32.0 * ((double)n + 1.0) * (m + 1.0) * 0x1p-52;
        check(sd_length == length && length % 2U == 0U, "fresh sample shape");
        if (kind == 3U || kind == 4U) {
            size_t i;
            for (i = 0U; i < n; i++) {
                g_fresh_x[i] = g_fresh_x[2U * i];
                g_fresh_sd[i] = g_fresh_sd[2U * i];
            }
            make_array(0U, g_fresh_x, n, 1U);
            make_array(1U, g_fresh_sd, n, 1U);
        } else {
            make_array(0U, g_fresh_x, length, 2U);
            make_array(1U, g_fresh_sd, sd_length, 2U);
        }
        fresh_compare(fresh_transform(xll, row[0], start, step, m), (size_t)m, count, bound, 0);
    }
    counts[kind]++;
}

static void check_fresh_extensions(HMODULE xll)
{
    FILE *file = fopen("tests/sverif/generated/fresh_points.tsv", "rb");
    size_t counts[6] = {0U};
    size_t i;
    check(file != NULL, "open independent extension fixture");
    if (file == NULL) {
        return;
    }
    while (fgets(g_line, (int)sizeof g_line, file) != NULL) {
        char *row[5];
        if (g_line[0] == '#' || strncmp(g_line, "function\t", 9U) == 0) {
            continue;
        }
        if (fresh_split(g_line, '\t', row, 5U) == 5U) {
            fresh_row(xll, row, counts);
        }
    }
    check(ferror(file) == 0, "read independent fixture");
    (void)fclose(file);
    for (i = 0U; i < 6U; i++) {
        check(counts[i] == 20U, "all independent extension rows");
    }
    (void)puts("XLL independent extensions: 120 rows checked");
}

int main(int argc, char **argv)
{
    wchar_t path[MAX_PATH];
    HMODULE xll;
    FARPROC info;

    if (argc < 2 || MultiByteToWideChar(CP_ACP, 0, argv[1], -1, path, MAX_PATH) == 0) {
        (void)puts("usage: harness <xll>");
        return 2;
    }
    xll = LoadLibraryW(path);
    if (xll == NULL) {
        (void)printf("FAIL: cannot load %s (error %lu)\n", argv[1], (unsigned long)GetLastError());
        return 1;
    }
    check_registration(xll);
    check_udfs(xll);
    check_new_udfs(xll);
    check_fresh_extensions(xll);
    run_docs_check(xll, "docs/excel-xll.md");
    if (argc >= 3) {
        run_replay(xll, argv[2]);
    } else {
        (void)puts("NOTE: no results file argument; the replay did not run");
    }
    info = GetProcAddress(xll, "xlAddInManagerInfo12");
    check(info != NULL && GetProcAddress(xll, "xlAutoClose") != NULL, "xlAddInManagerInfo12 and xlAutoClose are exported");
    (void)printf("harness: %u rows registered, %d failures\n", (unsigned)g_register_count, g_failures);
    return g_failures == 0 ? 0 : 1;
}
