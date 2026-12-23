# Wrappers over the C library. Each C error becomes an R error (class "ricemathfftlog_error").

.real <- function(x) if (is.numeric(x) && !is.object(x)) as.double(x) else x
.vec <- function(x) if (is.numeric(x) && !is.object(x)) as.double(x) else x
.sd <- function(x) if (is.null(x)) NULL else .vec(x)

#' Natural log of the complex gamma function.
#' @param z One complex number. It must not be 0, -1, -2, ...
#' @return One complex number.
#' @export
ln_gamma <- function(z) .Call(C_ln_gamma, z)

#' Build a complex number from its real and imaginary parts.
#' @export
new_complex <- function(re, im) .Call(C_new, .real(re), .real(im))

#' Centre of the reciprocal grid. `center` is above 0; `offset` is in ln units.
#' @export
reciprocal_center <- function(center, offset) .Call(C_binary, 2L, .real(center), .real(offset))

#' Low-ringing offset in ln units, near `initial`.
#' @export
low_ringing_offset <- function(mu, bias, dln, initial)
  .Call(C_low_ringing_offset, .real(mu), .real(bias), .real(dln), .real(initial))

#' Number of complex scratch items of `fht` for `n` points. The package manages buffers.
#' @export
fht_scratch_len <- function(n) .Call(C_scratch_len, 0L, .real(n))

#' Number of complex scratch items of the transforms with uncertainty.
#' @export
fht_u_scratch_len <- function(n) .Call(C_scratch_len, 1L, .real(n))

#' Number of complex scratch items of the Mellin transforms.
#' @export
mellin_scratch_len <- function(n) .Call(C_scratch_len, 2L, .real(n))

#' Convert a number to the float type of the library (identity for f64).
#' @export
from_f64 <- function(v) .Call(C_unary, 0L, .real(v))

#' Convert a library float to an R number (identity for f64).
#' @export
to_f64 <- function(v) .Call(C_unary, 1L, .real(v))

#' Natural logarithm of `v`, computed in the same way on every platform.
#' @export
ln_f <- function(v) .Call(C_unary, 2L, .real(v))

#' TRUE when `v` is neither infinite nor NaN.
#' @export
is_finite_f <- function(v) .Call(C_unary, 3L, .real(v))

#' Angle in radians of the point (`x`, `v`).
#' @export
atan2_f <- function(v, x) .Call(C_binary, 0L, .real(v), .real(x))

#' Length of the vector (`v`, `y`).
#' @export
hypot_f <- function(v, y) .Call(C_binary, 1L, .real(v), .real(y))

#' Grid of `n` points around `center`; `dln` is the step in ln units.
#' @export
log_grid <- function(center, dln, n) .Call(C_log_grid, .real(center), .real(dln), .real(n))

#' The `n %/% 2 + 1` complex coefficients of the transform.
#' @export
coefficients <- function(mu, bias, n, dln, offset)
  .Call(C_coefficients, .real(mu), .real(bias), .real(n), .real(dln), .real(offset))

.transform <- function(id, a, mu, dln, offset, bias, std_dev)
  .Call(C_transform, id, .vec(a), .real(mu), .real(dln), .real(offset), .real(bias), .sd(std_dev))

#' Forward Hankel transform of the samples `a` on a log grid.
#' With `std_dev` (one value or one per sample) the result is a list `values`, `std_dev`.
#' @export
fht <- function(a, mu, dln, offset, bias, std_dev = NULL) {
  r <- .transform(0L, a, mu, dln, offset, bias, std_dev)
  if (is.null(std_dev)) r else list(values = r[[1]], std_dev = r[[2]])
}

#' Inverse of `fht` with the same parameters.
#' @export
ifht <- function(a, mu, dln, offset, bias, std_dev = NULL) {
  r <- .transform(1L, a, mu, dln, offset, bias, std_dev)
  if (is.null(std_dev)) r else list(values = r[[1]], std_dev = r[[2]])
}

#' Spherical Bessel transform of order `l`.
#' @export
spherical_bessel <- function(a, l, dln, offset, bias, std_dev = NULL) {
  r <- .transform(2L, a, l, dln, offset, bias, std_dev)
  if (is.null(std_dev)) r else list(values = r[[1]], std_dev = r[[2]])
}

#' Inverse spherical Bessel transform.
#' @export
ispherical_bessel <- function(a, l, dln, offset, bias, std_dev = NULL) {
  r <- .transform(3L, a, l, dln, offset, bias, std_dev)
  if (is.null(std_dev)) r else list(values = r[[1]], std_dev = r[[2]])
}

#' Mellin sum of real samples. With `std_dev` the result is a list `values` and
#' `variance`, a matrix with columns var_re, var_im and cov.
#' @export
mellin <- function(a, dln, c, std_dev = NULL) {
  r <- .Call(C_mellin, .vec(a), .real(dln), .real(c), .sd(std_dev))
  if (is.null(std_dev)) r else list(values = r[[1]], variance = `colnames<-`(r[[2]], c("var_re", "var_im", "cov")))
}

#' Inverse Mellin sum of complex samples; returns real samples.
#' @export
inverse_mellin <- function(a, dln, c) .Call(C_inverse_mellin, a, .real(dln), .real(c))

#' Uncertainty of amplitude and phase (radians) of a complex value.
#' @export
amplitude_phase_std <- function(re, im, var_re, var_im, cov)
  .Call(C_amplitude_phase_std, .real(re), .real(im), .real(var_re), .real(var_im), .real(cov))

#' Integral of f(x) J_nu(k x) x dx by the rule of Ogata.
#' @param f A function of one number; it must return finite numbers.
#' @return A list `value`, `error` (truncation error estimate).
#' @export
hankel_ogata <- function(f, nu, k, n, h) {
  nodes <- .Call(C_ogata_nodes, .real(nu), .real(k), .real(n), .real(h))
  samples <- as.double(vapply(nodes, f, numeric(1)))
  r <- .Call(C_ogata, samples, .real(nu), .real(k), .real(n), .real(h))
  list(value = r[1], error = r[2])
}
