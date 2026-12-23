/* Excel add-in (XLL) over the C library of capi/. 64-bit Windows only. */
#include <math.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h> // NOLINT(misc-include-cleaner): windows.h is the one Windows header

#include "ricemath_fftlog.h"
#include "xll_abi.h"

#define XLL_EXPORT __declspec(dllexport)

/* Most rows of an Excel sheet; a result column never exceeds it. */
#define XLL_MAX_ROWS ((size_t)1048576U)
/* Largest whole number that an Excel number holds exactly. */
#define XLL_MAX_EXACT 9007199254740992.0
#define XLL_MAX_COUNT 2147483647.0
#define XLL_TEXT_CAP 256U
#define XLL_CATEGORY "ricemath fftlog"

static _Thread_local XLOPER12 g_result;
static _Thread_local XLOPER12 *g_cells;
static _Thread_local size_t g_cells_cap;
static _Thread_local XCHAR g_info[32];

/* ---- results ---- */

static XLOPER12 *set_err(int32_t code) {
  g_result.xltype = xltypeErr;
  g_result.val.err = code;
  return &g_result;
}

static XLOPER12 *set_num(double value) {
  g_result.xltype = xltypeNum;
  g_result.val.num = value;
  return &g_result;
}

/* Invalid input and overflow are #NUM!; every other status is #VALUE!. */
static XLOPER12 *set_status(int32_t status) {
  if (status == RM_FFTLOG_INVALID || status == RM_FFTLOG_OVERFLOW) {
    return set_err(xlerrNum);
  }
  return set_err(xlerrValue);
}

/* A whole number from 0 to 2147483647 (below 2^53, so it is exact). */
static int to_count(double value, size_t *out) {
  if (!(value >= 0.0) || value > XLL_MAX_COUNT || value > XLL_MAX_EXACT || floor(value) != value) {
    return 0;
  }
  *out = (size_t)value;
  return 1;
}

/* The cell array of the result: kept per thread, replaced at the next call. */
static XLOPER12 *cells_for(size_t count) {
  if (count == 0U || count > XLL_MAX_ROWS) {
    return NULL;
  }
  if (count > g_cells_cap) {
    XLOPER12 *bigger = realloc(g_cells, count * sizeof *bigger);
    if (bigger == NULL) {
      return NULL;
    }
    g_cells = bigger;
    g_cells_cap = count;
  }
  return g_cells;
}

static XLOPER12 *set_multi(size_t rows, size_t columns) {
  g_result.xltype = xltypeMulti;
  g_result.val.array.lparray = g_cells;
  g_result.val.array.rows = (int32_t)rows;
  g_result.val.array.columns = (int32_t)columns;
  return &g_result;
}

static void put_num(XLOPER12 *cell, double value) {
  cell->xltype = xltypeNum;
  cell->val.num = value;
}

/* ---- one helper per shape ---- */

typedef int32_t (*Scalar4Fn)(double, double, double, double, double *, rm_fftlog_detail *);
typedef int32_t (*CplxFn)(rm_fftlog_complex, rm_fftlog_complex *, rm_fftlog_detail *);
typedef int32_t (*GridFn)(double, double, double *, size_t, rm_fftlog_detail *);
typedef int32_t (*CoeffFn)(double, double, size_t, double, double, rm_fftlog_complex *, size_t,
                           rm_fftlog_complex *, size_t, rm_fftlog_detail *);

static XLOPER12 *run_scalar4(Scalar4Fn fn, double a, double b, double c, double d) {
  rm_fftlog_detail detail;
  double value = 0.0;
  memset(&detail, 0, sizeof detail);
  const int32_t status = fn(a, b, c, d, &value, &detail);
  return status == RM_FFTLOG_OK ? set_num(value) : set_status(status);
}

static XLOPER12 *run_cplx(CplxFn fn, double re, double im) {
  rm_fftlog_detail detail;
  rm_fftlog_complex z;
  rm_fftlog_complex value = {0.0, 0.0};
  memset(&detail, 0, sizeof detail);
  z.re = re;
  z.im = im;
  const int32_t status = fn(z, &value, &detail);
  if (status != RM_FFTLOG_OK) {
    return set_status(status);
  }
  XLOPER12 *cells = cells_for(2U);
  if (cells == NULL) {
    return set_err(xlerrValue);
  }
  put_num(&cells[0], value.re);
  put_num(&cells[1], value.im);
  return set_multi(1U, 2U);
}

