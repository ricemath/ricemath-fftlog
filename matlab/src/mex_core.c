/* MEX gateway of ricemath.fftlog over the C library (one translation unit).
 *
 * Commands: mex('version'), mex('functions'), mex('call', name, arg1, ...).
 * The table of functions comes from tools/matlab/gen_mex.py.
 * Copyright (c) 2026 Kevin J. Rice
 */
#include <math.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_fftlog_mex_table.h"

#define RM_MAX_SLOTS 8U
#define RM_MAX_NAME 64U
#define RM_MAX_ARGS 8U
#define RM_MAX_INTEGER 9007199254740992.0

static const char *const status_names[] = {"ok", "invalid", "length", "overflow", "null", "internal"};

/* Throw ricemath:fftlog:<kind> with a text; mexErrMsgIdAndTxt does not return. */
static void fail(const char *kind, const char *text)
{
    char id[RM_MAX_NAME];
    (void)snprintf(id, sizeof id, "ricemath:fftlog:%s", kind);
    mexErrMsgIdAndTxt(id, "%s", text);
}

static const rm_mex_entry *find_entry(const char *name)
{
    for (size_t k = 0; k < RM_MEX_COUNT; k++) {
        if (strcmp(rm_mex_table[k].name, name) == 0) {
            return &rm_mex_table[k];
        }
    }
    return NULL;
}

static double read_part(const mxArray *array, size_t index, bool imaginary)
{
    const void *data = imaginary ? mxGetImagData(array) : mxGetData(array);
    if (data == NULL) {
        return 0.0;
    }
    if (mxGetClassID(array) == mxSINGLE_CLASS) {
        const float *single_data = data;
        return (double)single_data[index];
    }
    const double *double_data = data;
    return double_data[index];
}

static void write_part(mxArray *array, size_t index, bool imaginary, double value)
{
    void *data = imaginary ? mxGetImagData(array) : mxGetData(array);
    if (mxGetClassID(array) == mxSINGLE_CLASS) {
        float *single_data = data;
        single_data[index] = (float)value;
    } else {
        double *double_data = data;
        double_data[index] = value;
    }
}

static void check_argument(const mxArray *array, char kind)
{
    if (!(mxIsDouble(array) || mxIsSingle(array)) || mxIsSparse(array)) {
        fail("invalid", "arguments must be full double or single arrays");
    }
    if (kind != 'z' && mxIsComplex(array)) {
        fail("invalid", "a real argument must not be complex");
    }
}

static void check_integer(char kind, double value)
{
    if (kind != 'n' && kind != 'i') {
        return;
    }
    const double low = kind == 'n' ? 0.0 : -2147483648.0;
    const double high = kind == 'n' ? RM_MAX_INTEGER : 2147483647.0;
    if (!(value >= low && value <= high) || value != floor(value)) {
        fail("invalid", "an integer argument is out of range or not an integer");
    }
}

static bool same_shape(const mxArray *first, const mxArray *second)
{
    const mwSize ndims = mxGetNumberOfDimensions(first);
    if (ndims != mxGetNumberOfDimensions(second)) {
        return false;
    }
    const mwSize *dims_first = mxGetDimensions(first);
    const mwSize *dims_second = mxGetDimensions(second);
    for (mwSize d = 0; d < ndims; d++) {
        if (dims_first[d] != dims_second[d]) {
            return false;
        }
    }
    return true;
}

/* Count of elements and the argument that gives the shape (NULL: all scalar). */
static size_t broadcast_shape(const mxArray *const *args, size_t nargs, const mxArray **shape)
{
    size_t count = 1;
    *shape = NULL;
    for (size_t k = 0; k < nargs; k++) {
        const size_t size = mxGetNumberOfElements(args[k]);
        if (size == 1) {
            continue;
        }
        if (*shape == NULL) {
            *shape = args[k];
            count = size;
        } else if (size != count || !same_shape(args[k], *shape)) {
            fail("length", "the array arguments have different sizes");
        }
    }
    return count;
}

static void pack_inputs(const rm_mex_entry *entry, const mxArray *const *args, size_t i, double *in)
{
    size_t slot = 0;
    for (size_t k = 0; entry->in_kinds[k] != '\0'; k++) {
        const size_t index = mxGetNumberOfElements(args[k]) == 1 ? 0 : i;
        in[slot] = read_part(args[k], index, false);
        check_integer(entry->in_kinds[k], in[slot]);
        slot++;
        if (entry->in_kinds[k] == 'z') {
            in[slot] = read_part(args[k], index, true);
            slot++;
        }
    }
}

