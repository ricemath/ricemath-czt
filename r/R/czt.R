# R functions of ricemathczt. Each one calls the C library of capi/ through one .Call entry.
# An input that the library rejects gives an R error of class "ricemathczt_error", never a stop of R.

.fail <- function(status, argument, reason, call = sys.call(-1L)) {
  stop(structure(
    class = c("ricemathczt_error", "error", "condition"),
    list(message = sprintf("%s: %s", argument, reason), call = call,
         status = status, argument = argument, reason = reason)
  ))
}

.count <- function(value, name) {
  ok <- is.numeric(value) && length(value) == 1L && !is.na(value) &&
    value >= 0 && value == floor(value) && value < 2^31
  if (!ok) .fail(1L, name, "must be a whole number from 0 up to 2^31 - 1")
  as.numeric(value)
}

.numbers <- function(value, name, n) {
  ok <- is.numeric(value) && length(value) == n
  if (!ok) .fail(1L, name, sprintf("must be %d number%s", n, if (n == 1L) "" else "s"))
  as.numeric(value)
}

.samples <- function(x, name = "x", real = FALSE) {
  if (real) {
    if (!is.numeric(x)) .fail(1L, name, "must be a vector of real numbers")
    return(as.numeric(x))
  }
  if (!(is.numeric(x) || is.complex(x))) .fail(1L, name, "must be a vector of numbers")
  as.complex(x)
}

# One std_dev value is for all samples. A complex value holds the deviation of the real
# part and of the imaginary part; a real value is used for both parts.
.sigma <- function(std_dev, real) {
  if (is.null(std_dev)) return(NULL)
  if (real) {
    if (!is.numeric(std_dev)) .fail(1L, "std_dev", "must be real for real samples")
    return(as.numeric(std_dev))
  }
  if (!(is.numeric(std_dev) || is.complex(std_dev))) {
    .fail(1L, "std_dev", "must contain numbers")
  }
  if (is.complex(std_dev)) std_dev else complex(real = std_dev, imaginary = std_dev)
}

.run <- function(id, x, sd, par, m, flag = 0L, n = 0) {
  res <- .Call(C_rmczt_run, as.integer(id), x, sd, as.numeric(par), as.integer(flag),
               as.numeric(m), as.numeric(n))
  if (res[[1L]] != 0L) .fail(res[[1L]], res[[2L]], res[[3L]], call = sys.call(-1L))
  res
}

.result <- function(res, sd) {
  if (is.null(sd)) return(res[[4L]])
  variance <- res[[5L]]
  colnames(variance) <- c("re", "im", "cov")
  list(value = res[[4L]], variance = variance)
}

#' Scratch size of `czt` in complex items, or NA when it is not defined.
czt_scratch_len <- function(n, m) {
  .run(11L, complex(), NULL, c(0, 0), .count(m, "m"), n = .count(n, "n"))[[4L]]
}

#' The transform by the defining sum.
czt_direct <- function(x, start, step, m) {
  .run(1L, .samples(x), NULL, c(.numbers(start, "start", 1L), .numbers(step, "step", 1L)),
       .count(m, "m"))[[4L]]
}

#' The fast transform. With `std_dev` the result is list(value, variance).
czt <- function(x, start, step, m, std_dev = NULL) {
  sd <- .sigma(std_dev, FALSE)
  .result(.run(2L, .samples(x), sd,
               c(.numbers(start, "start", 1L), .numbers(step, "step", 1L)), .count(m, "m")), sd)
}

#' The transform on a spiral: points a * w^-k.
czt_spiral <- function(x, a, w, m) {
  a <- as.complex(a)
  w <- as.complex(w)
  if (length(a) != 1L) .fail(1L, "a", "must be one number")
  if (length(w) != 1L) .fail(1L, "w", "must be one number")
  .run(3L, .samples(x), NULL, c(Re(a), Im(a), Re(w), Im(w)), .count(m, "m"))[[4L]]
}

#' Equally spaced frequencies of a band.
band_frequencies <- function(low, high, include_high, m) {
  .run(4L, complex(), NULL, c(.numbers(low, "low", 1L), .numbers(high, "high", 1L)),
       .count(m, "m"), flag = isTRUE(include_high))[[4L]]
}

#' The transform of a real signal in a band, in the unit of `rate`.
zoom_fft <- function(x, low, high, rate, include_high, m, std_dev = NULL) {
  sd <- .sigma(std_dev, TRUE)
  par <- c(.numbers(low, "low", 1L), .numbers(high, "high", 1L), .numbers(rate, "rate", 1L))
  .result(.run(5L, .samples(x, real = TRUE), sd, par, .count(m, "m"),
               flag = isTRUE(include_high)), sd)
}

#' The fractional Fourier sum at `alpha`.
frft <- function(x, alpha, std_dev = NULL) {
  x <- .samples(x)
  sd <- .sigma(std_dev, FALSE)
  .result(.run(6L, x, sd, .numbers(alpha, "alpha", 1L), length(x)), sd)
}

#' The inverse of the fractional sum at alpha = 1/n.
frft_inverse <- function(x) {
  x <- .samples(x)
  .run(7L, x, NULL, 0, length(x))[[4L]]
}

#' The transform of real or complex samples in a band, in cycles per sample.
dtft_band <- function(x, start, step, m, std_dev = NULL) {
  real <- is.numeric(x)
  x <- .samples(x, real = real)
  sd <- .sigma(std_dev, real)
  par <- c(.numbers(start, "start", 1L), .numbers(step, "step", 1L))
  .result(.run(8L, x, sd, par, .count(m, "m")), sd)
}

#' The fast transform of rows of length `n`, one row after the other in `x`.
czt_batch <- function(x, n, start, step, m) {
  n <- .count(n, "n")
  x <- .samples(x)
  rows <- if (n == 0) 0 else length(x) %/% n
  .run(9L, x, NULL, c(.numbers(start, "start", 1L), .numbers(step, "step", 1L)),
       rows * .count(m, "m"), n = n)[[4L]]
}

#' The amplitude and the phase uncertainty of one value from its variance.
amplitude_phase_u <- function(value, variance) {
  value <- as.complex(value)
  if (length(value) != 1L) .fail(1L, "value", "must be one number")
  r <- .run(10L, .numbers(variance, "variance", 3L), NULL, c(Re(value), Im(value)), 0)[[4L]]
  c(amplitude = r[[1L]], phase = r[[2L]])
}