static XLOPER12 *run_grid(GridFn fn, double center, double dln, double n) {
  rm_fftlog_detail detail;
  size_t count = 0U;
  memset(&detail, 0, sizeof detail);
  if (!to_count(n, &count) || count == 0U || count > XLL_MAX_ROWS) {
    return set_err(xlerrNum);
  }
  double *points = calloc(count, sizeof *points);
  if (points == NULL) {
    return set_err(xlerrValue);
  }
  const int32_t status = fn(center, dln, points, count, &detail);
  XLOPER12 *cells = status == RM_FFTLOG_OK ? cells_for(count) : NULL;
  if (cells == NULL) {
    free(points);
    return status == RM_FFTLOG_OK ? set_err(xlerrValue) : set_status(status);
  }
  for (size_t i = 0U; i < count; i++) {
    put_num(&cells[i], points[i]);
  }
  free(points);
  return set_multi(count, 1U);
}

static XLOPER12 *run_coeff(CoeffFn fn, const double *in, double n) {
  rm_fftlog_detail detail;
  size_t count = 0U;
  memset(&detail, 0, sizeof detail);
  if (!to_count(n, &count) || count == 0U || count / 2U + 1U > XLL_MAX_ROWS / 2U) {
    return set_err(xlerrNum);
  }
  const size_t items = count / 2U + 1U;
  rm_fftlog_complex *buffer = calloc(2U * items, sizeof *buffer);
  if (buffer == NULL) {
    return set_err(xlerrValue);
  }
  const int32_t status =
      fn(in[0], in[1], count, in[2], in[3], buffer, items, buffer + items, items, &detail);
  XLOPER12 *cells = status == RM_FFTLOG_OK ? cells_for(2U * items) : NULL;
  if (cells == NULL) {
    free(buffer);
    return status == RM_FFTLOG_OK ? set_err(xlerrValue) : set_status(status);
  }
  for (size_t i = 0U; i < items; i++) {
    put_num(&cells[2U * i], buffer[i].re);
    put_num(&cells[2U * i + 1U], buffer[i].im);
  }
  free(buffer);
  return set_multi(2U * items, 1U);
}

/* ---- slices and the shapes of part 2 ---- */

#define XLL_MAX_SCRATCH ((size_t)4U * XLL_MAX_ROWS)
#define XLL_TYPE_MASK 0x0FFFU

typedef struct {
  double *values;
  size_t length;
} Slice;

typedef int32_t (*Scalar2Fn)(double, double, double *, rm_fftlog_detail *);
typedef int32_t (*Pair5Fn)(double, double, double, double, double, double *, rm_fftlog_detail *);
typedef int32_t (*SizeFn)(size_t, size_t *, rm_fftlog_detail *);
typedef int32_t (*RealTFn)(const double *, size_t, double, double, double, double, double *, size_t,
                           rm_fftlog_complex *, size_t, rm_fftlog_detail *);
typedef int32_t (*MellinFn)(const double *, size_t, double, double, rm_fftlog_complex *, size_t,
                            rm_fftlog_complex *, size_t, rm_fftlog_detail *);
typedef int32_t (*IMellinFn)(const rm_fftlog_complex *, size_t, double, double, double *, size_t,
                             rm_fftlog_complex *, size_t, rm_fftlog_detail *);
typedef int32_t (*UncertFn)(const double *, size_t, const double *, size_t, double, double, double,
                            double, double *, size_t, double *, size_t, rm_fftlog_complex *, size_t,
                            rm_fftlog_detail *);
typedef int32_t (*MellinUFn)(const double *, size_t, const double *, size_t, double, double,
                             rm_fftlog_complex *, size_t, double *, size_t, rm_fftlog_complex *,
                             size_t, rm_fftlog_detail *);

static Excel12vProc g_excel12v;

static int excel12v(int fn, XLOPER12 *res, int count, XLOPER12 **opers) {
  return g_excel12v == NULL ? xlretAbort : g_excel12v(fn, res, count, opers);
}

