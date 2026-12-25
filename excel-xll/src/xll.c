/* The XLL: user defined functions of ricemath-czt for Excel (64-bit Windows).
 * Each UDF has the Excel name CZT.<ID> and calls the C library of capi/. */
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

#include "ricemath_czt.h"
#include "xll_abi.h"

#define XLL_EXPORT __declspec(dllexport)
#define MAX_COUNT 9007199254740992.0 /* 2^53: the largest whole number that a double holds */
#define MAX_SHEET_ROWS 1048576U
#define MAX_REGISTER_ARGS 32U
#define MAX_TEXT 255U

typedef int32_t (*fn_plain)(const rm_czt_complex64 *, size_t, double, double, rm_czt_complex64 *, size_t,
                            rm_czt_detail *);
typedef int32_t (*fn_scratch)(const rm_czt_complex64 *, size_t, double, double, rm_czt_complex64 *, size_t,
                              rm_czt_complex64 *, size_t, rm_czt_detail *);
typedef int32_t (*fn_batch)(const rm_czt_complex64 *, size_t, size_t, double, double, rm_czt_complex64 *, size_t,
                            rm_czt_complex64 *, size_t, rm_czt_detail *);
typedef int32_t (*fn_len)(size_t, size_t, size_t *, rm_czt_detail *);

/* The result of the call in progress on this thread: the cell block of the last array stays until the next call. */
static _Thread_local XLOPER12 g_result;
static _Thread_local XLOPER12 *g_cells;

/* The XLOPER12 of this thread for text results. */
static _Thread_local XCHAR g_text[MAX_TEXT + 1U];

static int excel12v(int xlfn, XLOPER12 *res, int count, XLOPER12 **opers)
{
    static xl_callback12 callback;
    if (callback == NULL) {
        FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
        if (address == NULL) {
            return xlretFailed;
        }
        memcpy((void *)&callback, (const void *)&address, sizeof callback);
    }
    return callback(xlfn, count, opers, res);
}

static XLOPER12 *fail(int32_t code)
{
    free(g_cells);
    g_cells = NULL;
    g_result.val.err = code;
    g_result.xltype = xltypeErr;
    return &g_result;
}

/* A counted string: item 0 holds the length. Text longer than 255 items is cut. */
static void set_text(XCHAR *buffer, const char *source, size_t length)
{
    size_t i;
    size_t used = length < MAX_TEXT ? length : MAX_TEXT;
    for (i = 0; i < used; i++) {
        buffer[i + 1U] = (XCHAR)(unsigned char)source[i];
    }
    buffer[0] = (XCHAR)used;
}

/* A whole number from 0 to 2^53: the C type of a checked integer is a double of Excel. */
static int to_count(double value, size_t *out)
{
    if (!(value >= 0.0 && value <= MAX_COUNT)) {
        return 0;
    }
    *out = (size_t)value;
    return (double)*out == value;
}

static int32_t error_code(int32_t status)
{
    return status == RM_CZT_STATUS_INVALID_INPUT ? xlerrNum : xlerrValue;
}

/* The samples of a range, row by row, as complex numbers. */
typedef struct samples {
    rm_czt_complex64 *items;
    size_t count;
} samples;

/* Copy the cells of a multi value into a new block of doubles, row by row. */
static int copy_cells(const XLOPER12 *source, double **items, size_t *count)
{
    size_t cell_count;
    size_t i;
    const XLOPER12 *cells = source->val.array.lparray;

    if ((source->xltype & xltypeMask) != xltypeMulti || source->val.array.rows <= 0 || source->val.array.columns <= 0) {
        return 0;
    }
    cell_count = (size_t)source->val.array.rows * (size_t)source->val.array.columns;
    if (cell_count > (size_t)2U * (size_t)MAX_SHEET_ROWS) {
        return 0;
    }
    *items = malloc(cell_count * sizeof(double));
    if (*items == NULL) {
        return 0;
    }
    for (i = 0; i < cell_count; i++) {
        if ((cells[i].xltype & xltypeMask) != xltypeNum) {
            free(*items);
            *items = NULL;
            return 0;
        }
        (*items)[i] = cells[i].val.num;
    }
    *count = cell_count;
    return 1;
}

