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
#define RM_MAX_ELEMENTS 268435456.0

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

static const rm_mex_slice_entry *find_slice(const char *name)
{
    for (size_t k = 0; k < RM_MEX_SLICE_COUNT; k++) {
        if (strcmp(rm_mex_slice_table[k].name, name) == 0) {
            return &rm_mex_slice_table[k];
        }
    }
    return NULL;
}

static size_t element_size(bool single)
{
    return single ? sizeof(float) : sizeof(double);
}

/* Buffer of count numbers; NULL for a zero count (a null slice of length zero). */
static void *alloc_buffer(size_t count, bool single)
{
    if (count == 0U) {
        return NULL;
    }
    if ((double)count > RM_MAX_ELEMENTS) {
        fail("length", "the buffer is too long");
    }
    return mxCalloc(count, element_size(single));
}

static void store_value(void *buffer, size_t index, bool single, double value)
{
    if (single) {
        float *items = buffer;
        items[index] = (float)value;
    } else {
        double *items = buffer;
        items[index] = value;
    }
}

static double load_value(const void *buffer, size_t index, bool single)
{
    if (single) {
        const float *items = buffer;
        return (double)items[index];
    }
    const double *items = buffer;
    return items[index];
}

static void *load_slice(const mxArray *array, bool single, bool complex_kind, size_t *length)
{
    const size_t count = mxGetNumberOfElements(array);
    const size_t parts = complex_kind ? 2U : 1U;
    void *buffer = alloc_buffer(count * parts, single);
    for (size_t i = 0; i < count; i++) {
        for (size_t part = 0; part < parts; part++) {
            store_value(buffer, (i * parts) + part, single, read_part(array, i, part == 1U));
        }
    }
    *length = count;
    return buffer;
}

static mxArray *buffer_result(const void *buffer, size_t count, bool single, bool complex_kind)
{
    const mxClassID class_id = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    mxArray *result = mxCreateNumericMatrix((mwSize)count, 1, class_id, complex_kind ? mxCOMPLEX : mxREAL);
    if (result == NULL) {
        fail("internal", "cannot allocate the result");
    }
    const size_t parts = complex_kind ? 2U : 1U;
    for (size_t i = 0; i < count; i++) {
        write_part(result, i, false, load_value(buffer, i * parts, single));
        if (complex_kind) {
            write_part(result, i, true, load_value(buffer, (i * parts) + 1U, single));
        }
    }
    return result;
}

static size_t scratch_count(int rule, size_t n)
{
    size_t count = 0;
    size_t other = 0;
    rm_fftlog_detail detail;
    (void)memset(&detail, 0, sizeof detail);
    int32_t status = RM_FFTLOG_OK;
    if (rule == 1) {
        status = rm_fftlog_fht_scratch_len(n, &count, &detail);
    } else if (rule == 2) {
        status = rm_fftlog_fht_u_scratch_len(n, &count, &detail);
    } else {
        status = rm_fftlog_mellin_scratch_len(n, &count, &detail);
    }
    if (status == RM_FFTLOG_OK && rule == 4) {
        status = rm_fftlog_fht_u_scratch_len(n, &other, &detail);
        count = other > count ? other : count;
    }
    if (status != RM_FFTLOG_OK) {
        raise_status(status, &detail);
    }
    return count;
}

static size_t scalar_count(double value)
{
    if (!(value >= 0.0 && value <= RM_MAX_ELEMENTS)) {
        fail("length", "the buffer length is out of range");
    }
    return (size_t)value;
}

/* Read the arguments of a slice call into the context. */
static void read_slice_args(const rm_mex_slice_entry *entry, const mxArray *const *args, bool single, rm_mex_ctx *ctx)
{
    size_t scalars = 0;
    bool have_a = false;
    for (size_t k = 0; entry->in_kinds[k] != '\0'; k++) {
        const char kind = entry->in_kinds[k];
        if (kind == 'f') {
            if (!mxIsClass(args[k], "function_handle")) {
                fail("invalid", "the first argument must be a function handle");
            }
        } else if (kind == 'v' || kind == 'w') {
            check_argument(args[k], kind == 'w' ? 'z' : 'r');
            if (have_a) {
                ctx->s = load_slice(args[k], single, false, &ctx->s_len);
            } else {
                ctx->a = load_slice(args[k], single, kind == 'w', &ctx->a_len);
                have_a = true;
            }
        } else {
            check_argument(args[k], 'r');
            if (mxGetNumberOfElements(args[k]) != 1U) {
                fail("length", "a scalar argument must have one element");
            }
            ctx->sc[scalars] = read_part(args[k], 0, false);
            check_integer(kind, ctx->sc[scalars]);
            scalars++;
        }
    }
}

