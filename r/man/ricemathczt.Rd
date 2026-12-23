\name{ricemathczt}
\alias{ricemathczt}
\alias{czt}
\alias{czt_direct}
\alias{czt_scratch_len}
\alias{czt_spiral}
\alias{czt_batch}
\alias{band_frequencies}
\alias{zoom_fft}
\alias{frft}
\alias{frft_inverse}
\alias{dtft_band}
\alias{amplitude_phase_u}
\title{Chirp z-transform}
\description{
Find the spectrum of a sampled signal at frequencies that you choose.
}
\usage{
czt(x, start, step, m, std_dev = NULL)
czt_direct(x, start, step, m)
czt_scratch_len(n, m)
czt_spiral(x, a, w, m)
czt_batch(x, n, start, step, m)
band_frequencies(low, high, include_high, m)
zoom_fft(x, low, high, rate, include_high, m, std_dev = NULL)
frft(x, alpha, std_dev = NULL)
frft_inverse(x)
dtft_band(x, start, step, m, std_dev = NULL)
amplitude_phase_u(value, variance)
}
\arguments{
  \item{x}{the samples: complex, or real for \code{zoom_fft} and \code{dtft_band}.}
  \item{start, step}{first frequency and step, in cycles for each sample, from -1 to 1.}
  \item{m}{the number of output points.}
  \item{n}{the length of each row (\code{czt_batch}), or the input length (\code{czt_scratch_len}).}
  \item{a, w}{the spiral: the points are a * w^-k.}
  \item{low, high, rate}{the band and the sampling rate, in the same unit.}
  \item{include_high}{TRUE to include \code{high} in the band.}
  \item{alpha}{the fractional order.}
  \item{std_dev}{optional standard uncertainty of the samples: one value, or one for each sample.}
  \item{value, variance}{one output value, and its variance (re, im, cov).}
}
\value{
The complex values. With \code{std_dev}, a list with \code{value} and \code{variance}
(a matrix with columns re, im and cov). A rejected input gives an error of class
\code{ricemathczt_error} with the fields \code{status}, \code{argument} and \code{reason}.
}
\examples{
czt(c(1, 1), start = 0, step = 0.5, m = 2)
}
