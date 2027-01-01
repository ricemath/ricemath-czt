# Replay of tests/fixtures/values.tsv and checks of errors and uncertainty.
fixture_path <- function() {
  for (p in c("../../../tests/fixtures/values.tsv", "../../../../tests/fixtures/values.tsv",
              file.path(Sys.getenv("RICEMATH_ROOT"), "tests/fixtures/values.tsv"))) {
    if (file.exists(p)) return(p)
  }
  skip("fixtures not found")
}
pairs <- function(text) {
  v <- as.numeric(strsplit(text, ",", fixed = TRUE)[[1L]])
  if (length(v) == 0L) return(complex())
  complex(real = v[seq(1L, length(v), 2L)], imaginary = v[seq(2L, length(v), 2L)])
}
rows <- function() {
  lines <- readLines(fixture_path())
  lines <- lines[-(1:2)]
  lines <- lines[nzchar(lines)]
  lapply(strsplit(lines, "\t", fixed = TRUE), function(f) c(f, rep("", 5L - length(f)))[1:5])
}

test_that("each fixture row agrees with the oracle", {
  all_rows <- rows()
  expect_gt(length(all_rows), 90L)
  eps <- 2^-52
  for (r in all_rows) {
    a <- strsplit(r[2L], ";", fixed = TRUE)[[1L]]
    num <- function(i) as.numeric(a[i])
    if (r[1L] == "czt") {
      x <- pairs(a[4L])
      got <- czt(x, num(1L), num(2L), num(3L))
      bound <- as.numeric(r[5L]) * 32 * (length(x) + 1) * eps
      expected <- pairs(r[4L])
    } else if (r[1L] == "czt_spiral") {
      x <- pairs(a[6L])
      got <- czt_spiral(x, complex(real = num(1L), imaginary = num(2L)),
                        complex(real = num(3L), imaginary = num(4L)), num(5L))
      bound <- as.numeric(r[5L]) * 16 * length(x) * (length(got) + 1) * eps
      expected <- pairs(r[4L])
    } else if (r[1L] == "zoom_fft") {
      x <- Re(pairs(a[6L]))
      got <- zoom_fft(x, num(1L), num(2L), num(3L), num(5L) == 1, num(4L))
      bound <- as.numeric(r[5L]) * 32 * (length(x) + 1) * eps
      expected <- pairs(r[4L])
    } else {
      got <- band_frequencies(num(1L), num(2L), num(4L) == 1, num(3L))
      expected <- as.numeric(strsplit(r[4L], ",", fixed = TRUE)[[1L]])
      bound <- num(2L) * 4 * eps
    }
    expect_length(got, length(expected))
    expect_true(all(Mod(got - expected) <= bound), info = paste(r[1L], r[2L]))
  }
})

test_that("direct and fast agree, and the scratch size is the C result", {
  x <- complex(real = (0:15) %% 3, imaginary = -(0:15))
  expect_lt(max(Mod(czt_direct(x, 0, 0.0625, 16) - czt(x, 0, 0.0625, 16))), 1e-12)
  expect_equal(czt_scratch_len(5, 4), 16)
  expect_true(is.na(czt_scratch_len(0, 4)))
})

test_that("the other functions agree with the fast transform", {
  x <- complex(real = c(1, 2, 3, 4), imaginary = c(0, -1, 0.5, 2))
  expect_length(frft(x, 0.25), 4L)
  expect_lt(max(Mod(frft_inverse(frft(x, 1 / 4)) - x)), 1e-12)
  expect_lt(max(Mod(dtft_band(x, 0, 0.125, 5) - czt(x, 0, 0.125, 5))), 1e-12)
  expect_lt(max(Mod(dtft_band(Re(x), 0, 0.125, 5) - czt(Re(x), 0, 0.125, 5))), 1e-12)
  b <- czt_batch(c(x, x), 4, 0, 0.125, 5)
  expect_length(b, 10L)
  expect_lt(max(Mod(b[1:5] - czt(x, 0, 0.125, 5))), 1e-12)
  expect_equal(czt(c(1, 1), 0, 0.5, 2), c(2 + 0i, 0 + 0i))
})