/* The numbers of a range or an array, row by row. */
static int read_flat(XLOPER12 *arg, double **items, size_t *count)
{
    XLOPER12 tmp;
    XLOPER12 kind;
    XLOPER12 *opers[2];
    XLOPER12 *free_opers[1];
    int ok;
    const uint32_t type = arg->xltype & xltypeMask;

    *items = NULL;
    *count = 0;
    if (type != xltypeRef && type != xltypeSRef) {
        return copy_cells(arg, items, count);
    }
    kind.val.w = xltypeMulti;
    kind.xltype = xltypeInt;
    opers[0] = arg;
    opers[1] = &kind;
    if (excel12v(xlCoerce, &tmp, 2, opers) != xlretSuccess) {
        return 0;
    }
    ok = copy_cells(&tmp, items, count);
    free_opers[0] = &tmp;
    (void)excel12v(xlFree, NULL, 1, free_opers);
    return ok;
}

/* The samples of a range: real and imaginary cells alternate. */
static int read_samples(XLOPER12 *arg, samples *out)
{
    double *flat;
    size_t count;
    size_t i;

    out->items = NULL;
    out->count = 0;
    if (!read_flat(arg, &flat, &count)) {
        return 0;
    }
    if (count % 2U != 0U) {
        free(flat);
        return 0;
    }
    out->items = malloc((count / 2U + 1U) * sizeof(rm_czt_complex64));
    if (out->items == NULL) {
        free(flat);
        return 0;
    }
    for (i = 0; i < count / 2U; i++) {
        out->items[i].re = flat[2U * i];
        out->items[i].im = flat[2U * i + 1U];
    }
    out->count = count / 2U;
    free(flat);
    return 1;
}

/* Make the cell block of an array result: two columns, `rows` rows. */
static XLOPER12 *array_result(const rm_czt_complex64 *values, size_t rows)
{
    size_t i;
    XLOPER12 *cells = malloc(rows * 2U * sizeof(XLOPER12));
    if (cells == NULL) {
        return fail(xlerrValue);
    }
    for (i = 0; i < rows; i++) {
        memset(&cells[2U * i], 0, 2U * sizeof(XLOPER12));
        cells[2U * i].val.num = values[i].re;
        cells[2U * i].xltype = xltypeNum;
        cells[2U * i + 1U].val.num = values[i].im;
        cells[2U * i + 1U].xltype = xltypeNum;
    }
    free(g_cells);
    g_cells = cells;
    memset(&g_result, 0, sizeof g_result);
    g_result.val.array.lparray = cells;
    g_result.val.array.rows = (int32_t)rows;
    g_result.val.array.columns = 2;
    g_result.xltype = xltypeMulti;
    return &g_result;
}

static XLOPER12 *number_result(double value)
{
    free(g_cells);
    g_cells = NULL;
    memset(&g_result, 0, sizeof g_result);
    g_result.val.num = value;
    g_result.xltype = xltypeNum;
    return &g_result;
}

static XLOPER12 *finish(int32_t status, const rm_czt_complex64 *out, size_t rows)
{
    return status == RM_CZT_STATUS_OK ? array_result(out, rows) : fail(error_code(status));
}

static XLOPER12 *shape_direct(XLOPER12 *x, double start, double step, double m, fn_plain call)
{
    samples in;
    size_t count;
    rm_czt_complex64 *out;
    rm_czt_detail detail;
    int32_t status;
    XLOPER12 *result;

    if (!to_count(m, &count) || count > MAX_SHEET_ROWS) {
        return fail(xlerrNum);
    }
    if (!read_samples(x, &in)) {
        return fail(xlerrValue);
    }
    out = malloc((count + 1U) * sizeof(rm_czt_complex64));
    if (out == NULL) {
        free(in.items);
        return fail(xlerrValue);
    }
    status = call(in.items, in.count, start, step, out, count, &detail);
    result = finish(status, out, count);
    free(out);
    free(in.items);
    return result;
}

