\name{mellin}
\alias{mellin}
\alias{inverse_mellin}
\alias{amplitude_phase_std}
\alias{hankel_ogata}
\title{Mellin transform, uncertainty helper and the rule of Ogata}
\usage{
mellin(a, dln, c, std_dev = NULL)
inverse_mellin(a, dln, c)
amplitude_phase_std(re, im, var_re, var_im, cov)
hankel_ogata(f, nu, k, n, h)
}
\arguments{
\item{a}{Real samples (complex for \code{inverse_mellin}).}
\item{dln}{Grid step in ln units.}
\item{c}{Real part of the Mellin variable.}
\item{std_dev}{Optional standard uncertainty of the samples.}
\item{re, im, var_re, var_im, cov}{A complex value and its covariance triple.}
\item{f}{A function of one number.}
\item{nu}{Integer order.}
\item{k}{Wave number, above 0.}
\item{n}{Number of terms.}
\item{h}{Step, above 0.}
}
\value{
Complex values (\code{mellin}), real values (\code{inverse_mellin}),
\code{c(amplitude_std, phase_std)} or a list \code{value}, \code{error}.
}
\examples{
mellin(c(1, 2, 3), 0.5, 0)
}
