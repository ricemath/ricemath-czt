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
        memcpy(&callback, &address, sizeof callback);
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

/* The length of the text before its end, at most `limit`. */
static size_t text_length(const char *source, size_t limit)
{
    size_t i = 0;
    while (i < limit && source[i] != '\0') {
        i++;
    }
    return i;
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

/* The samples of a range, row by row, as complex numbers. `owned` is set when Excel must free `tmp`. */
typedef struct samples {
    rm_czt_complex64 *items;
    size_t count;
} samples;

static int read_samples(XLOPER12 *arg, samples *out)
{
    XLOPER12 tmp;
    XLOPER12 kind;
    XLOPER12 *opers[2];
    XLOPER12 *source = arg;
    const XLOPER12 *cells;
    size_t cell_count;
    size_t i;
    int coerced = 0;
    int ok = 0;

    out->items = NULL;
    out->count = 0;
    if ((arg->xltype & xltypeMask) == xltypeRef || (arg->xltype & xltypeMask) == xltypeSRef) {
        kind.val.w = xltypeMulti;
        kind.xltype = xltypeInt;
        opers[0] = arg;
        opers[1] = &kind;
        if (excel12v(xlCoerce, &tmp, 2, opers) != xlretSuccess) {
            return 0;
        }
        coerced = 1;
        source = &tmp;
    }
    if ((source->xltype & xltypeMask) == xltypeMulti && source->val.array.rows > 0 && source->val.array.columns > 0) {
        cell_count = (size_t)source->val.array.rows * (size_t)source->val.array.columns;
        cells = source->val.array.lparray;
        if (cell_count % 2U == 0U && cell_count / 2U <= MAX_SHEET_ROWS) {
            out->items = malloc((cell_count / 2U) * sizeof(rm_czt_complex64));
            ok = out->items != NULL;
            for (i = 0; ok && i < cell_count; i++) {
                ok = (cells[i].xltype & xltypeMask) == xltypeNum;
                if (ok) {
                    double *slot = (i % 2U == 0U) ? &out->items[i / 2U].re : &out->items[i / 2U].im;
                    *slot = cells[i].val.num;
                }
            }
            out->count = ok ? cell_count / 2U : 0U;
            if (!ok) {
                free(out->items);
                out->items = NULL;
            }
        }
    }
    if (coerced) {
        XLOPER12 *free_opers[1];
        free_opers[0] = &tmp;
        (void)excel12v(xlFree, NULL, 1, free_opers);
    }
    return ok;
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

/* Shared by the shapes: run `call` with an output block and a scratch block. */
typedef struct job {
    samples input;
    size_t rows;
    size_t scratch_len;
} job;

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
    if (status != RM_CZT_STATUS_OK || scratch_len > MAX_SHEET_ROWS * 64U) {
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

/* The exported UDFs: one function for each line of udf_list.h. */
#define XLL_PARAMS_DIRECT XLOPER12 *x, double start, double step, double m
#define XLL_CALL_DIRECT(cfn) shape_direct(x, start, step, m, cfn)
#define XLL_PARAMS_FAST XLL_PARAMS_DIRECT
#define XLL_CALL_FAST(cfn) shape_fast(x, start, step, m, cfn)
#define XLL_PARAMS_LEN double n, double m
#define XLL_CALL_LEN(cfn) shape_len(n, m, cfn)
#define XLL_PARAMS_BATCH XLOPER12 *x, double n, double start, double step, double m
#define XLL_CALL_BATCH(cfn) shape_batch(x, n, start, step, m, cfn)

#define UDF(name, cfn, id, shape, types, args, help, arg_help) \
    XLL_EXPORT XLOPER12 *xll_##name(XLL_PARAMS_##shape);       \
    XLL_EXPORT XLOPER12 *xll_##name(XLL_PARAMS_##shape) { return XLL_CALL_##shape(cfn); }
#include "udf_list.h"
#undef UDF

/* Registration. */
static void set_string_operand(XLOPER12 *operand, XCHAR *buffer, const char *text)
{
    set_text(buffer, text, text_length(text, MAX_TEXT));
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

static int register_row(XLOPER12 *dll, const row *entry)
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
    set_text(g_text, name, text_length(name, MAX_TEXT));
    memset(&g_result, 0, sizeof g_result);
    g_result.val.str = g_text;
    g_result.xltype = xltypeStr;
    return &g_result;
}