static XLOPER12 *shape_fast(XLOPER12 *x, double start, double step, double m, fn_scratch call)
{
    samples in;
    size_t count;
    size_t scratch_len = 0;
    rm_czt_complex64 *out;
    rm_czt_complex64 *scratch;
    rm_czt_detail detail;
    int32_t status;
    XLOPER12 *result;

    if (!to_count(m, &count) || count > MAX_SHEET_ROWS) {
        return fail(xlerrNum);
    }
    if (!read_samples(x, &in)) {
        return fail(xlerrValue);
    }
    status = rm_czt_czt_scratch_len(in.count, count, &scratch_len, &detail);
    if (status != RM_CZT_STATUS_OK || scratch_len > SIZE_MAX / sizeof(rm_czt_complex64) - 1U) {
        free(in.items);
        return fail(status != RM_CZT_STATUS_OK ? error_code(status) : xlerrNum);
    }
    scratch_len += in.count + count + 8U;
    out = malloc((count + 1U) * sizeof(rm_czt_complex64));
    scratch = malloc((scratch_len + 1U) * sizeof(rm_czt_complex64));
    if (out == NULL || scratch == NULL) {
        free(out);
        free(scratch);
        free(in.items);
        return fail(xlerrValue);
    }
    status = call(in.items, in.count, start, step, out, count, scratch, scratch_len, &detail);
    result = finish(status, out, count);
    free(scratch);
    free(out);
    free(in.items);
    return result;
}

static XLOPER12 *shape_batch(XLOPER12 *x, double n, double start, double step, double m, fn_batch call)
{
    samples in;
    size_t row_in;
    size_t row_out;
    size_t total;
    size_t scratch_len = 0;
    rm_czt_complex64 *out;
    rm_czt_complex64 *scratch;
    rm_czt_detail detail;
    int32_t status;
    XLOPER12 *result;

    if (!to_count(n, &row_in) || !to_count(m, &row_out) || row_in == 0U || row_out == 0U ||
        row_out > MAX_SHEET_ROWS) {
        return fail(xlerrNum);
    }
    if (!read_samples(x, &in)) {
        return fail(xlerrValue);
    }
    if (in.count % row_in != 0U || in.count / row_in > MAX_SHEET_ROWS / row_out) {
        free(in.items);
        return fail(xlerrNum);
    }
    total = in.count / row_in * row_out;
    status = rm_czt_czt_scratch_len(row_in, row_out, &scratch_len, &detail);
    if (status != RM_CZT_STATUS_OK || scratch_len > (size_t)MAX_SHEET_ROWS * 64U) {
        free(in.items);
        return fail(status != RM_CZT_STATUS_OK ? error_code(status) : xlerrNum);
    }
    scratch_len += row_in + row_out;
    out = malloc((total + 1U) * sizeof(rm_czt_complex64));
    scratch = malloc((scratch_len + 1U) * sizeof(rm_czt_complex64));
    if (out == NULL || scratch == NULL) {
        free(out);
        free(scratch);
        free(in.items);
        return fail(xlerrValue);
    }
    status = call(in.items, in.count, row_in, start, step, out, total, scratch, scratch_len, &detail);
    result = finish(status, out, total);
    free(scratch);
    free(out);
    free(in.items);
    return result;
}

static XLOPER12 *shape_len(double n, double m, fn_len call)
{
    size_t count_n;
    size_t count_m;
    size_t length = 0;
    rm_czt_detail detail;

    if (!to_count(n, &count_n) || !to_count(m, &count_m)) {
        return fail(xlerrNum);
    }
    if (call(count_n, count_m, &length, &detail) != RM_CZT_STATUS_OK) {
        return fail(xlerrNum);
    }
    return number_result((double)length);
}

/* A job of the new shapes: every block of memory is held here and freed together. */
#define BAG_SIZE 12U
#define UNC_COLUMNS 5U
typedef struct job {
    void *bag[BAG_SIZE];
    size_t held;
    size_t rows;
    size_t scratch_len;
    rm_czt_complex64 *out;
    rm_czt_complex64 *scratch;
    rm_czt_variance64 *var;
    rm_czt_detail detail;
} job;

typedef int32_t (*fn_frft)(const rm_czt_complex64 *, size_t, double, rm_czt_complex64 *, size_t,
                           rm_czt_complex64 *, size_t, rm_czt_detail *);
typedef int32_t (*fn_inverse)(const rm_czt_complex64 *, size_t, rm_czt_complex64 *, size_t, rm_czt_complex64 *,
                              size_t, rm_czt_detail *);
typedef int32_t (*fn_spiral)(const rm_czt_complex64 *, size_t, rm_czt_complex64, rm_czt_complex64,
                             rm_czt_complex64 *, size_t, rm_czt_complex64 *, size_t, rm_czt_detail *);
typedef int32_t (*fn_band)(double, double, int32_t, double *, size_t, rm_czt_detail *);
typedef int32_t (*fn_zoom)(const double *, size_t, double, double, double, int32_t, rm_czt_complex64 *, size_t,
                           rm_czt_complex64 *, size_t, rm_czt_detail *);
