# Replays tests/fixtures/values.tsv of the repository, then checks errors and uncertainty.
library(ricemathfftlog)

find_fixture <- function() {
  d <- normalizePath(getwd())
  for (i in 1:8) {
    p <- file.path(d, "tests", "fixtures", "values.tsv")
    if (file.exists(p)) return(p)
    d <- dirname(d)
  }
  stop("fixture file not found")
}
lst <- function(s) as.numeric(strsplit(s, ",", fixed = TRUE)[[1]])
flat <- function(z) as.vector(rbind(Re(z), Im(z)))
eps <- .Machine$double.eps

test_that("fixtures match the C library", {
  lines <- readLines(find_fixture())[-(1:2)]
  lines <- lines[nzchar(lines)]
  counts <- list()
  for (line in lines) {
    f <- strsplit(line, "\t", fixed = TRUE)[[1]]
    fn <- f[1]; a <- strsplit(f[2], ";", fixed = TRUE)[[1]]
    scale <- if (length(f) >= 5 && nzchar(f[5])) as.numeric(f[5]) else 1
    want <- if (length(f) >= 4 && nzchar(f[4])) lst(f[4]) else numeric(0)
    counts[[fn]] <- (if (is.null(counts[[fn]])) 0 else counts[[fn]]) + 1
    got <- switch(fn,
      ln_gamma = flat(ln_gamma(complex(real = as.numeric(a[1]), imaginary = as.numeric(a[2])))),
      low_ringing_offset = low_ringing_offset(as.numeric(a[1]), as.numeric(a[2]), as.numeric(a[3]), as.numeric(a[4])),
      coefficients = flat(coefficients(as.numeric(a[1]), as.numeric(a[2]), as.numeric(a[3]), as.numeric(a[4]), as.numeric(a[5]))),
      fht = fht(lst(a[5]), mu = as.numeric(a[1]), dln = as.numeric(a[3]), offset = as.numeric(a[4]), bias = as.numeric(a[2])),
      gaussian_pair = {
        data <- lst(a[3])
        out <- fht(data, mu = as.numeric(a[1]), dln = as.numeric(a[2]), offset = 0, bias = 0)
        expect_length(out, length(data))
        next
      },
      stop(paste("unknown fixture function", fn)))
    expect_length(got, length(want))
    expect_true(all(abs(got - want) <= 512 * eps * scale), info = line)
  }
  expect_equal(counts, list(ln_gamma = 72, low_ringing_offset = 18, coefficients = 36, fht = 18, gaussian_pair = 2),
               ignore_attr = TRUE)
})

test_that("grids, helpers and round trip agree with the C library", {
  x <- c(1, 2, 3, 4, 5, 6, 7, 8)
  back <- ifht(fht(x, 0.5, 0.25, 0, 0), 0.5, 0.25, 0, 0)
  expect_true(all(abs(back - x) < 1e-10))
  expect_equal(fht_scratch_len(8), 13)
  expect_equal(fht_u_scratch_len(8), 16)
  expect_equal(mellin_scratch_len(8), 8)
  g <- log_grid(2, 0.5, 5)
  expect_length(g, 5)
  expect_equal(g[3], 2, tolerance = 1e-13)
  expect_equal(new_complex(1, 2), 1 + 2i)
  expect_true(is_finite_f(1))
  expect_false(is_finite_f(Inf))
  expect_equal(hypot_f(3, 4), 5)
  expect_equal(atan2_f(0, 1), 0)
  expect_equal(ln_f(1), 0)
  expect_equal(from_f64(1.5), 1.5)
  expect_equal(to_f64(1.5), 1.5)
  expect_equal(reciprocal_center(1, 0), 1)
  expect_equal(low_ringing_offset(0, 0, 0.25, 0), 0.0320812482162669, tolerance = 1e-12)
  expect_equal(coefficients(0, 0, 8, 0.25, 0)[1], 1 + 0i)
})

test_that("spherical, Mellin and Ogata functions agree with their inverses", {
  x <- c(1, 2, 3, 4)
  sb <- spherical_bessel(x, 0, 0.25, 0, 0)
  expect_true(all(abs(ispherical_bessel(sb, 0, 0.25, 0, 0) - x) < 1e-10))
  m <- mellin(c(1, 2, 3, 4), 0.5, 0)
  expect_true(all(abs(inverse_mellin(m, 0.5, 0) - x) < 1e-10))
  o <- hankel_ogata(function(x) exp(-x * x / 2), 0, 1, 2000, 0.005)
  expect_equal(o$value, exp(-0.5), tolerance = 1e-8)
  ap <- amplitude_phase_std(3, 4, 0.01, 0.01, 0)
  expect_equal(ap, c(0.1, 0.02), tolerance = 1e-12)
})

test_that("std_dev gives the same values and uncertainties", {
  x <- c(1, 2, 3, 4, 5, 6, 7, 8)
  for (fn in list(fht, ifht, spherical_bessel, ispherical_bessel)) {
    plain <- fn(x, 0, 0.25, 0, 0)
    r <- fn(x, 0, 0.25, 0, 0, std_dev = 0.1)
    expect_identical(r$values, plain)
    expect_length(r$std_dev, 8)
    expect_true(all(r$std_dev > 0))
    zero <- fn(x, 0, 0.25, 0, 0, std_dev = 0)
    expect_true(all(zero$std_dev == 0))
    per <- fn(x, 0, 0.25, 0, 0, std_dev = rep(0.1, 8))
    expect_equal(per$std_dev, r$std_dev)
  }
  mu <- mellin(c(1, 2, 3), 0.5, 0, std_dev = 0.1)
  expect_equal(dim(mu$variance), c(3L, 3L))
  expect_equal(colnames(mu$variance), c("var_re", "var_im", "cov"))
})

test_that("input the C library rejects gives an R error and the process goes on", {
  expect_error(log_grid(-1, 0.5, 4), "center")
  expect_error(log_grid(1, 0, 4), "dln")
  expect_error(ln_gamma(0 + 0i), "z")
  expect_error(fht(numeric(0), 0, 0.1, 0, 0), "a")
  expect_error(fht(c(1, NaN, 3), 0, 0.1, 0, 0), "invalid-input")
  expect_error(fht(c(1, 2), 0, 0.1, 0, 0, std_dev = c(1, 2, 3)), "std_dev")
  expect_error(fht(c(1, 2), 0, 0.1, 0, 0, std_dev = -1), "std_dev")
  expect_error(fht("x", 0, 0.1, 0, 0), "a")
  expect_error(fht_scratch_len(1.5), "n")
  expect_error(fht_scratch_len(-1), "n")
  expect_error(fht_scratch_len(0), "n")
  expect_error(log_grid(1, 0.5, 2^40), "overflow")
  expect_error(reciprocal_center("1", 0), "center")
  expect_error(amplitude_phase_std(0, 0, 0, 0, 0), "invalid|y|re")
  expect_error(hankel_ogata(function(x) NaN, 0, 1, 10, 0.1))
  expect_error(hankel_ogata(function(x) x, 2^40, 1, 10, 0.1), "nu")
  expect_error(inverse_mellin(c(1, 2), 0.5, 0), "a")
  expect_equal(hypot_f(3, 4), 5)
})
