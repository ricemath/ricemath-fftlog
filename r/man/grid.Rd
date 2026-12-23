\name{log_grid}
\alias{log_grid}
\alias{reciprocal_center}
\alias{low_ringing_offset}
\alias{coefficients}
\alias{ln_gamma}
\alias{fht_scratch_len}
\alias{fht_u_scratch_len}
\alias{mellin_scratch_len}
\alias{new_complex}
\alias{from_f64}
\alias{to_f64}
\alias{ln_f}
\alias{is_finite_f}
\alias{atan2_f}
\alias{hypot_f}
\title{Grids, coefficients, gamma function and helpers}
\usage{
log_grid(center, dln, n)
reciprocal_center(center, offset)
low_ringing_offset(mu, bias, dln, initial)
coefficients(mu, bias, n, dln, offset)
ln_gamma(z)
fht_scratch_len(n)
fht_u_scratch_len(n)
mellin_scratch_len(n)
new_complex(re, im)
from_f64(v)
to_f64(v)
ln_f(v)
is_finite_f(v)
atan2_f(v, x)
hypot_f(v, y)
}
\arguments{
\item{center}{Centre of the grid, above 0.}
\item{dln, offset, initial}{Values in ln units.}
\item{mu, bias}{Order and power-law bias.}
\item{n}{Number of points.}
\item{z}{A complex number.}
\item{re, im, v, x, y}{Real numbers.}
}
\value{
Numbers, a numeric vector or a complex vector.
}
\examples{
log_grid(1, 0.5, 3)
}