/* A whole number from 0 to cap. */
static int to_len(double value, size_t cap, size_t *out) {
  size_t count = 0U;
  if (!to_count(value, &count) || count > cap) {
    return 0;
  }
  *out = count;
  return 1;
}

/* Numbers of a number or of an array of numbers; NULL when an item is not a number. */
static double *copy_numbers(const XLOPER12 *source, size_t *length) {
  const uint32_t type = source->xltype & XLL_TYPE_MASK;
  if (type == xltypeNum) {
    double *one = malloc(sizeof *one);
    if (one != NULL) {
      *one = source->val.num;
      *length = 1U;
    }
    return one;
  }
  if (type != xltypeMulti || source->val.array.rows <= 0 || source->val.array.columns <= 0 ||
      source->val.array.lparray == NULL) {
    return NULL;
  }
  const size_t count = (size_t)source->val.array.rows * (size_t)source->val.array.columns;
  double *values = count > XLL_MAX_ROWS ? NULL : malloc(count * sizeof *values);
  for (size_t i = 0U; values != NULL && i < count; i++) {
    const XLOPER12 *cell = &source->val.array.lparray[i];
    if ((cell->xltype & XLL_TYPE_MASK) != xltypeNum) {
      free(values);
      return NULL;
    }
    values[i] = cell->val.num;
  }
  *length = values == NULL ? 0U : count;
  return values;
}

/* A slice argument: an array of numbers, or a range that the host converts to one. */
static Slice take_slice(XLOPER12 *arg) {
  Slice slice = {NULL, 0U};
  if (arg == NULL) {
    return slice;
  }
  const uint32_t type = arg->xltype & XLL_TYPE_MASK;
  if (type == xltypeNum || type == xltypeMulti) {
    slice.values = copy_numbers(arg, &slice.length);
    return slice;
  }
  XLOPER12 kind;
  XLOPER12 coerced;
  XLOPER12 *args[2] = {arg, &kind};
  memset(&kind, 0, sizeof kind);
  memset(&coerced, 0, sizeof coerced);
  kind.xltype = xltypeInt;
  kind.val.w = xltypeMulti;
  if (excel12v(xlCoerce, &coerced, 2, args) != xlretSuccess) {
    return slice;
  }
  slice.values = copy_numbers(&coerced, &slice.length);
  XLOPER12 *free_args[1] = {&coerced};
  (void)excel12v(xlFree, NULL, 1, free_args);
  return slice;
}

static size_t at_least_one(size_t count) { return count == 0U ? 1U : count; }

static XLOPER12 *run_scalar2(Scalar2Fn fn, double a, double b) {
  rm_fftlog_detail detail;
  double value = 0.0;
  memset(&detail, 0, sizeof detail);
  const int32_t status = fn(a, b, &value, &detail);
  return status == RM_FFTLOG_OK ? set_num(value) : set_status(status);
}

static XLOPER12 *run_size1(SizeFn fn, double n) {
  rm_fftlog_detail detail;
  size_t count = 0U;
  size_t value = 0U;
  memset(&detail, 0, sizeof detail);
  if (!to_count(n, &count)) {
    return set_err(xlerrNum);
  }
  const int32_t status = fn(count, &value, &detail);
  return status == RM_FFTLOG_OK ? set_num((double)value) : set_status(status);
}

static XLOPER12 *run_pair5(Pair5Fn fn, const double in[5]) {
  rm_fftlog_detail detail;
  double value[2] = {0.0, 0.0};
  memset(&detail, 0, sizeof detail);
  const int32_t status = fn(in[0], in[1], in[2], in[3], in[4], value, &detail);
  if (status != RM_FFTLOG_OK) {
    return set_status(status);
  }
  XLOPER12 *cells = cells_for(2U);
  if (cells == NULL) {
    return set_err(xlerrValue);
  }
  put_num(&cells[0], value[0]);
  put_num(&cells[1], value[1]);
  return set_multi(1U, 2U);
}