static void raise_status(int32_t status, const rm_fftlog_detail *detail)
{
    char text[sizeof detail->argument + sizeof detail->reason + 4U];
    const bool known = status > 0 && (size_t)status < sizeof status_names / sizeof status_names[0];
    (void)snprintf(text, sizeof text, "%s: %s", (const char *)detail->argument, (const char *)detail->reason);
    fail(known ? status_names[status] : "internal", text);
}

static mxArray *create_result(const mxArray *shape, size_t count, bool single, char out_kind)
{
    const mwSize scalar_dims[2] = {1, 1};
    const mwSize *dims = shape == NULL ? scalar_dims : mxGetDimensions(shape);
    const mwSize ndims = shape == NULL ? 2 : mxGetNumberOfDimensions(shape);
    const bool float_kind = out_kind == 'r' || out_kind == 'z';
    const mxClassID class_id = single && float_kind ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    const mxComplexity complexity = out_kind == 'z' ? mxCOMPLEX : mxREAL;
    mxArray *result = mxCreateNumericArray(ndims, dims, class_id, complexity);
    if (result == NULL || mxGetNumberOfElements(result) != count) {
        fail("internal", "cannot allocate the result");
    }
    return result;
}

static mxArray *run_call(const rm_mex_entry *entry, const mxArray *const *args, size_t nargs)
{
    const size_t expected = strlen(entry->in_kinds);
    if (nargs != expected) {
        fail("invalid", "wrong number of arguments");
    }
    bool single = false;
    for (size_t k = 0; k < nargs; k++) {
        check_argument(args[k], entry->in_kinds[k]);
        single = single || mxIsSingle(args[k]);
    }
    const mxArray *shape = NULL;
    const size_t count = broadcast_shape(args, nargs, &shape);
    mxArray *result = create_result(shape, count, single, entry->out_kind);
    const rm_mex_fn function = single ? entry->f32 : entry->f64;
    for (size_t i = 0; i < count; i++) {
        double in[RM_MAX_SLOTS] = {0.0};
        double out[2] = {0.0, 0.0};
        rm_fftlog_detail detail;
        (void)memset(&detail, 0, sizeof detail);
        pack_inputs(entry, args, i, in);
        const int32_t status = function(in, out, &detail);
        if (status != RM_FFTLOG_OK) {
            raise_status(status, &detail);
        }
        write_part(result, i, false, out[0]);
        if (entry->out_kind == 'z') {
            write_part(result, i, true, out[1]);
        }
    }
    return result;
}

static mxArray *function_names(void)
{
    mxArray *names = mxCreateCellMatrix(RM_MEX_COUNT, 1);
    for (mwIndex k = 0; (size_t)k < RM_MEX_COUNT; k++) {
        mxSetCell(names, k, mxCreateString(rm_mex_table[(size_t)k].name));
    }
    return names;
}

static void read_name(const mxArray *array, char *name)
{
    if (!mxIsChar(array) || mxGetString(array, name, RM_MAX_NAME) != 0) {
        fail("invalid", "the command and function names must be short text");
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char command[RM_MAX_NAME];
    if (nlhs > 1 || nrhs < 1) {
        fail("invalid", "usage: mex(command, ...) with at most one output");
    }
    read_name(prhs[0], command);
    if (strcmp(command, "version") == 0) {
        plhs[0] = mxCreateString(RM_MEX_VERSION);
    } else if (strcmp(command, "functions") == 0) {
        plhs[0] = function_names();
    } else if (strcmp(command, "call") == 0 && nrhs >= 2 && (size_t)nrhs <= RM_MAX_ARGS + 2U) {
        char name[RM_MAX_NAME];
        read_name(prhs[1], name);
        const rm_mex_entry *entry = find_entry(name);
        if (entry == NULL) {
            fail("invalid", "unknown function name");
        } else {
            plhs[0] = run_call(entry, &prhs[2], (size_t)nrhs - 2U);
        }
    } else {
        fail("invalid", "unknown command or wrong argument count");
    }
}
