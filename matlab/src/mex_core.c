/* The MEX gateway of ricemath.czt: one entry, dispatch by name over the generated table.
 * Copyright (c) 2026 Kevin J. Rice (MIT License) */
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_czt_mex_table.h"

#define RM_MAX_IN 16
#define RM_MAX_OUT 8
#define RM_NAME_LEN 64

static const rm_entry *find_entry(const char *name, int single)
{
    const size_t count = sizeof rm_table / sizeof rm_table[0];
    for (size_t i = 0; i < count; i++) {
        if (rm_table[i].single == single && strcmp(rm_table[i].name, name) == 0) {
            return &rm_table[i];
        }
    }
    return NULL;
}

#define RM_MAX_ITEMS 67108864U

static const rm_sentry *find_sentry(const char *name, int single)
{
    const size_t count = sizeof rm_stable / sizeof rm_stable[0];
    for (size_t i = 0; i < count; i++) {
        if (rm_stable[i].single == single && strcmp(rm_stable[i].name, name) == 0) {
            return &rm_stable[i];
        }
    }
    return NULL;
}

static void get_text(const mxArray *arg, char *buffer, size_t size)
{
    if (!mxIsChar(arg) || mxGetString(arg, buffer, (mwSize)size) != 0) {
        mexErrMsgIdAndTxt("ricemath:czt:invalid_input", "a command or function name is not valid text");
    }
}

static void list_functions(mxArray *plhs[])
{
    const size_t count = sizeof rm_table / sizeof rm_table[0];
    const size_t scount = sizeof rm_stable / sizeof rm_stable[0];
    size_t seen = 0;
    for (size_t i = 0; i < count; i++) {
        seen += rm_table[i].single == 0 ? 1U : 0U;
    }
    for (size_t i = 0; i < scount; i++) {
        seen += rm_stable[i].single == 0 ? 1U : 0U;
    }
    mxArray *cells = mxCreateCellMatrix(1, (mwSize)seen);
    size_t next = 0;
    for (size_t i = 0; i < count; i++) {
        if (rm_table[i].single == 0) {
            mxSetCell(cells, (mwIndex)next, mxCreateString(rm_table[i].name));
            next++;
        }
    }
    for (size_t i = 0; i < scount; i++) {
        if (rm_stable[i].single == 0) {
            mxSetCell(cells, (mwIndex)next, mxCreateString(rm_stable[i].name));
            next++;
        }
    }
    plhs[0] = cells;
}

/* Check the arguments; return the element count and set the shape from the first array. */
static size_t check_shape(const rm_entry *entry, const mxArray *prhs[], const mxArray **shape_of)
{
    size_t count = 1;
    *shape_of = NULL;
    for (int i = 0; i < entry->n_in; i++) {
        const mxArray *arg = prhs[i + 3];
        if (!mxIsDouble(arg) || mxIsComplex(arg)) {
            mexErrMsgIdAndTxt("ricemath:czt:invalid_input", "argument %d is not a real double array", i + 1);
        }
        const size_t n = mxGetNumberOfElements(arg);
        if (n != 1) {
            if (*shape_of != NULL && n != count) {
                mexErrMsgIdAndTxt("ricemath:czt:length", "argument %d has a size that does not match", i + 1);
            }
            *shape_of = arg;
            count = n;
        }
    }
    return count;
}

static void raise_status(int status, const rm_czt_detail *detail)
{
    char id[RM_NAME_LEN];
    const int kind = (status >= 0 && status <= RM_CZT_STATUS_INTERNAL) ? status : RM_CZT_STATUS_INTERNAL;
    (void)snprintf(id, sizeof id, "ricemath:czt:%s", rm_kind_names[kind]);
    mexErrMsgIdAndTxt(id, "%s: %s", detail->name, detail->reason);
}

static mxArray *make_output(const rm_entry *entry, const mxArray *shape_of, size_t count)
{
    const mxClassID cls = entry->single != 0 ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    if (shape_of == NULL) {
        return mxCreateNumericMatrix(1, 1, cls, mxREAL);
    }
    (void)count;
    return mxCreateNumericArray(mxGetNumberOfDimensions(shape_of), mxGetDimensions(shape_of), cls, mxREAL);
}

static void store(const mxArray *out, int single, size_t index, double value)
{
    if (single != 0) {
        ((float *)mxGetData(out))[index] = (float)value;
    } else {
        ((double *)mxGetData(out))[index] = value;
    }
}