typedef int32_t (*fn_real_band)(const double *, size_t, double, double, rm_czt_complex64 *, size_t,
                                rm_czt_complex64 *, size_t, rm_czt_detail *);
typedef int32_t (*fn_unc_real_band)(const double *, size_t, const double *, size_t, double, double,
                                    rm_czt_complex64 *, size_t, rm_czt_variance64 *, size_t, rm_czt_complex64 *, size_t,
                                    rm_czt_detail *);
typedef int32_t (*fn_unc_czt)(const rm_czt_complex64 *, size_t, const rm_czt_complex64 *, size_t, double, double,
                              rm_czt_complex64 *, size_t, rm_czt_variance64 *, size_t, rm_czt_complex64 *, size_t,
                              rm_czt_detail *);
typedef int32_t (*fn_unc_frft)(const rm_czt_complex64 *, size_t, const rm_czt_complex64 *, size_t, double,
                               rm_czt_complex64 *, size_t, rm_czt_variance64 *, size_t, rm_czt_complex64 *, size_t,
                               rm_czt_detail *);
typedef int32_t (*fn_unc_zoom)(const double *, size_t, const double *, size_t, double, double, double, int32_t,
                               rm_czt_complex64 *, size_t, rm_czt_variance64 *, size_t, rm_czt_complex64 *, size_t,
                               rm_czt_detail *);
typedef int32_t (*fn_amp)(rm_czt_complex64, rm_czt_variance64, double *, double *, rm_czt_detail *);

static void job_init(job *j)
{
    memset(j, 0, sizeof *j);
}

static void job_release(job *j)
{
    while (j->held > 0U) {
        j->held--;
        free(j->bag[j->held]);
    }
}

/* Keep a block of memory; it is freed with the job. A null block or a full bag gives 0. */
static int job_hold(job *j, void *block)
{
    if (block == NULL) {
        return 0;
    }
    if (j->held >= BAG_SIZE) {
        free(block);
        return 0;
    }
    j->bag[j->held++] = block;
    return 1;
}

static void *job_take(job *j, size_t count, size_t size)
{
    void *block = calloc(count + 1U, size);
    return job_hold(j, block) ? block : NULL;
}

static int32_t job_rows(job *j, double m)
{
    size_t count;
    if (!to_count(m, &count) || count == 0U || count > MAX_SHEET_ROWS) {
        return xlerrNum;
    }
    j->rows = count;
    return 0;
}

static int32_t job_complex(job *j, XLOPER12 *arg, samples *dst)
{
    if (!read_samples(arg, dst)) {
        return xlerrValue;
    }
    return job_hold(j, dst->items) ? 0 : xlerrValue;
}

static int32_t job_real(job *j, XLOPER12 *arg, double **items, size_t *count)
{
    if (!read_flat(arg, items, count)) {
        return xlerrValue;
    }
    return job_hold(j, *items) ? 0 : xlerrValue;
}

/* The output block, the scratch block and, if wanted, the variance block for `n` input samples. */
static int32_t job_buffers(job *j, size_t n, int with_variance)
{
    size_t base = 0;
    int32_t status = rm_czt_czt_scratch_len(n, j->rows, &base, &j->detail);

    if (status != RM_CZT_STATUS_OK || base > (size_t)MAX_SHEET_ROWS * 64U) {
        return status != RM_CZT_STATUS_OK ? error_code(status) : xlerrNum;
    }
    j->scratch_len = base + n + j->rows + 8U;
    j->out = job_take(j, j->rows, sizeof *j->out);
    j->scratch = job_take(j, j->scratch_len, sizeof *j->scratch);
    if (with_variance) {
        j->var = job_take(j, j->rows, sizeof *j->var);
    }
    return (j->out != NULL && j->scratch != NULL && (!with_variance || j->var != NULL)) ? 0 : xlerrValue;
}

static XLOPER12 *job_fail(job *j, int32_t code)
{
    job_release(j);
    return fail(code);
}

/* An array result of `rows` rows and `cols` columns from numbers row by row. */
static XLOPER12 *flat_result(const double *values, size_t rows, size_t cols)
{
    size_t i;
    XLOPER12 *cells = malloc(rows * cols * sizeof(XLOPER12) + 1U);
    if (cells == NULL) {
        return fail(xlerrValue);
    }
    memset(cells, 0, rows * cols * sizeof(XLOPER12));
    for (i = 0; i < rows * cols; i++) {
        cells[i].val.num = values[i];
        cells[i].xltype = xltypeNum;
    }
    free(g_cells);
    g_cells = cells;
    memset(&g_result, 0, sizeof g_result);
    g_result.val.array.lparray = cells;
    g_result.val.array.rows = (int32_t)rows;
    g_result.val.array.columns = (int32_t)cols;
    g_result.xltype = xltypeMulti;
    return &g_result;
}