test_that("std_dev gives the variance of each value", {
  r <- czt(c(1, 1), 0, 0.5, 1, std_dev = 0.5)
  expect_equal(unname(r$variance[1L, ]), c(0.5, 0.5, 0))
  expect_equal(r$value, czt(c(1, 1), 0, 0.5, 1))
  z <- zoom_fft(c(1, 0, 0, 0), 0, 1, 4, FALSE, 3, std_dev = 0.1)
  expect_equal(dim(z$variance), c(3L, 3L))
  f <- frft(c(1, 2), 0.5, std_dev = 0.1)
  expect_equal(dim(f$variance), c(2L, 3L))
  d <- dtft_band(c(1, 2), 0, 0.25, 2, std_dev = 0.1)
  expect_equal(dim(d$variance), c(2L, 3L))
  d <- dtft_band(as.complex(c(1, 2)), 0, 0.25, 2, std_dev = 0.1)
  expect_equal(dim(d$variance), c(2L, 3L))
  ap <- amplitude_phase_u(10, c(0.01, 0.04, 0))
  expect_equal(unname(round(ap, 9)), c(0.1, 0.02))
})

test_that("a rejected input gives an R error and R goes on", {
  e <- tryCatch(czt(c(1, NA), 0, 0.5, 2), error = function(e) e)
  expect_s3_class(e, "ricemathczt_error")
  expect_true(e$status != 0L)
  expect_error(czt(c(1, 1), 5, 0.5, 2), class = "ricemathczt_error")
  expect_error(czt(numeric(), 0, 0.5, 2), class = "ricemathczt_error")
  expect_error(czt(c(1, 1), 0, 0.5, -1), class = "ricemathczt_error")
  expect_error(czt("a", 0, 0.5, 1), class = "ricemathczt_error")
  expect_error(czt(c(1, 1), 0, 0.5, 1, std_dev = -1), class = "ricemathczt_error")
  expect_error(czt_batch(c(1, 1), 0, 0, 0.5, 1), class = "ricemathczt_error")
  expect_error(amplitude_phase_u(0, c(1, 1, 0)), class = "ricemathczt_error")
  expect_error(band_frequencies(NaN, 1, TRUE, 3), class = "ricemathczt_error")
  expect_equal(czt(c(1, 1), 0, 0.5, 2), c(2 + 0i, 0 + 0i))
})

# Given the independent mpmath rows of tests/sverif/generated/fresh_points.tsv, when R runs the
# variance and phase extensions, then the values, variances and phases match them.
fresh_path <- function() {
  for (p in c("../../../tests/sverif/generated/fresh_points.tsv",
              "../../../../tests/sverif/generated/fresh_points.tsv",
              file.path(Sys.getenv("RICEMATH_ROOT"), "tests/sverif/generated/fresh_points.tsv"))) {
    if (file.exists(p)) return(p)
  }
  stop("fresh points not found")
}

test_that("the extensions match the independent mpmath rows", {
  rows <- readLines(fresh_path())
  rows <- rows[nzchar(rows) & !startsWith(rows, "#") & !startsWith(rows, "function")]
  eps <- 2^-52
  variances <- 0L
  phases <- 0L
  for (line in rows) {
    f <- strsplit(line, "\t", fixed = TRUE)[[1L]]
    if (!endsWith(f[1L], "_u")) next
    want <- as.numeric(strsplit(f[3L], ",", fixed = TRUE)[[1L]])
    a <- strsplit(f[2L], ";", fixed = TRUE)[[1L]]
    scale <- max(1, as.numeric(f[5L]))
    if (f[1L] == "amplitude_phase_u") {
      p <- as.numeric(a)
      r <- amplitude_phase_u(complex(real = p[1L], imaginary = p[2L]), p[3:5])
      expect_lte(abs(r[["amplitude"]] - want[1L]), 64 * eps)
      expect_lte(abs(r[["phase"]] - want[2L]), 64 * eps)
      phases <- phases + 1L
      next
    }
    start <- as.numeric(a[1L])
    step <- as.numeric(a[2L])
    m <- as.integer(a[3L])
    x <- pairs(a[4L])
    sd <- pairs(a[5L])
    r <- switch(f[1L],
      czt_u = czt(x, start, step, m, std_dev = sd),
      frft_u = frft(x, step, std_dev = sd),
      dtft_band_u = dtft_band(x, start, step, m, std_dev = sd),
      dtft_band_real_u = dtft_band_real(Re(x), start, step, m, std_dev = Re(sd)),
      zoom_fft_u = zoom_fft(Re(x), start, start + m * step, 1, FALSE, m, std_dev = Re(sd)))
    bound <- scale * 32 * (length(x) + 1) * (m + 1) * eps
    expect_equal(length(r$value), m)
    expect_lte(max(abs(Re(r$value) - want[seq(1L, 2L * m, 2L)])), bound)
    expect_lte(max(abs(Im(r$value) - want[seq(2L, 2L * m, 2L)])), bound)
    expect_lte(max(abs(t(unname(r$variance)) - want[-seq_len(2L * m)])), bound)
    variances <- variances + 1L
  }
  expect_gte(variances, 100L)
  expect_gte(phases, 20L)
})