static void run_call(const rm_entry *entry, int nlhs, mxArray *plhs[], const mxArray *prhs[])
{
    const mxArray *shape_of = NULL;
    const size_t count = check_shape(entry, prhs, &shape_of);
    mxArray *outs[RM_MAX_OUT];
    for (int j = 0; j < entry->n_out; j++) {
        outs[j] = make_output(entry, shape_of, count);
    }
    for (size_t e = 0; e < count; e++) {
        double in[RM_MAX_IN];
        double out[RM_MAX_OUT];
        rm_czt_detail detail;
        (void)memset(&detail, 0, sizeof detail);
        for (int i = 0; i < entry->n_in; i++) {
            const mxArray *arg = prhs[i + 3];
            in[i] = mxGetPr(arg)[mxGetNumberOfElements(arg) == 1 ? 0 : e];
        }
        const int status = entry->call(in, out, &detail);
        if (status != RM_CZT_STATUS_OK) {
            raise_status(status, &detail);
        }
        for (int j = 0; j < entry->n_out; j++) {
            store(outs[j], entry->single, e, out[j]);
        }
    }
    const int wanted = nlhs > 1 ? nlhs : 1;
    for (int j = 0; j < wanted && j < entry->n_out; j++) {
        plhs[j] = outs[j];
    }
}

static void put(void *buffer, int single, size_t index, double value)
{
    if (single != 0) {
        ((float *)buffer)[index] = (float)value;
    } else {
        ((double *)buffer)[index] = value;
    }
}

static double get(const void *buffer, int single, size_t index)
{
    return single != 0 ? (double)((const float *)buffer)[index] : ((const double *)buffer)[index];
}

/* Copy a vector argument into a buffer of the C item type; a real slice must not be complex. */
static void *load_slice(const mxArray *arg, char kind, int single, int position, size_t *len)
{
    const size_t rows = mxGetM(arg);
    const size_t cols = mxGetN(arg);
    if (!mxIsDouble(arg) || mxGetNumberOfDimensions(arg) != 2 || (rows > 1 && cols > 1)) {
        mexErrMsgIdAndTxt("ricemath:czt:invalid_input", "argument %d is not a vector", position);
    }
    if (kind == 'r' && mxIsComplex(arg)) {
        mexErrMsgIdAndTxt("ricemath:czt:invalid_input", "argument %d must be real", position);
    }
    *len = mxGetNumberOfElements(arg);
    if (*len == 0) {
        return NULL;
    }
    const size_t width = kind == 'c' ? 2U : 1U;
    void *buffer = mxCalloc(*len * width, single != 0 ? sizeof(float) : sizeof(double));
    const double *re = mxGetPr(arg);
    const double *im = mxIsComplex(arg) ? mxGetPi(arg) : NULL;
    for (size_t e = 0; e < *len; e++) {
        put(buffer, single, e * width, re[e]);
        if (width == 2U) {
            put(buffer, single, e * width + 1U, im != NULL ? im[e] : 0.0);
        }
    }
    return buffer;
}

static void *new_buffer(size_t count, size_t width, int single)
{
    return count == 0 ? NULL : mxCalloc(count * width, single != 0 ? sizeof(float) : sizeof(double));
}

static mxArray *make_result(char kind, const void *buffer, size_t m, int single)
{
    const mxClassID cls = single != 0 ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    const size_t cols = kind == 'V' ? 3U : 1U;
    mxArray *result = mxCreateNumericMatrix((mwSize)m, (mwSize)cols, cls, kind == 'C' ? mxCOMPLEX : mxREAL);
    for (size_t e = 0; e < m; e++) {
        if (kind == 'C') {
            put(mxGetData(result), single, e, get(buffer, single, 2U * e));
            put(mxGetImagData(result), single, e, get(buffer, single, 2U * e + 1U));
        } else {
            for (size_t j = 0; j < cols; j++) {
                put(mxGetData(result), single, j * m + e, get(buffer, single, cols * e + j));
            }
        }
    }
    return result;
}