/* One column: real items, then (re, im) pairs, then real items. */
static XLOPER12 *column_result(const double *first, size_t first_len, const rm_fftlog_complex *pairs,
                               size_t pair_len, const double *last, size_t last_len) {
  const size_t total = first_len + 2U * pair_len + last_len;
  XLOPER12 *cells = cells_for(total);
  if (cells == NULL) {
    return set_err(xlerrValue);
  }
  size_t at = 0U;
  for (size_t i = 0U; i < first_len; i++) {
    put_num(&cells[at++], first[i]);
  }
  for (size_t i = 0U; i < pair_len; i++) {
    put_num(&cells[at++], pairs[i].re);
    put_num(&cells[at++], pairs[i].im);
  }
  for (size_t i = 0U; i < last_len; i++) {
    put_num(&cells[at++], last[i]);
  }
  return set_multi(total, 1U);
}

/* The buffers of one transform call; free(NULL) is allowed, so every field is released. */
typedef struct {
  double *out;
  size_t out_len;
  double *out_std;
  size_t out_std_len;
  rm_fftlog_complex *pairs;
  rm_fftlog_complex *scratch;
  size_t scratch_len;
} Work;

/* Sizes and allocates the buffers. Returns an error result, or NULL when all is ready. */
static XLOPER12 *make_work(Work *work, const double counts[3], size_t pairs_len) {
  memset(work, 0, sizeof *work);
  if (!to_len(counts[0], XLL_MAX_ROWS, &work->out_len) ||
      !to_len(counts[1], XLL_MAX_ROWS * (size_t)3U, &work->out_std_len) ||
      !to_len(counts[2], XLL_MAX_SCRATCH, &work->scratch_len)) {
    return set_err(xlerrNum);
  }
  work->out = calloc(at_least_one(work->out_len), sizeof *work->out);
  work->out_std = calloc(at_least_one(work->out_std_len), sizeof *work->out_std);
  work->pairs = calloc(at_least_one(pairs_len), sizeof *work->pairs);
  work->scratch = calloc(at_least_one(work->scratch_len), sizeof *work->scratch);
  if (work->out == NULL || work->out_std == NULL || work->pairs == NULL || work->scratch == NULL) {
    return set_err(xlerrValue);
  }
  return NULL;
}

static void free_work(Work *work) {
  free(work->out);
  free(work->out_std);
  free(work->pairs);
  free(work->scratch);
}

static XLOPER12 *run_realt(RealTFn fn, XLOPER12 *a, const double p[4], const double counts[2]) {
  rm_fftlog_detail detail;
  Work work;
  const double sizes[3] = {counts[0], 0.0, counts[1]};
  Slice in = take_slice(a);
  memset(&detail, 0, sizeof detail);
  if (in.values == NULL) {
    return set_err(xlerrValue);
  }
  XLOPER12 *result = make_work(&work, sizes, 0U);
  if (result == NULL) {
    const int32_t status = fn(in.values, in.length, p[0], p[1], p[2], p[3], work.out, work.out_len,
                              work.scratch, work.scratch_len, &detail);
    result = status == RM_FFTLOG_OK ? column_result(work.out, work.out_len, NULL, 0U, NULL, 0U)
                                    : set_status(status);
  }
  free_work(&work);
  free(in.values);
  return result;
}

static XLOPER12 *run_mellin(MellinFn fn, XLOPER12 *a, const double p[2], const double counts[2]) {
  rm_fftlog_detail detail;
  Work work;
  const double sizes[3] = {0.0, 0.0, counts[1]};
  Slice in = take_slice(a);
  size_t pairs_len = 0U;
  memset(&detail, 0, sizeof detail);
  if (in.values == NULL) {
    return set_err(xlerrValue);
  }
  XLOPER12 *result = NULL;
  if (!to_len(counts[0], XLL_MAX_ROWS / 2U, &pairs_len)) {
    result = set_err(xlerrNum);
    memset(&work, 0, sizeof work);
  } else {
    result = make_work(&work, sizes, pairs_len);
  }
  if (result == NULL) {
    const int32_t status = fn(in.values, in.length, p[0], p[1], work.pairs, pairs_len, work.scratch,
                              work.scratch_len, &detail);
    result = status == RM_FFTLOG_OK ? column_result(NULL, 0U, work.pairs, pairs_len, NULL, 0U)
                                    : set_status(status);
  }
  free_work(&work);
  free(in.values);
  return result;
}

