/* Console harness for the XLL. It plays the host: it exports MdCallBack12, loads
 * the XLL, runs xlAutoOpen and calls each UDF. Usage:
 *   harness.exe <xll> <fixture results tsv> <fixtures folder> */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h> // NOLINT(misc-include-cleaner): windows.h is the one Windows header

#include "ricemath_fftlog.h"
#include "xll_abi.h"

#define MAX_REG 64U
#define NAME_CAP 96U

typedef struct {
  char proc[NAME_CAP];
  char types[NAME_CAP];
  char name[NAME_CAP];
} Registration;

static Registration g_reg[MAX_REG];
static size_t g_reg_count;
static int g_failures;
static int g_checks;

static void check(int condition, const char *what) {
  g_checks++;
  if (!condition) {
    g_failures++;
    (void)fprintf(stderr, "FAIL: %s\n", what);
  }
}

static void narrow(const XLOPER12 *oper, char *out, size_t cap) {
  size_t length = 0U;
  out[0] = '\0';
  if (oper->xltype != xltypeStr || oper->val.str == NULL || cap == 0U) {
    return;
  }
  length = (size_t)oper->val.str[0];
  if (length > cap - 1U) {
    length = cap - 1U;
  }
  for (size_t i = 0U; i < length; i++) {
    out[i] = (char)oper->val.str[i + 1U];
  }
  out[length] = '\0';
}

static int answer_get_name(XLOPER12 *res) {
  static const char path[] = "harness.xll";
  const size_t length = sizeof path - 1U;
  XCHAR *text = calloc(length + 2U, sizeof *text);
  if (text == NULL) {
    return xlretAbort;
  }
  text[0] = (XCHAR)length;
  for (size_t i = 0U; i < length; i++) {
    text[i + 1U] = (XCHAR)path[i];
  }
  res->xltype = xltypeStr | xlbitXLFree;
  res->val.str = text;
  return xlretSuccess;
}

static int answer_register(int count, XLOPER12 **opers, XLOPER12 *res) {
  if (count < 10 || opers == NULL || g_reg_count >= MAX_REG) {
    return xlretInvCount;
  }
  Registration *entry = &g_reg[g_reg_count];
  narrow(opers[1], entry->proc, NAME_CAP);
  narrow(opers[2], entry->types, NAME_CAP);
  narrow(opers[3], entry->name, NAME_CAP);
  g_reg_count++;
  if (res != NULL) {
    res->xltype = xltypeNum;
    res->val.num = (double)g_reg_count;
  }
  return xlretSuccess;
}

__declspec(dllexport) int MdCallBack12(int fn, XLOPER12 *res, int count, XLOPER12 **opers);

int MdCallBack12(int fn, XLOPER12 *res, int count, XLOPER12 **opers) {
  if (fn == xlfRegister) {
    return answer_register(count, opers, res);
  }
  if (fn == xlGetName && res != NULL) {
    return answer_get_name(res);
  }
  if (fn == xlCoerce && res != NULL && count >= 1 && opers != NULL) {
    *res = *opers[0];
    return xlretSuccess;
  }
  if (fn == xlFree) {
    if (count >= 1 && opers != NULL && (opers[0]->xltype & xlbitXLFree) != 0U &&
        (opers[0]->xltype & xltypeStr) != 0U) {
      free(opers[0]->val.str);
      opers[0]->val.str = NULL;
    }
    return xlretSuccess;
  }
  return xlretInvXlfn;
}

typedef int (*OpenFn)(void);
typedef XLOPER12 *(*Fn1)(double);
typedef XLOPER12 *(*Fn2)(double, double);
typedef XLOPER12 *(*Fn3)(double, double, double);
typedef XLOPER12 *(*Fn4)(double, double, double, double);
typedef XLOPER12 *(*Fn5)(double, double, double, double, double);

/* Store the address of an export in a function pointer variable (slot). */
static void find_fn(HMODULE xll, const char *name, void *slot) { // NOLINT(misc-include-cleaner): windows.h type
  FARPROC proc = GetProcAddress(xll, name); // NOLINT(misc-include-cleaner): windows.h type and call
  if (proc != NULL) {
    memcpy(slot, (const void *)&proc, sizeof proc);
  }
}