static XLOPER12 *job_complex_done(job *j, int32_t status)
{
    XLOPER12 *result = finish(status, j->out, j->rows);
    job_release(j);
    return result;
}

static XLOPER12 *job_flat_done(job *j, int32_t status, const double *values, size_t cols)
{
    XLOPER12 *result = status == RM_CZT_STATUS_OK ? flat_result(values, j->rows, cols) : fail(error_code(status));
    job_release(j);
    return result;
}

/* Output and variance: re, im, variance of re, variance of im, covariance for each row. */
static XLOPER12 *job_unc_done(job *j, int32_t status)
{
    size_t i;
    double *flat;

    if (status != RM_CZT_STATUS_OK) {
        return job_fail(j, error_code(status));
    }
    flat = job_take(j, j->rows * UNC_COLUMNS, sizeof(double));
    if (flat == NULL) {
        return job_fail(j, xlerrValue);
    }
    for (i = 0; i < j->rows; i++) {
        flat[UNC_COLUMNS * i] = j->out[i].re;
        flat[UNC_COLUMNS * i + 1U] = j->out[i].im;
        flat[UNC_COLUMNS * i + 2U] = j->var[i].re;
        flat[UNC_COLUMNS * i + 3U] = j->var[i].im;
        flat[UNC_COLUMNS * i + 4U] = j->var[i].cov;
    }
    return job_flat_done(j, status, flat, UNC_COLUMNS);
}

static XLOPER12 *shape_frft(XLOPER12 *x, double alpha, double m, fn_frft call)
{
    job j;
    samples in;
    int32_t err;

    job_init(&j);
    err = job_rows(&j, m);
    err = err == 0 ? job_complex(&j, x, &in) : err;
    err = err == 0 ? job_buffers(&j, in.count, 0) : err;
    if (err != 0) {
        return job_fail(&j, err);
    }
    return job_complex_done(
        &j, call(in.items, in.count, alpha, j.out, j.rows, j.scratch, j.scratch_len, &j.detail));
}

static XLOPER12 *shape_inverse(XLOPER12 *x, fn_inverse call)
{
    job j;
    samples in;
    int32_t err;

    job_init(&j);
    err = job_complex(&j, x, &in);
    j.rows = in.count;
    err = err == 0 ? job_buffers(&j, in.count, 0) : err;
    if (err != 0) {
        return job_fail(&j, err);
    }
    return job_complex_done(&j, call(in.items, in.count, j.out, j.rows, j.scratch, j.scratch_len, &j.detail));
}

static XLOPER12 *shape_spiral(XLOPER12 *x, XLOPER12 *a, XLOPER12 *w, double m, fn_spiral call)
{
    job j;
    samples in;
    samples start;
    samples ratio;
    int32_t err;

    job_init(&j);
    err = job_rows(&j, m);
    err = err == 0 ? job_complex(&j, x, &in) : err;
    err = err == 0 ? job_complex(&j, a, &start) : err;
    err = err == 0 ? job_complex(&j, w, &ratio) : err;
    if (err == 0 && (start.count != 1U || ratio.count != 1U)) {
        err = xlerrValue;
    }
    err = err == 0 ? job_buffers(&j, in.count, 0) : err;
    if (err != 0) {
        return job_fail(&j, err);
    }
    return job_complex_done(&j, call(in.items, in.count, start.items[0], ratio.items[0], j.out, j.rows, j.scratch,
                                     j.scratch_len, &j.detail));
}

static XLOPER12 *shape_band(double low, double high, double m, double include_high, fn_band call)
{
    job j;
    double *out;
    int32_t err;

    job_init(&j);
    err = job_rows(&j, m);
    out = err == 0 ? job_take(&j, j.rows, sizeof(double)) : NULL;
    if (err == 0 && out == NULL) {
        err = xlerrValue;
    }
    if (err != 0) {
        return job_fail(&j, err);
    }
    return job_flat_done(&j, call(low, high, include_high != 0.0 ? 1 : 0, out, j.rows, &j.detail), out, 1U);
}

