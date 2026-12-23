/* .Call wrappers over the C library of capi/. An error of the library becomes an R error. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <string.h>
#include "ricemath_fftlog.h"

#define MAX_POINTS ((R_xlen_t)1 << 28)

static double dummy_real[1];
static rm_fftlog_complex dummy_cplx[1];

static const char *kind_name(int32_t k)
{
  switch (k) {
  case RM_FFTLOG_INVALID: return "invalid-input";
  case RM_FFTLOG_LENGTH: return "length";
  case RM_FFTLOG_OVERFLOW: return "overflow";
  case RM_FFTLOG_NULL: return "null";
  default: return "internal";
  }
}

static void check(int32_t st, const rm_fftlog_detail *d)
{
  char arg[33], why[81];
  if (st == RM_FFTLOG_OK) return;
  memcpy(arg, d->argument, 32); arg[32] = '\0';
  memcpy(why, d->reason, 80); why[80] = '\0';
  Rf_error("ricemathfftlog: %s: %s: %s", kind_name(d->kind), arg, why);
}

static double num(SEXP x, const char *name)
{
  if (!(Rf_isReal(x) || Rf_isInteger(x)) || XLENGTH(x) != 1)
    Rf_error("ricemathfftlog: invalid-input: %s: must be one real number", name);
  return Rf_asReal(x);
}

static R_xlen_t count(SEXP x, const char *name)
{
  double v = num(x, name);
  if (!(v >= 0) || v != (double)(R_xlen_t)v)
    Rf_error("ricemathfftlog: invalid-input: %s: must be a whole number, zero or more", name);
  if (v > (double)MAX_POINTS)
    Rf_error("ricemathfftlog: overflow: %s: too many points for one call", name);
  return (R_xlen_t)v;
}

static const double *reals(SEXP x, const char *name, R_xlen_t *n)
{
  if (!Rf_isReal(x))
    Rf_error("ricemathfftlog: invalid-input: %s: must be a numeric vector", name);
  *n = XLENGTH(x);
  if (*n > MAX_POINTS)
    Rf_error("ricemathfftlog: overflow: %s: too many points for one call", name);
  return *n ? REAL(x) : dummy_real;
}

static const rm_fftlog_complex *cplx(SEXP x, const char *name, R_xlen_t *n)
{
  if (TYPEOF(x) != CPLXSXP)
    Rf_error("ricemathfftlog: invalid-input: %s: must be a complex vector", name);
  *n = XLENGTH(x);
  if (*n > MAX_POINTS)
    Rf_error("ricemathfftlog: overflow: %s: too many points for one call", name);
  return *n ? (const rm_fftlog_complex *)COMPLEX(x) : dummy_cplx;
}

static SEXP real_vec(const double *p, R_xlen_t n)
{
  SEXP r = PROTECT(Rf_allocVector(REALSXP, n));
  if (n) memcpy(REAL(r), p, (size_t)n * sizeof(double));
  UNPROTECT(1);
  return r;
}

static SEXP one_complex(rm_fftlog_complex z)
{
  SEXP r = PROTECT(Rf_allocVector(CPLXSXP, 1));
  COMPLEX(r)[0].r = z.re; COMPLEX(r)[0].i = z.im;
  UNPROTECT(1);
  return r;
}

SEXP C_unary(SEXP id, SEXP v)
{
  rm_fftlog_detail d; double out = 0; int32_t flag = 0, st;
  double x = num(v, "v");
  switch (Rf_asInteger(id)) {
  case 0: st = rm_fftlog_from_f64(x, &out, &d); break;
  case 1: st = rm_fftlog_to_f64(x, &out, &d); break;
  case 2: st = rm_fftlog_ln(x, &out, &d); break;
  default:
    st = rm_fftlog_is_finite(x, &flag, &d); check(st, &d);
    return Rf_ScalarLogical(flag != 0);
  }
  check(st, &d);
  return Rf_ScalarReal(out);
}

SEXP C_binary(SEXP id, SEXP a, SEXP b)
{
  rm_fftlog_detail d; double out = 0; int32_t st;
  switch (Rf_asInteger(id)) {
  case 0: st = rm_fftlog_atan2(num(a, "v"), num(b, "x"), &out, &d); break;
  case 1: st = rm_fftlog_hypot(num(a, "v"), num(b, "y"), &out, &d); break;
  default: st = rm_fftlog_reciprocal_center(num(a, "center"), num(b, "offset"), &out, &d); break;
  }
  check(st, &d);
  return Rf_ScalarReal(out);
}

SEXP C_new(SEXP re, SEXP im)
{
  rm_fftlog_detail d; rm_fftlog_complex out = {0, 0};
  check(rm_fftlog_new(num(re, "re"), num(im, "im"), &out, &d), &d);
  return one_complex(out);
}

SEXP C_ln_gamma(SEXP z)
{
  rm_fftlog_detail d; rm_fftlog_complex in, out = {0, 0};
  if (TYPEOF(z) != CPLXSXP && !Rf_isReal(z) && !Rf_isInteger(z)) Rf_error("ricemathfftlog: invalid-input: z: must be a complex number");
  if (XLENGTH(z) != 1) Rf_error("ricemathfftlog: invalid-input: z: must be one complex number");
  if (TYPEOF(z) == CPLXSXP) { in.re = COMPLEX(z)[0].r; in.im = COMPLEX(z)[0].i; }
  else { in.re = Rf_asReal(z); in.im = 0; }
  check(rm_fftlog_ln_gamma(in, &out, &d), &d);
  return one_complex(out);
}

SEXP C_low_ringing_offset(SEXP mu, SEXP bias, SEXP dln, SEXP initial)
{
  rm_fftlog_detail d; double out = 0;
  check(rm_fftlog_low_ringing_offset(num(mu, "mu"), num(bias, "bias"), num(dln, "dln"),
                                     num(initial, "initial"), &out, &d), &d);
  return Rf_ScalarReal(out);
}

SEXP C_scratch_len(SEXP id, SEXP n)
{
  rm_fftlog_detail d; size_t out = 0; int32_t st;
  size_t k = (size_t)count(n, "n");
  switch (Rf_asInteger(id)) {
  case 0: st = rm_fftlog_fht_scratch_len(k, &out, &d); break;
  case 1: st = rm_fftlog_fht_u_scratch_len(k, &out, &d); break;
  default: st = rm_fftlog_mellin_scratch_len(k, &out, &d); break;
  }
  check(st, &d);
  return Rf_ScalarReal((double)out);
}

SEXP C_log_grid(SEXP center, SEXP dln, SEXP n)
{
  rm_fftlog_detail d;
  double c = num(center, "center"), s = num(dln, "dln");
  R_xlen_t k = count(n, "n");
  double *out = k ? (double *)R_alloc((size_t)k, sizeof(double)) : dummy_real;
  check(rm_fftlog_log_grid(c, s, out, (size_t)k, &d), &d);
  return real_vec(out, k);
}

SEXP C_coefficients(SEXP mu, SEXP bias, SEXP n, SEXP dln, SEXP offset)
{
  rm_fftlog_detail d;
  double m = num(mu, "mu"), b = num(bias, "bias"), s = num(dln, "dln"), o = num(offset, "offset");
  R_xlen_t k = count(n, "n"), items = k / 2 + 1;
  SEXP r = PROTECT(Rf_allocVector(CPLXSXP, items));
  rm_fftlog_complex *work = (rm_fftlog_complex *)R_alloc((size_t)items, sizeof(rm_fftlog_complex));
  check(rm_fftlog_coefficients(m, b, (size_t)k, s, o, (rm_fftlog_complex *)COMPLEX(r),
                               (size_t)items, work, (size_t)items, &d), &d);
  UNPROTECT(1);
  return r;
}

/* sigma: NULL or a numeric vector of length 1 or n, finite and not negative. */
static const double *sigma_of(SEXP s, R_xlen_t n, R_xlen_t *len)
{
  const double *p = reals(s, "std_dev", len);
  if (*len != 1 && *len != n)
    Rf_error("ricemathfftlog: length: std_dev: needs one value or one per sample");
  for (R_xlen_t i = 0; i < *len; i++)
    if (!R_FINITE(p[i]) || p[i] < 0)
      Rf_error("ricemathfftlog: invalid-input: std_dev: must be finite and not negative");
  return p;
}