static void set_cell_type(XLOPER12 *cell, uint32_t type) {
  cell->xltype = type;
}

static int same_bits(double a, double b) {
  uint64_t x = 0U;
  uint64_t y = 0U;
  memcpy(&x, &a, sizeof x);
  memcpy(&y, &b, sizeof y);
  return x == y;
}

static int is_err(const XLOPER12 *r, int32_t code) {
  return r != NULL && r->xltype == xltypeErr && r->val.err == code;
}

static int is_num(const XLOPER12 *r, double expected) {
  return r != NULL && r->xltype == xltypeNum && same_bits(r->val.num, expected);
}

static int cell_is(const XLOPER12 *cells, size_t index, double expected) {
  return cells[index].xltype == xltypeNum && same_bits(cells[index].val.num, expected);
}

/* The replay shares the helpers above and is one unit with this file. */
#include "replay.c" // NOLINT(bugprone-suspicious-include): the replay is part of this unit

/* The document check is one unit with this file too. */
#include "docs.c" // NOLINT(bugprone-suspicious-include): the document check is part of this unit

/* The C exports of capi/include/ricemath_fftlog.h in scope (no callback) of parts 1 and 2. */
static const char *const k_scope[] = {
    "ln_gamma", "reciprocal_center", "low_ringing_offset", "fht_scratch_len", "log_grid",
    "coefficients", "fht", "ifht", "spherical_bessel", "ispherical_bessel", "mellin_scratch_len",
    "fht_u_scratch_len", "fht_u", "ifht_u", "spherical_bessel_u", "ispherical_bessel_u", "mellin",
    "mellin_u", "inverse_mellin", "amplitude_phase_std"};

static void check_scope(void) {
  for (size_t i = 0U; i < sizeof k_scope / sizeof k_scope[0]; i++) {
    char proc[NAME_CAP];
    size_t seen = 0U;
    (void)snprintf(proc, sizeof proc, "xll_%s", k_scope[i]);
    for (size_t j = 0U; j < g_reg_count; j++) {
      seen += strcmp(g_reg[j].proc, proc) == 0 ? 1U : 0U;
    }
    if (seen != 1U) {
      (void)fprintf(stderr, "FAIL: the export rm_fftlog_%s has no UDF row\n", k_scope[i]);
    }
    check(seen == 1U, "every export in scope has one UDF row");
  }
}

static void check_registration(void) {
  static const struct {
    const char *proc;
    const char *name;
    const char *types;
  } want[] = {
#define XLL_UDF(shape, fn, id, name, types, args, help) {"xll_" #id, name, types},
#include "udf_list.h"
#undef XLL_UDF
  };
  check(g_reg_count == sizeof want / sizeof want[0], "row count registered");
  for (size_t i = 0U; i < sizeof want / sizeof want[0]; i++) {
    size_t seen = 0U;
    for (size_t j = 0U; j < g_reg_count; j++) {
      if (strcmp(g_reg[j].proc, want[i].proc) == 0 && strcmp(g_reg[j].name, want[i].name) == 0 &&
          strcmp(g_reg[j].types, want[i].types) == 0) {
        seen++;
      }
    }
    check(seen == 1U, want[i].name);
  }
}

static void check_ln_gamma(HMODULE xll) {
  Fn2 udf = NULL;
  find_fn(xll, "xll_ln_gamma", (void *)&udf);
  rm_fftlog_detail detail;
  rm_fftlog_complex z = {0.25, 0.5};
  rm_fftlog_complex want = {0.0, 0.0};
  memset(&detail, 0, sizeof detail);
  check(udf != NULL, "xll_ln_gamma found");
  if (udf == NULL) {
    return;
  }
  check(rm_fftlog_ln_gamma(z, &want, &detail) == RM_FFTLOG_OK, "C ln_gamma ok");
  const XLOPER12 *r = udf(0.25, 0.5);
  check(r->xltype == xltypeMulti && r->val.array.rows == 1 && r->val.array.columns == 2,
        "ln_gamma is a one-row multi");
  if (r->xltype == xltypeMulti) {
    check(cell_is(r->val.array.lparray, 0U, want.re), "ln_gamma re bits");
    check(cell_is(r->val.array.lparray, 1U, want.im), "ln_gamma im bits");
  }
  r = udf(0.0, 0.0);
  check(is_err(r, xlerrNum), "ln_gamma at a pole is #NUM!");
}