static XLOPER12 *shape_zoom(XLOPER12 *x, double low, double high, double rate, double m, double include_high,
                            fn_zoom call)
{
    job j;
    double *in = NULL;
    size_t count = 0;
    int32_t err;

    job_init(&j);
    err = job_rows(&j, m);
    err = err == 0 ? job_real(&j, x, &in, &count) : err;
    err = err == 0 ? job_buffers(&j, count, 0) : err;
    if (err != 0) {
        return job_fail(&j, err);
    }
    return job_complex_done(&j, call(in, count, low, high, rate, include_high != 0.0 ? 1 : 0, j.out, j.rows,
                                     j.scratch, j.scratch_len, &j.detail));
}

/* Real samples in one column; the band transform of them (`dtft_band_real`). */
static XLOPER12 *shape_real_band(XLOPER12 *x, double start, double step, double m, fn_real_band call)
{
    job j;
    double *in = NULL;
    size_t count = 0;
    int32_t err;

    job_init(&j);
    err = job_rows(&j, m);
    err = err == 0 ? job_real(&j, x, &in, &count) : err;
    err = err == 0 ? job_buffers(&j, count, 0) : err;
    if (err != 0) {
        return job_fail(&j, err);
    }
    return job_complex_done(&j, call(in, count, start, step, j.out, j.rows, j.scratch, j.scratch_len, &j.detail));
}

static XLOPER12 *shape_unc_czt(XLOPER12 *x, XLOPER12 *sd, double start, double step, double m, fn_unc_czt call)
{
    job j;
    samples in;
    samples dev;
    int32_t err;

    job_init(&j);
    err = job_rows(&j, m);
    err = err == 0 ? job_complex(&j, x, &in) : err;
    err = err == 0 ? job_complex(&j, sd, &dev) : err;
    err = err == 0 ? job_buffers(&j, in.count, 1) : err;
    if (err != 0) {
        return job_fail(&j, err);
    }
    return job_unc_done(&j, call(in.items, in.count, dev.items, dev.count, start, step, j.out, j.rows, j.var,
                                 j.rows, j.scratch, j.scratch_len, &j.detail));
}

/* Real samples with a standard deviation for each sample; the band transform with the variance of each output (`dtft_band_real_u`). */
static XLOPER12 *shape_unc_real_band(XLOPER12 *x, XLOPER12 *sd, double start, double step, double m, fn_unc_real_band call)
{
    job j;
    double *in = NULL;
    size_t count = 0;
    double *dev = NULL;
    size_t dev_count = 0;
    int32_t err;

    job_init(&j);
    err = job_rows(&j, m);
    err = err == 0 ? job_real(&j, x, &in, &count) : err;
    err = err == 0 ? job_real(&j, sd, &dev, &dev_count) : err;
    err = err == 0 ? job_buffers(&j, count, 1) : err;
    if (err != 0) {
        return job_fail(&j, err);
    }
    return job_unc_done(&j, call(in, count, dev, dev_count, start, step, j.out, j.rows, j.var, j.rows, j.scratch,
                                 j.scratch_len, &j.detail));
}

static XLOPER12 *shape_unc_frft(XLOPER12 *x, XLOPER12 *sd, double alpha, double m, fn_unc_frft call)
{
    job j;
    samples in;
    samples dev;
    int32_t err;

    job_init(&j);
    err = job_rows(&j, m);
    err = err == 0 ? job_complex(&j, x, &in) : err;
    err = err == 0 ? job_complex(&j, sd, &dev) : err;
    err = err == 0 ? job_buffers(&j, in.count, 1) : err;
    if (err != 0) {
        return job_fail(&j, err);
    }
    return job_unc_done(&j, call(in.items, in.count, dev.items, dev.count, alpha, j.out, j.rows, j.var, j.rows,
                                 j.scratch, j.scratch_len, &j.detail));
}

static XLOPER12 *shape_unc_zoom(XLOPER12 *x, XLOPER12 *sd, double low, double high, double rate, double m,
                                double include_high, fn_unc_zoom call)
{
    job j;
    double *in = NULL;
    double *dev = NULL;
    size_t count = 0;
    size_t dev_count = 0;
    int32_t err;

    job_init(&j);
    err = job_rows(&j, m);
    err = err == 0 ? job_real(&j, x, &in, &count) : err;
    err = err == 0 ? job_real(&j, sd, &dev, &dev_count) : err;
    err = err == 0 ? job_buffers(&j, count, 1) : err;
    if (err != 0) {
        return job_fail(&j, err);
    }
    return job_unc_done(&j, call(in, count, dev, dev_count, low, high, rate, include_high != 0.0 ? 1 : 0, j.out,
                                 j.rows, j.var, j.rows, j.scratch, j.scratch_len, &j.detail));
}