static XLOPER12 *run_imellin(IMellinFn fn, XLOPER12 *m, const double p[2], const double counts[2]) {
  rm_fftlog_detail detail;
  Work work;
  const double sizes[3] = {counts[0], 0.0, counts[1]};
  Slice in = take_slice(m);
  memset(&detail, 0, sizeof detail);
  if (in.values == NULL || in.length % 2U != 0U) {
    free(in.values);
    return set_err(xlerrValue);
  }
  XLOPER12 *result = make_work(&work, sizes, in.length / 2U);
  if (result == NULL) {
    for (size_t i = 0U; i < in.length / 2U; i++) {
      work.pairs[i].re = in.values[2U * i];
      work.pairs[i].im = in.values[2U * i + 1U];
    }
    const int32_t status = fn(work.pairs, in.length / 2U, p[0], p[1], work.out, work.out_len,
                              work.scratch, work.scratch_len, &detail);
    result = status == RM_FFTLOG_OK ? column_result(work.out, work.out_len, NULL, 0U, NULL, 0U)
                                    : set_status(status);
  }
  free_work(&work);
  free(in.values);
  return result;
}

static XLOPER12 *run_uncert(UncertFn fn, XLOPER12 *args[3], const double counts[3]) {
  rm_fftlog_detail detail;
  Work work;
  Slice in = take_slice(args[0]);
  Slice sigma = take_slice(args[1]);
  Slice par = take_slice(args[2]);
  XLOPER12 *result = NULL;
  memset(&detail, 0, sizeof detail);
  if (in.values == NULL || sigma.values == NULL || par.values == NULL) {
    result = set_err(xlerrValue);
  } else if (par.length != 4U) {
    result = set_err(xlerrNum);
  } else {
    result = make_work(&work, counts, 0U);
    if (result == NULL) {
      const int32_t status =
          fn(in.values, in.length, sigma.values, sigma.length, par.values[0], par.values[1],
             par.values[2], par.values[3], work.out, work.out_len, work.out_std, work.out_std_len,
             work.scratch, work.scratch_len, &detail);
      result = status == RM_FFTLOG_OK
                   ? column_result(work.out, work.out_len, NULL, 0U, work.out_std, work.out_std_len)
                   : set_status(status);
    }
    free_work(&work);
  }
  free(in.values);
  free(sigma.values);
  free(par.values);
  return result;
}

static XLOPER12 *run_mellin_u(MellinUFn fn, XLOPER12 *args[2], const double p[2],
                              const double counts[3]) {
  rm_fftlog_detail detail;
  Work work;
  Slice in = take_slice(args[0]);
  Slice sigma = take_slice(args[1]);
  size_t pairs_len = 0U;
  XLOPER12 *result = NULL;
  memset(&detail, 0, sizeof detail);
  if (in.values == NULL || sigma.values == NULL) {
    result = set_err(xlerrValue);
  } else if (!to_len(counts[0], XLL_MAX_ROWS / 2U, &pairs_len)) {
    result = set_err(xlerrNum);
  } else {
    const double sizes[3] = {0.0, counts[1], counts[2]};
    result = make_work(&work, sizes, pairs_len);
    if (result == NULL) {
      const int32_t status = fn(in.values, in.length, sigma.values, sigma.length, p[0], p[1],
                                work.pairs, pairs_len, work.out_std, work.out_std_len, work.scratch,
                                work.scratch_len, &detail);
      result = status == RM_FFTLOG_OK ? column_result(NULL, 0U, work.pairs, pairs_len, work.out_std,
                                                      work.out_std_len)
                                      : set_status(status);
    }
    free_work(&work);
  }
  free(in.values);
  free(sigma.values);
  return result;
}

/* ---- the UDFs, one macro per shape ---- */

#define XLL_P_SCALAR4 double a, double b, double c, double d
#define XLL_DEF_SCALAR4(fn, id)                                                                    \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_SCALAR4);                                                    \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_SCALAR4) { return run_scalar4(fn, a, b, c, d); }