static void check_low_ringing(HMODULE xll) {
  Fn4 udf = NULL;
  find_fn(xll, "xll_low_ringing_offset", (void *)&udf);
  rm_fftlog_detail detail;
  double want = 0.0;
  memset(&detail, 0, sizeof detail);
  check(udf != NULL, "xll_low_ringing_offset found");
  if (udf == NULL) {
    return;
  }
  check(rm_fftlog_low_ringing_offset(0.5, 0.0, 0.1, 0.0, &want, &detail) == RM_FFTLOG_OK,
        "C low_ringing_offset ok");
  check(is_num(udf(0.5, 0.0, 0.1, 0.0), want), "low_ringing_offset bits");
  check(is_err(udf(0.5, 0.0, 0.0, 0.0), xlerrNum), "low_ringing_offset dln 0 is #NUM!");
}

static void check_log_grid(HMODULE xll) {
  Fn3 udf = NULL;
  find_fn(xll, "xll_log_grid", (void *)&udf);
  rm_fftlog_detail detail;
  double want[8] = {0.0};
  memset(&detail, 0, sizeof detail);
  check(udf != NULL, "xll_log_grid found");
  if (udf == NULL) {
    return;
  }
  check(rm_fftlog_log_grid(2.0, 0.1, want, 8U, &detail) == RM_FFTLOG_OK, "C log_grid ok");
  const XLOPER12 *r = udf(2.0, 0.1, 8.0);
  check(r->xltype == xltypeMulti && r->val.array.rows == 8 && r->val.array.columns == 1,
        "log_grid is a column");
  if (r->xltype == xltypeMulti && r->val.array.rows == 8) {
    for (size_t i = 0U; i < 8U; i++) {
      check(cell_is(r->val.array.lparray, i, want[i]), "log_grid bits");
    }
  }
  check(is_err(udf(-1.0, 0.1, 8.0), xlerrNum), "log_grid center < 0 is #NUM!");
  check(is_err(udf(2.0, 0.1, 2.5), xlerrNum), "log_grid n not whole is #NUM!");
  check(is_err(udf(2.0, 0.1, 9007199254740994.0), xlerrNum), "log_grid n above 2^53 is #NUM!");
}

static void check_coefficients(HMODULE xll) {
  Fn5 udf = NULL;
  find_fn(xll, "xll_coefficients", (void *)&udf);
  rm_fftlog_detail detail;
  rm_fftlog_complex out[5];
  rm_fftlog_complex work[5];
  memset(&detail, 0, sizeof detail);
  memset(out, 0, sizeof out);
  memset(work, 0, sizeof work);
  check(udf != NULL, "xll_coefficients found");
  if (udf == NULL) {
    return;
  }
  check(rm_fftlog_coefficients(0.5, 0.0, 8U, 0.1, 0.0, out, 5U, work, 5U, &detail) == RM_FFTLOG_OK,
        "C coefficients ok");
  const XLOPER12 *r = udf(0.5, 0.0, 8.0, 0.1, 0.0);
  check(r->xltype == xltypeMulti && r->val.array.rows == 10 && r->val.array.columns == 1,
        "coefficients is a column of 2 * (n / 2 + 1)");
  if (r->xltype == xltypeMulti && r->val.array.rows == 10) {
    for (size_t i = 0U; i < 5U; i++) {
      check(cell_is(r->val.array.lparray, 2U * i, out[i].re), "coefficients re bits");
      check(cell_is(r->val.array.lparray, 2U * i + 1U, out[i].im), "coefficients im bits");
    }
  }
  check(is_err(udf(0.5, 0.0, 0.0, 0.1, 0.0), xlerrNum), "coefficients n 0 is #NUM!");
  check(is_err(udf(0.5, 0.0, 8.0, 0.0, 0.0), xlerrNum), "coefficients dln 0 is #NUM!");
}