static void size_buffers(const rm_mex_slice_entry *entry, bool single, rm_mex_ctx *ctx)
{
    if (entry->rule == 'a') {
        ctx->out_len = ctx->a_len;
    } else if (entry->rule == 'h') {
        ctx->out_len = (scalar_count(ctx->sc[entry->index]) / 2U) + 1U;
    } else if (entry->rule == 'k') {
        ctx->out_len = 2U;
    } else {
        ctx->out_len = scalar_count(ctx->sc[entry->index]);
    }
    const size_t out_parts = entry->out_kind == 'z' ? 2U : 1U;
    ctx->out = alloc_buffer(ctx->out_len * out_parts, single);
    if (entry->out2_kind != '-') {
        ctx->out2_len = ctx->a_len * entry->out2_mult;
        ctx->out2 = alloc_buffer(ctx->out2_len, single);
    }
    if (entry->scratch == 5) {
        ctx->work_len = ctx->out_len;
        ctx->work = alloc_buffer(ctx->work_len * 2U, single);
    } else if (entry->scratch != 0) {
        ctx->scr_len = scratch_count(entry->scratch, ctx->a_len);
        ctx->scr = alloc_buffer(ctx->scr_len * 2U, single);
    }
}

/* Call the user function through the guarded handle; an error gives NaN. */
static double call_user(const mxArray *handle, double x)
{
    mxArray *call_args[2] = {mxDuplicateArray(handle), mxCreateDoubleScalar(x)};
    mxArray *result = NULL;
    double value = NAN;
    if (mexCallMATLAB(1, &result, 2, call_args, "feval") == 0 && result != NULL) {
        if (!mxIsDouble(result) || mxIsComplex(result) || mxGetNumberOfElements(result) != 1U) {
            fail("callback", "the user function must give a real scalar");
        }
        value = mxGetScalar(result);
        mxDestroyArray(result);
    }
    mxDestroyArray(call_args[0]);
    mxDestroyArray(call_args[1]);
    return value;
}

/* Fill the samples of hankel_ogata: the nodes from the library, then the user function. */
static void fill_callback(const mxArray *handle, rm_mex_ctx *ctx)
{
    const rm_mex_slice_entry *nodes = find_slice("hankel_ogata_nodes");
    if (nodes == NULL) {
        fail("internal", "no node function");
        return;
    }
    rm_mex_ctx node_ctx;
    (void)memcpy(&node_ctx, ctx, sizeof node_ctx);
    node_ctx.out_len = scalar_count(ctx->sc[2]);
    node_ctx.out = alloc_buffer(node_ctx.out_len, false);
    rm_fftlog_detail detail;
    (void)memset(&detail, 0, sizeof detail);
    const int32_t status = nodes->f64(&node_ctx, &detail);
    if (status != RM_FFTLOG_OK) {
        raise_status(status, &detail);
    }
    ctx->a_len = node_ctx.out_len;
    double *samples = alloc_buffer(ctx->a_len, false);
    ctx->a = samples;
    for (size_t i = 0; i < ctx->a_len; i++) {
        store_value(samples, i, false, call_user(handle, load_value(node_ctx.out, i, false)));
    }
}

static void run_slice(const rm_mex_slice_entry *entry, const mxArray *const *args, size_t nargs, int nlhs, mxArray **plhs)
{
    if (nargs != strlen(entry->in_kinds)) {
        fail("invalid", "wrong number of arguments");
    }
    bool single = false;
    for (size_t k = 0; k < nargs; k++) {
        single = single || (entry->in_kinds[k] != 'f' && mxIsSingle(args[k]));
    }
    single = single && entry->f32 != NULL;
    rm_mex_ctx ctx;
    (void)memset(&ctx, 0, sizeof ctx);
    read_slice_args(entry, args, single, &ctx);
    if (entry->in_kinds[0] == 'f') {
        fill_callback(args[0], &ctx);
    }
    size_buffers(entry, single, &ctx);
    rm_fftlog_detail detail;
    (void)memset(&detail, 0, sizeof detail);
    const rm_mex_slice_fn function = single ? entry->f32 : entry->f64;
    const int32_t status = function(&ctx, &detail);
    if (status != RM_FFTLOG_OK) {
        raise_status(status, &detail);
    }
    plhs[0] = buffer_result(ctx.out, ctx.out_len, single, entry->out_kind == 'z');
    if (entry->out2_kind != '-' && nlhs >= 2) {
        plhs[1] = buffer_result(ctx.out2, ctx.out2_len, single, false);
    }
}

static mxArray *function_names(void)
{
    mxArray *names = mxCreateCellMatrix(RM_MEX_COUNT + RM_MEX_SLICE_COUNT, 1);
    for (mwIndex k = 0; (size_t)k < RM_MEX_SLICE_COUNT; k++) {
        mxSetCell(names, (mwIndex)RM_MEX_COUNT + k, mxCreateString(rm_mex_slice_table[(size_t)k].name));
    }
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
    if (nlhs > 2 || nrhs < 1) {
        fail("invalid", "usage: mex(command, ...) with at most two outputs");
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
        const rm_mex_slice_entry *slice = find_slice(name);
        if (entry == NULL && slice != NULL) {
            run_slice(slice, &prhs[2], (size_t)nrhs - 2U, nlhs, plhs);
        } else if (entry == NULL) {
            fail("invalid", "unknown function name");
        } else {
            plhs[0] = run_call(entry, &prhs[2], (size_t)nrhs - 2U);
        }
    } else {
        fail("invalid", "unknown command or wrong argument count");
    }
}