SEXP C_transform(SEXP id, SEXP a, SEXP mu, SEXP dln, SEXP offset, SEXP bias, SEXP sd)
{
  rm_fftlog_detail d; R_xlen_t n, slen = 0; size_t scr = 0; int32_t st;
  int which = Rf_asInteger(id), unc = !Rf_isNull(sd);
  const double *in = reals(a, "a", &n);
  double m = num(mu, "mu"), s = num(dln, "dln"), o = num(offset, "offset"), b = num(bias, "bias");
  const double *sig = unc ? sigma_of(sd, n, &slen) : dummy_real;
  if (n) check(unc ? rm_fftlog_fht_u_scratch_len((size_t)n, &scr, &d)
                   : rm_fftlog_fht_scratch_len((size_t)n, &scr, &d), &d);
  rm_fftlog_complex *work = scr ? (rm_fftlog_complex *)R_alloc(scr, sizeof(rm_fftlog_complex)) : dummy_cplx;
  SEXP r = PROTECT(Rf_allocVector(REALSXP, n));
  double *out = n ? REAL(r) : dummy_real;
  if (!unc) {
    switch (which) {
    case 0: st = rm_fftlog_fht(in, (size_t)n, m, s, o, b, out, (size_t)n, work, scr, &d); break;
    case 1: st = rm_fftlog_ifht(in, (size_t)n, m, s, o, b, out, (size_t)n, work, scr, &d); break;
    case 2: st = rm_fftlog_spherical_bessel(in, (size_t)n, m, s, o, b, out, (size_t)n, work, scr, &d); break;
    default: st = rm_fftlog_ispherical_bessel(in, (size_t)n, m, s, o, b, out, (size_t)n, work, scr, &d); break;
    }
    check(st, &d);
    UNPROTECT(1);
    return r;
  }
  SEXP e = PROTECT(Rf_allocVector(REALSXP, n));
  double *oe = n ? REAL(e) : dummy_real;
  switch (which) {
  case 0: st = rm_fftlog_fht_u(in, (size_t)n, sig, (size_t)slen, m, s, o, b, out, (size_t)n, oe, (size_t)n, work, scr, &d); break;
  case 1: st = rm_fftlog_ifht_u(in, (size_t)n, sig, (size_t)slen, m, s, o, b, out, (size_t)n, oe, (size_t)n, work, scr, &d); break;
  case 2: st = rm_fftlog_spherical_bessel_u(in, (size_t)n, sig, (size_t)slen, m, s, o, b, out, (size_t)n, oe, (size_t)n, work, scr, &d); break;
  default: st = rm_fftlog_ispherical_bessel_u(in, (size_t)n, sig, (size_t)slen, m, s, o, b, out, (size_t)n, oe, (size_t)n, work, scr, &d); break;
  }
  check(st, &d);
  SEXP res = PROTECT(Rf_allocVector(VECSXP, 2));
  SET_VECTOR_ELT(res, 0, r);
  SET_VECTOR_ELT(res, 1, e);
  UNPROTECT(3);
  return res;
}