static XLOPER12 *shape_amp(XLOPER12 *value, XLOPER12 *variance, fn_amp call)
{
    job j;
    double *v = NULL;
    double *s = NULL;
    size_t nv = 0;
    size_t ns = 0;
    double pair[2] = {0.0, 0.0};
    rm_czt_complex64 val;
    rm_czt_variance64 var;
    int32_t err;

    job_init(&j);
    j.rows = 1U;
    err = job_real(&j, value, &v, &nv);
    err = err == 0 ? job_real(&j, variance, &s, &ns) : err;
    if (err == 0 && (nv != 2U || ns != 3U)) {
        err = xlerrValue;
    }
    if (err != 0) {
        return job_fail(&j, err);
    }
    val.re = v[0];
    val.im = v[1];
    var.re = s[0];
    var.im = s[1];
    var.cov = s[2];
    return job_flat_done(&j, call(val, var, &pair[0], &pair[1], &j.detail), pair, 2U);
}

/* The exported UDFs: one function for each line of udf_list.h. */
#define XLL_PARAMS_DIRECT XLOPER12 *x, double start, double step, double m
#define XLL_CALL_DIRECT(cfn) shape_direct(x, start, step, m, cfn)
#define XLL_PARAMS_FAST XLL_PARAMS_DIRECT
#define XLL_CALL_FAST(cfn) shape_fast(x, start, step, m, cfn)
#define XLL_PARAMS_LEN double n, double m
#define XLL_CALL_LEN(cfn) shape_len(n, m, cfn)
#define XLL_PARAMS_BATCH XLOPER12 *x, double n, double start, double step, double m
#define XLL_CALL_BATCH(cfn) shape_batch(x, n, start, step, m, cfn)

#define XLL_PARAMS_FRFT XLOPER12 *x, double alpha, double m
#define XLL_CALL_FRFT(cfn) shape_frft(x, alpha, m, cfn)
#define XLL_PARAMS_INVERSE XLOPER12 *x
#define XLL_CALL_INVERSE(cfn) shape_inverse(x, cfn)
#define XLL_PARAMS_SPIRAL XLOPER12 *x, XLOPER12 *a, XLOPER12 *w, double m
#define XLL_CALL_SPIRAL(cfn) shape_spiral(x, a, w, m, cfn)
#define XLL_PARAMS_BAND double low, double high, double m, double include_high
#define XLL_CALL_BAND(cfn) shape_band(low, high, m, include_high, cfn)
#define XLL_PARAMS_ZOOM XLOPER12 *x, double low, double high, double rate, double m, double include_high
#define XLL_CALL_ZOOM(cfn) shape_zoom(x, low, high, rate, m, include_high, cfn)
#define XLL_PARAMS_REAL_BAND XLOPER12 *x, double start, double step, double m
#define XLL_CALL_REAL_BAND(cfn) shape_real_band(x, start, step, m, cfn)
#define XLL_PARAMS_UNC_CZT XLOPER12 *x, XLOPER12 *sd, double start, double step, double m
#define XLL_CALL_UNC_CZT(cfn) shape_unc_czt(x, sd, start, step, m, cfn)
#define XLL_PARAMS_UNC_REAL_BAND XLOPER12 *x, XLOPER12 *sd, double start, double step, double m
#define XLL_CALL_UNC_REAL_BAND(cfn) shape_unc_real_band(x, sd, start, step, m, cfn)
#define XLL_PARAMS_UNC_FRFT XLOPER12 *x, XLOPER12 *sd, double alpha, double m
#define XLL_CALL_UNC_FRFT(cfn) shape_unc_frft(x, sd, alpha, m, cfn)
#define XLL_PARAMS_UNC_ZOOM \
    XLOPER12 *x, XLOPER12 *sd, double low, double high, double rate, double m, double include_high
#define XLL_CALL_UNC_ZOOM(cfn) shape_unc_zoom(x, sd, low, high, rate, m, include_high, cfn)
#define XLL_PARAMS_AMP XLOPER12 *value, XLOPER12 *variance
#define XLL_CALL_AMP(cfn) shape_amp(value, variance, cfn)