static size_t count_lines(const char *path) {
  FILE *file = fopen(path, "r");
  size_t lines = 0U;
  int ch = 0;
  if (file == NULL) {
    return 0U;
  }
  while ((ch = fgetc(file)) != EOF) {
    if (ch == '\n') {
      lines++;
    }
  }
  (void)fclose(file);
  return lines;
}

#define SAMPLES ((size_t)8U)

typedef XLOPER12 *(*FnMellin)(XLOPER12 *, double, double, double, double);
typedef XLOPER12 *(*FnUncert)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double);
typedef XLOPER12 *(*FnMellinU)(XLOPER12 *, XLOPER12 *, double, double, double, double, double);
typedef int32_t (*CRealFn)(const double *, size_t, double, double, double, double, double *, size_t,
                           rm_fftlog_complex *, size_t, rm_fftlog_detail *);
typedef int32_t (*CUncertFn)(const double *, size_t, const double *, size_t, double, double, double,
                             double, double *, size_t, double *, size_t, rm_fftlog_complex *, size_t,
                             rm_fftlog_detail *);
typedef int32_t (*CScratchFn)(size_t, size_t *, rm_fftlog_detail *);

static const double k_samples[SAMPLES] = {1.0, 2.0, 3.5, 4.0, 3.0, 2.5, 1.5, 0.5};
static const double k_sigmas[SAMPLES] = {0.1, 0.1, 0.2, 0.1, 0.1, 0.3, 0.1, 0.1};
static const double k_params[4] = {0.5, 0.1, 0.0, 0.0};

/* A one-column array operand over the values (cells is storage of n items). */
static void make_multi(XLOPER12 *cells, XLOPER12 *multi, const double *values, size_t n) {
  for (size_t i = 0U; i < n; i++) {
    cells[i].xltype = xltypeNum;
    cells[i].val.num = values[i];
  }
  multi->xltype = xltypeMulti;
  multi->val.array.lparray = cells;
  multi->val.array.rows = (int32_t)n;
  multi->val.array.columns = 1;
}

static int column_is(const XLOPER12 *r, const double *want, size_t n) {
  if (r->xltype != xltypeMulti || r->val.array.columns != 1 || (size_t)r->val.array.rows != n) {
    return 0;
  }
  for (size_t i = 0U; i < n; i++) {
    if (!cell_is(r->val.array.lparray, i, want[i])) {
      return 0;
    }
  }
  return 1;
}

static size_t scratch_for(CScratchFn fn) {
  rm_fftlog_detail detail;
  size_t length = 0U;
  memset(&detail, 0, sizeof detail);
  return fn(SAMPLES, &length, &detail) == RM_FFTLOG_OK ? length : 0U;
}

static void check_reciprocal_center(HMODULE xll) {
  Fn2 udf = NULL;
  rm_fftlog_detail detail;
  double want = 0.0;
  memset(&detail, 0, sizeof detail);
  find_fn(xll, "xll_reciprocal_center", (void *)&udf);
  check(udf != NULL, "xll_reciprocal_center found");
  if (udf == NULL) {
    return;
  }
  check(rm_fftlog_reciprocal_center(2.0, 0.25, &want, &detail) == RM_FFTLOG_OK, "C reciprocal_center ok");
  check(is_num(udf(2.0, 0.25), want), "reciprocal_center bits");
  check(is_err(udf(-1.0, 0.25), xlerrNum), "reciprocal_center center < 0 is #NUM!");
}

static void check_scratch_lens(HMODULE xll) {
  static const struct {
    const char *name;
    CScratchFn fn;
  } rows[] = {{"xll_fht_scratch_len", rm_fftlog_fht_scratch_len},
              {"xll_mellin_scratch_len", rm_fftlog_mellin_scratch_len},
              {"xll_fht_u_scratch_len", rm_fftlog_fht_u_scratch_len}};
  for (size_t i = 0U; i < sizeof rows / sizeof rows[0]; i++) {
    Fn1 udf = NULL;
    const double want = (double)scratch_for(rows[i].fn);
    find_fn(xll, rows[i].name, (void *)&udf);
    check(udf != NULL, rows[i].name);
    if (udf != NULL) {
      check(want > 0.0, "C scratch_len ok");
      check(is_num(udf((double)SAMPLES), want), "scratch_len bits");
      check(is_err(udf(0.0), xlerrNum), "scratch_len n 0 is #NUM!");
      check(is_err(udf(-1.0), xlerrNum), "scratch_len n < 0 is #NUM!");
    }
  }
}