#define XLL_P_CPLX double re, double im
#define XLL_DEF_CPLX(fn, id)                                                                       \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_CPLX);                                                       \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_CPLX) { return run_cplx(fn, re, im); }

#define XLL_P_GRID double center, double dln, double n
#define XLL_DEF_GRID(fn, id)                                                                       \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_GRID);                                                       \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_GRID) { return run_grid(fn, center, dln, n); }

#define XLL_P_COEFF double mu, double bias, double n, double dln, double offset
#define XLL_DEF_COEFF(fn, id)                                                                      \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_COEFF);                                                      \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_COEFF) {                                                     \
    const double in[4] = {mu, bias, dln, offset};                                                  \
    return run_coeff(fn, in, n);                                                                   \
  }

#define XLL_P_SCALAR2 double a, double b
#define XLL_DEF_SCALAR2(fn, id)                                                                    \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_SCALAR2);                                                    \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_SCALAR2) { return run_scalar2(fn, a, b); }

#define XLL_P_SIZE1 double n
#define XLL_DEF_SIZE1(fn, id)                                                                      \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_SIZE1);                                                      \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_SIZE1) { return run_size1(fn, n); }

#define XLL_P_PAIR5 double a, double b, double c, double d, double e
#define XLL_DEF_PAIR5(fn, id)                                                                      \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_PAIR5);                                                      \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_PAIR5) {                                                     \
    const double in[5] = {a, b, c, d, e};                                                          \
    return run_pair5(fn, in);                                                                      \
  }

#define XLL_P_REALT                                                                                \
  XLOPER12 *a, double mu, double dln, double offset, double bias, double out, double scratch
#define XLL_DEF_REALT(fn, id)                                                                      \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_REALT);                                                      \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_REALT) {                                                     \
    const double p[4] = {mu, dln, offset, bias};                                                   \
    const double counts[2] = {out, scratch};                                                       \
    return run_realt(fn, a, p, counts);                                                            \
  }

#define XLL_P_MELLIN XLOPER12 *a, double dln, double c, double out, double scratch
#define XLL_DEF_MELLIN(fn, id)                                                                     \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_MELLIN);                                                     \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_MELLIN) {                                                    \
    const double p[2] = {dln, c};                                                                  \
    const double counts[2] = {out, scratch};                                                       \
    return run_mellin(fn, a, p, counts);                                                           \
  }

#define XLL_DEF_IMELLIN(fn, id)                                                                    \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_MELLIN);                                                     \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_MELLIN) {                                                    \
    const double p[2] = {dln, c};                                                                  \
    const double counts[2] = {out, scratch};                                                       \
    return run_imellin(fn, a, p, counts);                                                          \
  }

#define XLL_P_UNCERT                                                                               \
  XLOPER12 *a, XLOPER12 *std_dev, XLOPER12 *parameters, double out, double out_std, double scratch
#define XLL_DEF_UNCERT(fn, id)                                                                     \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_UNCERT);                                                     \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_UNCERT) {                                                    \
    XLOPER12 *slices[3] = {a, std_dev, parameters};                                                \
    const double counts[3] = {out, out_std, scratch};                                              \
    return run_uncert(fn, slices, counts);                                                         \
  }

#define XLL_P_MELLINU                                                                              \
  XLOPER12 *a, XLOPER12 *std_dev, double dln, double c, double out, double out_var, double scratch
#define XLL_DEF_MELLINU(fn, id)                                                                    \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_MELLINU);                                                    \
  XLL_EXPORT XLOPER12 *xll_##id(XLL_P_MELLINU) {                                                   \
    XLOPER12 *slices[2] = {a, std_dev};                                                            \
    const double p[2] = {dln, c};                                                                  \
    const double counts[3] = {out, out_var, scratch};                                              \
    return run_mellin_u(fn, slices, p, counts);                                                    \
  }

#define XLL_UDF(shape, fn, id, name, types, args, help) XLL_DEF_##shape(fn, id)
#include "udf_list.h"
#undef XLL_UDF

/* ---- registration ---- */

typedef struct {
  const char *proc;
  const char *name;
  const char *types;
  const char *args;
  const char *help;
} UdfRow;