SEXP C_mellin(SEXP a, SEXP dln, SEXP c, SEXP sd)
{
  rm_fftlog_detail d; R_xlen_t n, slen = 0; size_t scr = 0;
  const double *in = reals(a, "a", &n);
  double s = num(dln, "dln"), cc = num(c, "c");
  int unc = !Rf_isNull(sd);
  const double *sig = unc ? sigma_of(sd, n, &slen) : dummy_real;
  if (n) check(rm_fftlog_mellin_scratch_len((size_t)n, &scr, &d), &d);
  rm_fftlog_complex *work = scr ? (rm_fftlog_complex *)R_alloc(scr, sizeof(rm_fftlog_complex)) : dummy_cplx;
  SEXP r = PROTECT(Rf_allocVector(CPLXSXP, n));
  rm_fftlog_complex *out = n ? (rm_fftlog_complex *)COMPLEX(r) : dummy_cplx;
  if (!unc) {
    check(rm_fftlog_mellin(in, (size_t)n, s, cc, out, (size_t)n, work, scr, &d), &d);
    UNPROTECT(1);
    return r;
  }
  R_xlen_t vn = 3 * n;
  double *var = vn ? (double *)R_alloc((size_t)vn, sizeof(double)) : dummy_real;
  check(rm_fftlog_mellin_u(in, (size_t)n, sig, (size_t)slen, s, cc, out, (size_t)n, var, (size_t)vn, work, scr, &d), &d);
  SEXP m = PROTECT(Rf_allocMatrix(REALSXP, (int)n, 3));
  for (R_xlen_t i = 0; i < n; i++)
    for (int j = 0; j < 3; j++) REAL(m)[i + j * n] = var[3 * i + j];
  SEXP res = PROTECT(Rf_allocVector(VECSXP, 2));
  SET_VECTOR_ELT(res, 0, r);
  SET_VECTOR_ELT(res, 1, m);
  UNPROTECT(3);
  return res;
}