#define UDF(name, cfn, id, shape, types, args, help, arg_help) \
    XLL_EXPORT XLOPER12 *xll_##name(XLL_PARAMS_##shape);       \
    XLL_EXPORT XLOPER12 *xll_##name(XLL_PARAMS_##shape) { return XLL_CALL_##shape(cfn); }
#include "udf_list.h"
#undef UDF

/* Registration. */
static void set_string_operand(XLOPER12 *operand, XCHAR *buffer, const char *text)
{
    set_text(buffer, text, strlen(text));
    operand->val.str = buffer;
    operand->xltype = xltypeStr;
}

static void set_number_operand(XLOPER12 *operand, double value)
{
    operand->val.num = value;
    operand->xltype = xltypeNum;
}

typedef struct row {
    const char *procedure;
    const char *types;
    const char *name;
    const char *args;
    const char *help;
    const char *arg_help;
} row;

static const row g_rows[] = {
#define UDF(name, cfn, id, shape, types, args, help, arg_help) {"xll_" #name, types, id, args, help, arg_help},
#include "udf_list.h"
#undef UDF
};

#define ROW_COUNT (sizeof g_rows / sizeof g_rows[0])

static int register_row(const XLOPER12 *dll, const row *entry)
{
    enum { fixed = 10 };
    XLOPER12 operands[MAX_REGISTER_ARGS];
    XLOPER12 *pointers[MAX_REGISTER_ARGS];
    XCHAR buffers[MAX_REGISTER_ARGS][MAX_TEXT + 1U];
    XLOPER12 result;
    const char *texts[fixed] = {NULL, entry->procedure, entry->types, entry->name, entry->args, NULL,
                                "ricemath czt", NULL, NULL, entry->help};
    size_t count = fixed;
    size_t i;
    const char *cursor = entry->arg_help;

    memset(operands, 0, sizeof operands);
    memset(&result, 0, sizeof result);
    for (i = 0; i < fixed; i++) {
        if (i == 0U) {
            operands[i] = *dll;
        } else if (i == 5U) {
            set_number_operand(&operands[i], 1.0);
        } else if (texts[i] == NULL) {
            operands[i].xltype = xltypeMissing;
        } else {
            set_string_operand(&operands[i], buffers[i], texts[i]);
        }
    }
    while (*cursor != '\0' && count < MAX_REGISTER_ARGS) {
        size_t length = 0;
        while (cursor[length] != '\0' && cursor[length] != '|') {
            length++;
        }
        set_text(buffers[count], cursor, length);
        operands[count].val.str = buffers[count];
        operands[count].xltype = xltypeStr;
        count++;
        cursor += length;
        if (*cursor == '|') {
            cursor++;
        }
    }
    for (i = 0; i < count; i++) {
        pointers[i] = &operands[i];
    }
    if (excel12v(xlfRegister, &result, (int)count, pointers) != xlretSuccess) {
        return 0;
    }
    return 1;
}

XLL_EXPORT int xlAutoOpen(void);
XLL_EXPORT int xlAutoOpen(void)
{
    XLOPER12 dll;
    XLOPER12 *free_opers[1];
    size_t i;
    int ok = 1;

    memset(&dll, 0, sizeof dll);
    if (excel12v(xlGetName, &dll, 0, NULL) != xlretSuccess) {
        return 0;
    }
    for (i = 0; i < ROW_COUNT; i++) {
        ok = register_row(&dll, &g_rows[i]) && ok;
    }
    free_opers[0] = &dll;
    (void)excel12v(xlFree, NULL, 1, free_opers);
    return ok ? 1 : 0;
}

XLL_EXPORT int xlAutoClose(void);
XLL_EXPORT int xlAutoClose(void)
{
    return 1;
}

XLL_EXPORT XLOPER12 *xlAddInManagerInfo12(XLOPER12 *action);
XLL_EXPORT XLOPER12 *xlAddInManagerInfo12(XLOPER12 *action)
{
    const char name[] = "ricemath czt";
    const uint32_t type = action->xltype & xltypeMask;
    const int wanted = (type == xltypeNum && action->val.num == 1.0) || (type == xltypeInt && action->val.w == 1);

    if (!wanted) {
        return fail(xlerrValue);
    }
    set_text(g_text, name, strlen(name));
    memset(&g_result, 0, sizeof g_result);
    g_result.val.str = g_text;
    g_result.xltype = xltypeStr;
    return &g_result;
}
