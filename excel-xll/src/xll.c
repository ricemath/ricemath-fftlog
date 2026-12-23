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
#define XLL_MAX_ROWS 1048576U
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

static Excel12vProc g_excel12v;

static int excel12v(int fn, XLOPER12 *res, int count, XLOPER12 **opers) {
  return g_excel12v == NULL ? xlretAbort : g_excel12v(fn, res, count, opers);
}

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
  // NOLINTBEGIN(misc-include-cleaner)
  HMODULE host = GetModuleHandleW(NULL); // NOLINT(misc-include-cleaner): windows.h type
  FARPROC proc = host == NULL ? NULL : GetProcAddress(host, "MdCallBack12"); // NOLINT(misc-include-cleaner): windows.h call
  // NOLINTEND(misc-include-cleaner)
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
