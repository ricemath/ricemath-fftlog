\name{fht}
\alias{fht}
\alias{ifht}
\alias{spherical_bessel}
\alias{ispherical_bessel}
\title{Hankel and spherical Bessel transforms}
\usage{
fht(a, mu, dln, offset, bias, std_dev = NULL)
ifht(a, mu, dln, offset, bias, std_dev = NULL)
spherical_bessel(a, l, dln, offset, bias, std_dev = NULL)
ispherical_bessel(a, l, dln, offset, bias, std_dev = NULL)
}
\arguments{
\item{a}{Real samples on a log grid.}
\item{mu, l}{Order of the transform.}
\item{dln}{Grid step in ln units. It is above 0.}
\item{offset}{Grid offset in ln units.}
\item{bias}{Power-law bias.}
\item{std_dev}{Optional. One standard uncertainty, or one per sample, in sample units.}
}
\value{
A numeric vector. With \code{std_dev}, a list with \code{values} and \code{std_dev}.
}
\examples{
fht(c(1, 2, 3, 4), 0, 0.25, 0, 0)
}