static void check_real_transforms(HMODULE xll) {
  static const struct {
    const char *name;
    CRealFn fn;
  } rows[] = {{"xll_fht", rm_fftlog_fht},
              {"xll_ifht", rm_fftlog_ifht},
              {"xll_spherical_bessel", rm_fftlog_spherical_bessel},
              {"xll_ispherical_bessel", rm_fftlog_ispherical_bessel}};
  XLOPER12 cells[SAMPLES];
  XLOPER12 multi;
  const size_t length = scratch_for(rm_fftlog_fht_scratch_len);
  const double len = (double)length;
  make_multi(cells, &multi, k_samples, SAMPLES);
  for (size_t i = 0U; i < sizeof rows / sizeof rows[0]; i++) {
    ReplayFht udf = NULL;
    double want[SAMPLES] = {0.0};
    rm_fftlog_complex scratch[32];
    rm_fftlog_detail detail;
    memset(&detail, 0, sizeof detail);
    memset(scratch, 0, sizeof scratch);
    find_fn(xll, rows[i].name, (void *)&udf);
    check(udf != NULL, rows[i].name);
    if (udf == NULL || length > 32U) {
      continue;
    }
    check(rows[i].fn(k_samples, SAMPLES, 0.5, 0.1, 0.0, 0.0, want, SAMPLES, scratch, length, &detail) ==
              RM_FFTLOG_OK,
          "C real transform ok");
    check(column_is(udf(&multi, 0.5, 0.1, 0.0, 0.0, (double)SAMPLES, len), want, SAMPLES),
          "real transform bits");
    check(is_err(udf(&multi, 0.5, 0.1, 0.0, 0.0, 7.0, len), xlerrValue),
          "real transform with a wrong out length is #VALUE!");
    check(is_err(udf(&multi, 0.5, 0.0, 0.0, 0.0, (double)SAMPLES, len), xlerrNum),
          "real transform dln 0 is #NUM!");
    set_cell_type(&cells[1], xltypeErr);
    check(is_err(udf(&multi, 0.5, 0.1, 0.0, 0.0, (double)SAMPLES, len), xlerrValue),
          "real transform with a bad cell is #VALUE!");
    set_cell_type(&cells[1], xltypeNum);
  }
}

static void check_mellin_pair(HMODULE xll) {
  FnMellin forward = NULL;
  FnMellin inverse = NULL;
  XLOPER12 cells[SAMPLES];
  XLOPER12 multi;
  XLOPER12 back_cells[2U * SAMPLES];
  XLOPER12 back;
  rm_fftlog_complex out[SAMPLES];
  rm_fftlog_complex scratch[32];
  double flat[2U * SAMPLES];
  double want[SAMPLES] = {0.0};
  rm_fftlog_detail detail;
  const size_t length = scratch_for(rm_fftlog_mellin_scratch_len);
  memset(&detail, 0, sizeof detail);
  memset(out, 0, sizeof out);
  memset(scratch, 0, sizeof scratch);
  find_fn(xll, "xll_mellin", (void *)&forward);
  find_fn(xll, "xll_inverse_mellin", (void *)&inverse);
  check(forward != NULL && inverse != NULL, "xll_mellin and xll_inverse_mellin found");
  if (forward == NULL || inverse == NULL || length > 32U) {
    return;
  }
  make_multi(cells, &multi, k_samples, SAMPLES);
  check(rm_fftlog_mellin(k_samples, SAMPLES, 0.1, 0.0, out, SAMPLES, scratch, length, &detail) == RM_FFTLOG_OK,
        "C mellin ok");
  for (size_t i = 0U; i < SAMPLES; i++) {
    flat[2U * i] = out[i].re;
    flat[2U * i + 1U] = out[i].im;
  }
  check(column_is(forward(&multi, 0.1, 0.0, (double)SAMPLES, (double)length), flat, 2U * SAMPLES),
        "mellin bits");
  check(is_err(forward(&multi, 0.0, 0.0, (double)SAMPLES, (double)length), xlerrNum), "mellin dln 0 is #NUM!");
  make_multi(back_cells, &back, flat, 2U * SAMPLES);
  check(rm_fftlog_inverse_mellin(out, SAMPLES, 0.1, 0.0, want, SAMPLES, scratch, length, &detail) == RM_FFTLOG_OK,
        "C inverse_mellin ok");
  check(column_is(inverse(&back, 0.1, 0.0, (double)SAMPLES, (double)length), want, SAMPLES),
        "inverse_mellin bits");
  back.val.array.rows = 15;
  check(is_err(inverse(&back, 0.1, 0.0, (double)SAMPLES, (double)length), xlerrValue),
        "inverse_mellin with an odd item count is #VALUE!");
}