SEXP C_inverse_mellin(SEXP a, SEXP dln, SEXP c)
{
  rm_fftlog_detail d; R_xlen_t n; size_t scr = 0;
  const rm_fftlog_complex *in = cplx(a, "a", &n);
  double s = num(dln, "dln"), cc = num(c, "c");
  if (n) check(rm_fftlog_mellin_scratch_len((size_t)n, &scr, &d), &d);
  rm_fftlog_complex *work = scr ? (rm_fftlog_complex *)R_alloc(scr, sizeof(rm_fftlog_complex)) : dummy_cplx;
  SEXP r = PROTECT(Rf_allocVector(REALSXP, n));
  check(rm_fftlog_inverse_mellin(in, (size_t)n, s, cc, n ? REAL(r) : dummy_real, (size_t)n, work, scr, &d), &d);
  UNPROTECT(1);
  return r;
}

SEXP C_amplitude_phase_std(SEXP re, SEXP im, SEXP vre, SEXP vim, SEXP cov)
{
  rm_fftlog_detail d; double out[2] = {0, 0};
  check(rm_fftlog_amplitude_phase_std(num(re, "re"), num(im, "im"), num(vre, "var_re"),
                                      num(vim, "var_im"), num(cov, "cov"), out, &d), &d);
  return real_vec(out, 2);
}

static int32_t nu_of(SEXP nu)
{
  double v = num(nu, "nu");
  if (v != (double)(int32_t)(v > 2147483647.0 || v < -2147483648.0 ? 0.5 : v))
    Rf_error("ricemathfftlog: invalid-input: nu: must fit in a signed 32-bit integer");
  return (int32_t)v;
}

SEXP C_ogata_nodes(SEXP nu, SEXP k, SEXP n, SEXP h)
{
  rm_fftlog_detail d;
  int32_t v = nu_of(nu);
  double kk = num(k, "k"), hh = num(h, "h");
  R_xlen_t cnt = count(n, "n");
  double *out = cnt ? (double *)R_alloc((size_t)cnt, sizeof(double)) : dummy_real;
  check(rm_fftlog_hankel_ogata_nodes(v, kk, (size_t)cnt, hh, out, (size_t)cnt, &d), &d);
  return real_vec(out, cnt);
}

SEXP C_ogata(SEXP samples, SEXP nu, SEXP k, SEXP n, SEXP h)
{
  rm_fftlog_detail d; double out[2] = {0, 0}; R_xlen_t len;
  const double *in = reals(samples, "f", &len);
  int32_t v = nu_of(nu);
  double kk = num(k, "k"), hh = num(h, "h");
  R_xlen_t cnt = count(n, "n");
  check(rm_fftlog_hankel_ogata(in, (size_t)len, v, kk, (size_t)cnt, hh, out, 2, &d), &d);
  return real_vec(out, 2);
}

static const R_CallMethodDef calls[] = {
  {"C_unary", (DL_FUNC)&C_unary, 2}, {"C_binary", (DL_FUNC)&C_binary, 3},
  {"C_new", (DL_FUNC)&C_new, 2}, {"C_ln_gamma", (DL_FUNC)&C_ln_gamma, 1},
  {"C_low_ringing_offset", (DL_FUNC)&C_low_ringing_offset, 4},
  {"C_scratch_len", (DL_FUNC)&C_scratch_len, 2}, {"C_log_grid", (DL_FUNC)&C_log_grid, 3},
  {"C_coefficients", (DL_FUNC)&C_coefficients, 5}, {"C_transform", (DL_FUNC)&C_transform, 7},
  {"C_mellin", (DL_FUNC)&C_mellin, 4}, {"C_inverse_mellin", (DL_FUNC)&C_inverse_mellin, 3},
  {"C_amplitude_phase_std", (DL_FUNC)&C_amplitude_phase_std, 5},
  {"C_ogata_nodes", (DL_FUNC)&C_ogata_nodes, 4}, {"C_ogata", (DL_FUNC)&C_ogata, 5},
  {NULL, NULL, 0}
};

void R_init_ricemathfftlog(DllInfo *info)
{
  R_registerRoutines(info, NULL, calls, NULL, NULL);
  R_useDynamicSymbols(info, FALSE);
}