static const UdfRow k_rows[] = {
#define XLL_UDF(shape, fn, id, name, types, args, help) {"xll_" #id, name, types, args, help},
#include "udf_list.h"
#undef XLL_UDF
};

/* Length-prefixed wide text: item 0 holds the length. Returns 0 when it does not fit. */
static int wide_text(const char *text, XCHAR *buffer, size_t capacity) {
  const size_t length = strlen(text);
  if (capacity < 2U || length > capacity - 2U) {
    return 0;
  }
  buffer[0] = (XCHAR)length;
  for (size_t i = 0U; i < length; i++) {
    buffer[i + 1U] = (XCHAR)(unsigned char)text[i];
  }
  return 1;
}

static void put_text(XLOPER12 *cell, XCHAR *buffer) {
  cell->xltype = xltypeStr;
  cell->val.str = buffer;
}

static int register_row(const UdfRow *row, const XLOPER12 *module) {
  enum { TEXTS = 6, ARGS = 10 };
  static XCHAR text[TEXTS][XLL_TEXT_CAP];
  XLOPER12 opers[ARGS];
  XLOPER12 *ptrs[ARGS];
  XLOPER12 result;
  const char *const sources[TEXTS] = {row->proc, row->types, row->name,
                                      row->args, XLL_CATEGORY, row->help};
  memset(opers, 0, sizeof opers);
  memset(&result, 0, sizeof result);
  for (size_t i = 0U; i < (size_t)TEXTS; i++) {
    if (!wide_text(sources[i], text[i], XLL_TEXT_CAP)) {
      return 0;
    }
  }
  opers[0] = *module;
  put_text(&opers[1], text[0]);
  put_text(&opers[2], text[1]);
  put_text(&opers[3], text[2]);
  put_text(&opers[4], text[3]);
  opers[5].xltype = xltypeNum;
  opers[5].val.num = 1.0;
  put_text(&opers[6], text[4]);
  opers[7].xltype = xltypeMissing;
  opers[8].xltype = xltypeMissing;
  put_text(&opers[9], text[5]);
  for (size_t i = 0U; i < (size_t)ARGS; i++) {
    ptrs[i] = &opers[i];
  }
  const int code = excel12v(xlfRegister, &result, ARGS, ptrs);
  XLOPER12 *free_args[1] = {&result};
  (void)excel12v(xlFree, NULL, 1, free_args);
  return code == xlretSuccess;
}

XLL_EXPORT int xlAutoOpen(void);
XLL_EXPORT int xlAutoClose(void);
XLL_EXPORT XLOPER12 *xlAddInManagerInfo12(XLOPER12 *action);

int xlAutoOpen(void) {
  HMODULE host = GetModuleHandleW(NULL); // NOLINT(misc-include-cleaner): windows.h type
  FARPROC proc = host == NULL ? NULL : GetProcAddress(host, "MdCallBack12"); // NOLINT(misc-include-cleaner): windows.h call
  if (proc == NULL) {
    return 0;
  }
  memcpy((void *)&g_excel12v, (const void *)&proc, sizeof g_excel12v);
  XLOPER12 module;
  XLOPER12 *args[1] = {NULL};
  memset(&module, 0, sizeof module);
  args[0] = NULL;
  if (excel12v(xlGetName, &module, 0, args) != xlretSuccess) {
    return 0;
  }
  int ok = 1;
  for (size_t i = 0U; i < sizeof k_rows / sizeof k_rows[0]; i++) {
    ok = register_row(&k_rows[i], &module) && ok;
  }
  XLOPER12 *free_args[1] = {&module};
  (void)excel12v(xlFree, NULL, 1, free_args);
  return ok ? 1 : 0;
}

int xlAutoClose(void) { return 1; }

XLOPER12 *xlAddInManagerInfo12(XLOPER12 *action) {
  const int is_one = action != NULL &&
                     ((action->xltype == xltypeNum && action->val.num == 1.0) ||
                      (action->xltype == xltypeInt && action->val.w == 1));
  if (!is_one || !wide_text(XLL_CATEGORY, g_info, sizeof g_info / sizeof g_info[0])) {
    return set_err(xlerrValue);
  }
  g_result.xltype = xltypeStr;
  g_result.val.str = g_info;
  return &g_result;
}