static void check_uncertainty(HMODULE xll) {
  static const struct {
    const char *name;
    CUncertFn fn;
  } rows[] = {{"xll_fht_u", rm_fftlog_fht_u},
              {"xll_ifht_u", rm_fftlog_ifht_u},
              {"xll_spherical_bessel_u", rm_fftlog_spherical_bessel_u},
              {"xll_ispherical_bessel_u", rm_fftlog_ispherical_bessel_u}};
  XLOPER12 cells[SAMPLES];
  XLOPER12 sigma_cells[SAMPLES];
  XLOPER12 param_cells[4];
  XLOPER12 a;
  XLOPER12 sigma;
  XLOPER12 params;
  const size_t length = scratch_for(rm_fftlog_fht_u_scratch_len);
  const double len = (double)length;
  const double n = (double)SAMPLES;
  make_multi(cells, &a, k_samples, SAMPLES);
  make_multi(sigma_cells, &sigma, k_sigmas, SAMPLES);
  make_multi(param_cells, &params, k_params, 4U);
  for (size_t i = 0U; i < sizeof rows / sizeof rows[0]; i++) {
    FnUncert udf = NULL;
    double want[2U * SAMPLES] = {0.0};
    rm_fftlog_complex scratch[48];
    rm_fftlog_detail detail;
    memset(&detail, 0, sizeof detail);
    memset(scratch, 0, sizeof scratch);
    find_fn(xll, rows[i].name, (void *)&udf);
    check(udf != NULL, rows[i].name);
    if (udf == NULL || length > 48U) {
      continue;
    }
    check(rows[i].fn(k_samples, SAMPLES, k_sigmas, SAMPLES, k_params[0], k_params[1], k_params[2], k_params[3],
                     want, SAMPLES, want + SAMPLES, SAMPLES, scratch, length, &detail) == RM_FFTLOG_OK,
          "C uncertainty transform ok");
    check(column_is(udf(&a, &sigma, &params, n, n, len), want, 2U * SAMPLES), "uncertainty transform bits");
    params.val.array.rows = 3;
    check(is_err(udf(&a, &sigma, &params, n, n, len), xlerrNum),
          "uncertainty transform with three parameters is #NUM!");
    params.val.array.rows = 4;
  }
}

