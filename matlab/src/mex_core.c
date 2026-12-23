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

static void get_text(const mxArray *arg, char *buffer, size_t size)
{
    if (!mxIsChar(arg) || mxGetString(arg, buffer, (mwSize)size) != 0) {
        mexErrMsgIdAndTxt("ricemath:czt:invalid_input", "a command or function name is not valid text");
    }
}

static void list_functions(mxArray *plhs[])
{
    const size_t count = sizeof rm_table / sizeof rm_table[0];
    size_t seen = 0;
    for (size_t i = 0; i < count; i++) {
        seen += rm_table[i].single == 0 ? 1U : 0U;
    }
    mxArray *cells = mxCreateCellMatrix(1, (mwSize)seen);
    size_t next = 0;
    for (size_t i = 0; i < count; i++) {
        if (rm_table[i].single == 0) {
            mxSetCell(cells, (mwIndex)next, mxCreateString(rm_table[i].name));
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
    } else if (strcmp(command, "call") == 0 && nrhs >= 3) {
        char name[RM_NAME_LEN];
        get_text(prhs[1], name, sizeof name);
        const int single = mxIsLogical(prhs[2]) && mxIsLogicalScalarTrue(prhs[2]) ? 1 : 0;
        const rm_entry *entry = find_entry(name, single);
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
