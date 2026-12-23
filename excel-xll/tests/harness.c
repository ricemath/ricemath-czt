/* Console harness of the XLL: plays the part of Excel (exports MdCallBack12), loads the XLL, checks the
 * registration and calls each UDF. Usage: harness <xll path> [more arguments are ignored]. */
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
    "rm_czt_czt_u", "rm_czt_frft_u", "rm_czt_dtft_band_u", "rm_czt_zoom_fft_u", "rm_czt_amplitude_phase_u"};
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
    info = GetProcAddress(xll, "xlAddInManagerInfo12");
    check(info != NULL && GetProcAddress(xll, "xlAutoClose") != NULL, "xlAddInManagerInfo12 and xlAutoClose are exported");
    (void)printf("harness: %u rows registered, %d failures\n", (unsigned)g_register_count, g_failures);
    return g_failures == 0 ? 0 : 1;
}