static void check_mellin_u(HMODULE xll) {
  FnMellinU udf = NULL;
  XLOPER12 cells[SAMPLES];
  XLOPER12 sigma_cells[SAMPLES];
  XLOPER12 a;
  XLOPER12 sigma;
  rm_fftlog_complex out[SAMPLES];
  rm_fftlog_complex scratch[32];
  double want[5U * SAMPLES] = {0.0};
  rm_fftlog_detail detail;
  const size_t length = scratch_for(rm_fftlog_mellin_scratch_len);
  const double n = (double)SAMPLES;
  memset(&detail, 0, sizeof detail);
  memset(out, 0, sizeof out);
  memset(scratch, 0, sizeof scratch);
  find_fn(xll, "xll_mellin_u", (void *)&udf);
  check(udf != NULL, "xll_mellin_u found");
  if (udf == NULL || length > 32U) {
    return;
  }
  make_multi(cells, &a, k_samples, SAMPLES);
  make_multi(sigma_cells, &sigma, k_sigmas, SAMPLES);
  check(rm_fftlog_mellin_u(k_samples, SAMPLES, k_sigmas, SAMPLES, 0.1, 0.0, out, SAMPLES,
                           want + 2U * SAMPLES, 3U * SAMPLES, scratch, length, &detail) == RM_FFTLOG_OK,
        "C mellin_u ok");
  for (size_t i = 0U; i < SAMPLES; i++) {
    want[2U * i] = out[i].re;
    want[2U * i + 1U] = out[i].im;
  }
  check(column_is(udf(&a, &sigma, 0.1, 0.0, n, 3.0 * n, (double)length), want, 5U * SAMPLES), "mellin_u bits");
  check(is_err(udf(&a, &sigma, 0.1, 0.0, n, 5.0, (double)length), xlerrValue),
        "mellin_u with a short out_var is #VALUE!");
}

static void check_amplitude_phase(HMODULE xll) {
  Fn5 udf = NULL;
  rm_fftlog_detail detail;
  double want[2] = {0.0, 0.0};
  memset(&detail, 0, sizeof detail);
  find_fn(xll, "xll_amplitude_phase_std", (void *)&udf);
  check(udf != NULL, "xll_amplitude_phase_std found");
  if (udf == NULL) {
    return;
  }
  check(rm_fftlog_amplitude_phase_std(3.0, 4.0, 0.01, 0.01, 0.0, want, &detail) == RM_FFTLOG_OK,
        "C amplitude_phase_std ok");
  const XLOPER12 *r = udf(3.0, 4.0, 0.01, 0.01, 0.0);
  check(r->xltype == xltypeMulti && r->val.array.rows == 1 && r->val.array.columns == 2,
        "amplitude_phase_std is a one-row multi");
  if (r->xltype == xltypeMulti) {
    check(cell_is(r->val.array.lparray, 0U, want[0]), "amplitude bits");
    check(cell_is(r->val.array.lparray, 1U, want[1]), "phase bits");
  }
  check(is_err(udf(0.0, 0.0, 0.01, 0.01, 0.0), xlerrNum), "amplitude_phase_std at zero is #NUM!");
}

int main(int argc, char **argv) {
  if (argc < 4) {
    (void)fprintf(stderr, "usage: harness <xll> <results.tsv> <fixtures>\n");
    return 2;
  }
  wchar_t wide[MAX_PATH]; // NOLINT(misc-include-cleaner): windows.h constant
  if (MultiByteToWideChar(CP_ACP, 0, argv[1], -1, wide, MAX_PATH) == 0) { // NOLINT(misc-include-cleaner): windows.h call
    (void)fprintf(stderr, "bad path\n");
    return 2;
  }
  HMODULE xll = LoadLibraryW(wide);
  if (xll == NULL) {
    (void)fprintf(stderr, "FAIL: LoadLibraryW %lu\n", (unsigned long)GetLastError()); // NOLINT(misc-include-cleaner): windows.h call
    return 1;
  }
  OpenFn open_fn = NULL;
  find_fn(xll, "xlAutoOpen", (void *)&open_fn);
  check(open_fn != NULL, "xlAutoOpen found");
  if (open_fn != NULL) {
    check(open_fn() == 1, "xlAutoOpen returns 1");
    check_registration();
    check_ln_gamma(xll);
    check_low_ringing(xll);
    check_log_grid(xll);
    check_coefficients(xll);
    check_reciprocal_center(xll);
    check_scratch_lens(xll);
    check_real_transforms(xll);
    check_mellin_pair(xll);
    check_uncertainty(xll);
    check_mellin_u(xll);
    check_amplitude_phase(xll);
    check_scope();
    check_docs(xll);
    replay_run(xll, argv[2]);
  }
  (void)printf("fixture result rows: %lu\n", (unsigned long)count_lines(argv[2]));
  (void)printf("harness: %d checks, %d failures\n", g_checks, g_failures);
  return g_failures == 0 ? 0 : 1;
}
