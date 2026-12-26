# ricemathczt

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#vb)

## What it does

This package finds which [frequencies](https://en.wikipedia.org/wiki/Frequency) a sampled signal contains. You pick the frequencies yourself. You can look at a narrow band in fine detail, or follow a spiral in the [complex plane](https://en.wikipedia.org/wiki/Complex_plane). The method is the [chirp z-transform](https://en.wikipedia.org/wiki/Chirp_Z-transform).

Each function can also tell how uncertain each result is, when the samples are uncertain. Give the optional argument `std_dev`.

## Install

You need R 4.0 or later, a C compiler, and a built copy of the C library of this repository. From the repository root:

```sh
cargo build --release --manifest-path capi/Cargo.toml
R CMD INSTALL r
```

Nothing is published in this release.

## Example

Two samples, both 1. At the frequency 0 they add up to 2. At the frequency 0.5 cycles for each sample they cancel.

```r
library(ricemathczt)
round(czt(c(1, 1), start = 0, step = 0.5, m = 2), 9)
#> [1] 2+0i 0+0i
```

With uncertainty:

```r
r <- czt(c(1, 1), start = 0, step = 0.5, m = 1, std_dev = 0.5)
r$variance
#>       re  im cov
#> [1,] 0.5 0.5   0
```

## How to read an error

A function that gets a bad input stops with an R error. It does not stop R. The error has the class `ricemathczt_error` and these fields: `status` (the number of the C library), `argument` (the name of the bad argument) and `reason` (the rule that it broke). Catch it with `tryCatch`:

```r
e <- tryCatch(czt(c(1, NA), 0, 0.5, 2), error = function(e) e)
conditionMessage(e)   # names the argument and the rule
e$argument
```

## Functions

Frequencies are in cycles for each sample, from -1 to 1, unless a function says otherwise. R numbers are doubles, so all results have 64-bit precision. `m` is the number of output points. A function with `std_dev` returns a list: `value` and `variance`. `variance` is a matrix with a row for each value and the columns `re`, `im` and `cov` (the variance of the real part, the variance of the imaginary part, and their covariance). `std_dev` is one number for all samples, or one for each sample. A complex number gives the uncertainty of the real part and of the imaginary part.

### czt(x, start, step, m, std_dev = NULL)

Finds the spectrum of a signal at frequencies that you choose, and does it fast. Use it for long inputs.
- `x`: the complex samples. At least 1. Each part must be finite.
- `start`: the first frequency, in cycles for each sample. Finite, from -1 to 1.
- `step`: the gap between two frequencies, in cycles for each sample. Finite, from -1 to 1.
- `m`: how many frequencies you get.

Result: the sum over n of `x[n]` times `e^(-2 pi i n (start + k step))`, for k from 0 to `m - 1`.

### czt_direct(x, start, step, m)

The same values by the slow sum. Use it for a short input.

### czt_scratch_len(n, m)

Says how long the work area of `czt` is, in complex items, for `n` samples and `m` outputs. The package does this for you. Result: a number, or `NA` when the size is not defined (`n` or `m` is zero, or the size does not fit).

### czt_batch(x, n, start, step, m)

Finds the spectrum of many signals of the same length in one call.
- `x`: the samples of all rows, one row after the other. Its length is a multiple of `n`.
- `n`: the samples in each row. Must be positive.

Result: `m` values for each row, in row order. Each row has the same values as one call of `czt`.

### czt_spiral(x, a, w, m)

Looks at the signal at points on a spiral, so that a decaying or growing signal shows its rate.
- `a`: the first point (a complex number).
- `w`: the step factor (a complex number). The points are `a w^-k`.

Result: the sum of `x[n]` times `z_k^-n` at each point `z_k`.

### band_frequencies(low, high, include_high, m)

Gives the frequency of each point of a band, equally spaced from `low`.
- `include_high`: TRUE if the last point must be at `high`.

Result: a vector of `m` numbers, in the unit of `low` and `high`.

### zoom_fft(x, low, high, rate, include_high, m, std_dev = NULL)

Zooms into one band of a real signal. It gives the spectrum between two frequencies with as many points as you want.
- `x`: the real samples. At least 1. Finite.
- `low`: the first frequency of the band. Finite, not negative.
- `high`: the last frequency. Greater than `low` and not above `rate`.
- `rate`: the sampling rate. Finite, positive. Same unit as `low` and `high`.
- `include_high`: TRUE if the last output must be at `high`.

Result: the sum over n of `x[n] exp(-2 pi i n f[k] / rate)`, where `f[k]` is the grid of `band_frequencies`.

### dtft_band(x, start, step, m, std_dev = NULL)

Takes the spectrum of real or complex samples on a band in cycles for each sample. Real `x` gives real `std_dev`.

### frft(x, alpha, std_dev = NULL)

Finds the spectrum with one frequency step `alpha`. At `alpha = 1/n` it gives the usual [discrete Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform).
- `alpha`: the frequency step, in cycles for each sample. Finite, from -1 to 1.

Result: `n` values, the sum over j of `x[j] exp(-2 pi i j k alpha)`.

### frft_inverse(x)

The inverse of `frft` at `alpha = 1/n`.

### amplitude_phase_u(value, variance)

Turns the uncertainty of one complex spectrum value into an uncertainty of its amplitude and of its phase.
- `value`: one complex output value. Finite.
- `variance`: a vector of three numbers: the variance of the real part, of the imaginary part, and their covariance. Finite, not negative.

Result: a named vector with `amplitude` and `phase`, the standard uncertainties. The phase uncertainty is in radians. For `10 + 0i` with variances 0.01 and 0.04, the amplitude uncertainty is 0.1 and the phase uncertainty is 0.02. It fails when the value is zero within its uncertainty.

## Release notes

- 0.1.0: first release. All functions of the C library for 64-bit numbers, with uncertainty.

## Source

The source folder: https://github.com/ricemath/ricemath-czt/tree/main/r

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