static void run_slice_call(const rm_sentry *entry, int nlhs, mxArray *plhs[], const mxArray *prhs[])
{
    rm_czt_detail detail;
    rm_call call;
    (void)memset(&detail, 0, sizeof detail);
    (void)memset(&call, 0, sizeof call);
    call.detail = &detail;
    size_t scalars = 0;
    size_t slices = 0;
    for (int i = 0; i < entry->n_args; i++) {
        const mxArray *arg = prhs[i + 3];
        if (entry->kinds[i] == 's') {
            if (!mxIsDouble(arg) || mxIsComplex(arg) || mxGetNumberOfElements(arg) != 1) {
                mexErrMsgIdAndTxt("ricemath:czt:invalid_input", "argument %d is not a real number", i + 1);
            }
            call.sc[scalars] = mxGetPr(arg)[0];
            scalars++;
        } else {
            call.in[slices] = load_slice(arg, entry->kinds[i], entry->single, i + 1, &call.in_len[slices]);
            slices++;
        }
    }
    call.out_len = rm_size(call.sc[entry->out_len_at]);
    if (call.out_len > RM_MAX_ITEMS) {
        mexErrMsgIdAndTxt("ricemath:czt:invalid_input", "out_len is not a count that fits");
    }
    const size_t outs = strlen(entry->outs);
    for (size_t j = 0; j < outs; j++) {
        const char kind = entry->outs[j];
        unsigned int cls = 3U;
        if (kind == 'R') {
            cls = 1U;
        } else if (kind == 'C') {
            cls = 2U;
        }
        call.out[j] = new_buffer(call.out_len, cls, entry->single);
    }
    if (entry->scratch != 0) {
        size_t need = 0;
        if (rm_czt_czt_scratch_len(call.in_len[0], call.out_len, &need, NULL) != RM_CZT_STATUS_OK) {
            need = 0;
        }
        call.scratch_len = call.in_len[0] + call.out_len + need;
        call.scratch = new_buffer(call.scratch_len, 2U, entry->single);
    }
    const int status = entry->call(&call);
    if (status != RM_CZT_STATUS_OK) {
        raise_status(status, &detail);
    }
    const size_t wanted = (size_t)(nlhs > 1 ? nlhs : 1);
    for (size_t j = 0; j < wanted && j < outs; j++) {
        plhs[j] = make_result(entry->outs[j], call.out[j], call.out_len, entry->single);
    }
}

static void status_message(mxArray *plhs[], const mxArray *arg)
{
    if (!mxIsDouble(arg) || mxIsComplex(arg) || mxGetNumberOfElements(arg) != 1) {
        mexErrMsgIdAndTxt("ricemath:czt:invalid_input", "the status is not a real number");
    }
    const double value = mxGetPr(arg)[0];
    const int32_t status = (value >= -2147483648.0 && value <= 2147483647.0) ? (int32_t)value : -1;
    const size_t size = rm_czt_status_message(status, NULL, 0);
    char *text = (char *)mxCalloc(size + 1U, 1U);
    (void)rm_czt_status_message(status, text, size + 1U);
    plhs[0] = mxCreateString(text);
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char command[RM_NAME_LEN];
    if (nrhs < 1) {
        mexErrMsgIdAndTxt("ricemath:czt:invalid_input", "a command is needed");
    }
    get_text(prhs[0], command, sizeof command);
    if (strcmp(command, "version") == 0) {
        plhs[0] = mxCreateString(RM_MEX_VERSION);
    } else if (strcmp(command, "functions") == 0) {
        list_functions(plhs);
    } else if (strcmp(command, "status_message") == 0 && nrhs == 2) {
        status_message(plhs, prhs[1]);
    } else if (strcmp(command, "call") == 0 && nrhs >= 3) {
        char name[RM_NAME_LEN];
        get_text(prhs[1], name, sizeof name);
        const int single = mxIsLogical(prhs[2]) && mxIsLogicalScalarTrue(prhs[2]) ? 1 : 0;
        const rm_sentry *slice_entry = find_sentry(name, single);
        const rm_entry *entry = find_entry(name, single);
        if (slice_entry != NULL) {
            if (nrhs != slice_entry->n_args + 3) {
                mexErrMsgIdAndTxt("ricemath:czt:invalid_input", "%s needs %d arguments", name, slice_entry->n_args);
            }
            run_slice_call(slice_entry, nlhs, plhs, prhs);
            return;
        }
        if (entry == NULL) {
            mexErrMsgIdAndTxt("ricemath:czt:invalid_input", "unknown function %s", name);
        }
        if (nrhs != entry->n_in + 3) {
            mexErrMsgIdAndTxt("ricemath:czt:invalid_input", "%s needs %d arguments", name, entry->n_in);
        }
        run_call(entry, nlhs, plhs, prhs);
    } else {
        mexErrMsgIdAndTxt("ricemath:czt:invalid_input", "unknown command %s", command);
    }
}
