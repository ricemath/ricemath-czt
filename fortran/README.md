# ricemath-czt for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#vb)

## What it does

This library finds which frequencies a sampled signal contains.
You pick the frequencies. You can zoom into a narrow band or follow a spiral.
You can also get the uncertainty of each result.
The module calls the C library through `iso_c_binding`.
Both 32-bit and 64-bit numbers are supported.

## Install

You need Rust, a C linker, gfortran and fpm on PATH.
Use a local checkout. Nothing is published in this release.
From the repository root, build the C library, then the Fortran module:

```sh
cargo build --offline --locked --release --manifest-path capi/Cargo.toml
cd fortran
fpm build --compiler gfortran --link-flag "-L$PWD/../target/release -Wl,-rpath,$PWD/../target/release"
fpm test --compiler gfortran --link-flag "-L$PWD/../target/release -Wl,-rpath,$PWD/../target/release"
fpm install --prefix "$HOME/.local" --link-flag "-L$PWD/../target/release -Wl,-rpath,$PWD/../target/release"
```

The commands above use a Unix linker.
Keep the C shared library on the library search path of your system.
The Fortran library still needs the C library when your program is linked.
For an fpm application, add a local dependency:

```toml
[dependencies]
ricemath-czt = { path = "../ricemath-czt/fortran" }
```

Use the same link flag when you build that application.
Change its path to the directory that holds the C library.
For a static link, use `libricemath_czt_capi.a` and its system libraries.
See the [C link guide](../docs/c-api.md).

## Example

Two samples, both 1. At frequency 0 they add up to 2.
At 0.5 cycles for each sample they cancel.

```fortran
program spectrum
  use ricemath_czt
  implicit none
  type(complex64) :: x(2), out(2), scratch(8)
  type(error_detail) :: detail
  integer(c_int32_t) :: status
  x = complex64(1.0_c_double, 0.0_c_double)
  status = czt(x, 0.0_c_double, 0.5_c_double, out, scratch, detail)
  if (status /= status_ok) then
    print *, 'Transform error:', status
  else
    print '(2F8.3)', out%re
  end if
end program
```

Output:

```text
   2.000  -0.000
```

The printed `-0.000` is a small round-off error.

Run this complete example with:

```sh
fpm run --example spectrum --link-flag "-L$PWD/../target/release -Wl,-rpath,$PWD/../target/release"
```

## Arrays and types

Use `use ricemath_czt` in your program.
`complex64(re, im)` and `complex32(re, im)` hold complex values in C layout.
They are records, rather than Fortran intrinsic complex numbers.
`variance64(re, im, cov)` and `variance32(re, im, cov)` hold component variances
and covariance. Variances have squared sample units.
Use `real(c_double)` or `real(c_float)` for real arrays and scalar inputs.
Each generic function selects the precision from its arguments.
Use `integer(c_size_t)` for counts, such as `2_c_size_t`.
Use `integer(c_int32_t)` for status and `include_high`: zero means false.

All arrays are one dimensional. You provide `out` and `scratch`.
The length of `out` sets the number of frequency points, `m`.
`n` is the number of input samples. Do not overlap input, output or work arrays.
The functions do not allocate buffers. Array sections can cause the compiler to make a temporary copy.
All positions below use Fortran indexing, starting at 1.
The formulas use indices starting at 0.

## How to read an error

Each numeric function returns a status as `integer(c_int32_t)`.
Zero (`status_ok`) means success. A bad input does not stop the process.
The last required argument is an `error_detail` record.
On error, `detail%kind` holds the status. `detail%name` names the bad argument.
`detail%reason` states the rule. Each text field is an array of C characters,
with a zero end (`c_null_char`). Stop reading at the first zero character.
On success, the detail record is unchanged.

| Status constant | Value | Meaning |
|---|---|---|
| `status_ok` | 0 | Success |
| `status_invalid_input` | 1 | An input breaks a rule |
| `status_length` | 2 | A length is wrong |
| `status_overflow` | 3 | A result does not fit |
| `status_null_pointer` | 4 | A C pointer is null |
| `status_internal` | 5 | Other failure |

`needed = status_message(status, buffer)` writes the status text into a
`character(c_char)` array. It returns the needed size, with its zero end,
as `integer(c_size_t)`. A short buffer gets text cut to fit and a zero end.
An empty buffer gives the needed size without writing text.

```fortran
! After a call, handle the error and let your program continue.
if (status /= status_ok) then
  do i = 1, size(detail%reason)
    if (detail%reason(i) == c_null_char) exit
    write (*, '(A)', advance='no') detail%reason(i)
  end do
  print *
end if
```

## Functions

In the signatures below, `detail` is required.
Frequencies are in cycles for each sample unless a function says otherwise.
All sample parts must be finite. Each transform returns its values in `out`.
Each numeric function returns a status. The sections below state its other results.

<a id="czt"></a>

### czt(x, start, step, out, scratch, detail, std_dev, variance)

Finds the spectrum of a signal at frequencies that you choose, and does it fast. Use it for long inputs.

**Inputs:**
- `x`: the complex samples. At least 1. Each part must be finite.
- `start`: the first frequency, in cycles for each sample. Finite, from -1 to 1.
- `step`: the gap between two frequencies, in cycles for each sample. Finite, from -1 to 1.
- `out`: the output slice. Its length sets how many frequencies you get. An empty slice does nothing.
- `scratch`: the work buffer, at least [czt_scratch_len](#czt_scratch_len)`(size(x), size(out))` items.

**Result:** `out[k]` is the sum over n of `x[n]` times `e^(-2 pi i n (start + k step))`.

**It fails when:** `x` is empty, or `scratch` is too short (a length error); `x`, `start` or `step` is not finite, or `start` or `step` is outside -1 to 1 (an input error); the scratch length does not fit in `c_size_t` (an overflow error). `out` is then unchanged.

`std_dev` and `variance` are optional. Give both or neither.
With both, this calls the `_u` function described below.
A missing partner returns `status_length` before the C call.

<a id="czt_direct"></a>

### czt_direct(x, start, step, out, detail)

Finds the spectrum of a signal at frequencies that you choose, by adding up the plain sum. Use it for short inputs, for a few frequencies, or to check [czt](#czt).

**Inputs:**
- `x`: the complex samples. At least 1. Each part must be finite.
- `start`: the first frequency, in cycles for each sample. Finite, from -1 to 1.
- `step`: the gap between two frequencies, in cycles for each sample. Finite, from -1 to 1.
- `out`: the output slice. Its length sets how many frequencies you get.

**Result:** `out[k]` is the sum over n of `x[n]` times `e^(-2 pi i n (start + k step))`. `start = 0` and `step = 1 / size(x)` give the usual discrete Fourier transform.

**It fails when:** `x` is empty (a length error); `x`, `start` or `step` is not finite, or `start` or `step` is outside -1 to 1 (an input error). `out` is then unchanged.

<a id="czt_scratch_len"></a>

### czt_scratch_len(n, m, out, detail)

Tells you how long the `scratch` buffer must be for [czt](#czt). Call it before you make the buffer.

**Inputs:**
- `n`: the number of input samples. Must be at least 1 to get a length.
- `m`: the number of output values. Must be at least 1 to get a length.

**Result:** The scalar integer `out` is twice the smallest power of two that is at least `n + m - 1`. For example, `n = 5` and `m = 4` give 16. The length counts complex items.

**It fails when:** `n` or `m` is zero, or the count does not fit. The status is an error and `out` is unchanged.

<a id="czt_batch"></a>

### czt_batch(x, n, start, step, out, scratch, detail)

Finds the spectrum of many signals of the same length in one call. Use it when you have many rows of data.

**Inputs:**
- `x`: the complex samples of all rows, one row after the other. Its length is a positive multiple of `n`.
- `n`: the samples in each row. Must be positive.
- `start`, `step`: as in [czt](#czt), in cycles for each sample, from -1 to 1.
- `out`: the output of all rows. Its length is a multiple of the number of rows. Each output row has `m = size(out) / rows` values.
- `scratch`: at least `czt_scratch_len(n, m) + n + m` items for a nonempty output.

**Result:** Each output row has the same bits as one call of [czt](#czt) on the same input row.

**It fails when:** `n` is 0 (an input error); `x` or `out` has a wrong length, or `scratch` is too short (length errors); the sizes do not fit in `c_size_t` (an overflow error). The rules for samples and frequencies are those of [czt](#czt). The output is unchanged.

<a id="czt_spiral"></a>

### czt_spiral(x, a, w, out, scratch, detail)

Finds the spectrum of a signal at points on a spiral. Use it when the signal grows or decays and you need points off the unit circle.

**Inputs:**
- `x`: the complex samples. At least 1. Each part must be finite.
- `a`: the first point of the spiral, a complex number. Finite and not zero.
- `w`: the step factor of the spiral, a complex number. Finite and not zero.
- `out`: the output slice. An empty slice is valid.
- `scratch`: at least `size(out)` items.

**Result:** `out[k]` is the sum over n of `x[n] a^(-n) w^(k n)`, which is the sum of `x[n] z_k^(-n)` at the point `z_k = a w^(-k)`.

**It fails when:** `x` is empty, or `scratch` is too short (a length error); a part of `x`, `a` or `w` is not finite, or `a` or `w` is zero (an input error); a needed inverse, power, term or sum is not finite (an overflow error). `out` is then unchanged.

<a id="band_frequencies"></a>

### band_frequencies(low, high, include_high, out, detail)

Writes the list of frequencies of a band, equally spaced. Use it as the axis of a plot of a [zoom_fft](#zoom_fft) result.

**Inputs:**
- `low`: the first frequency. Finite, not negative.
- `high`: the last frequency. Finite, greater than `low`.
- `include_high`: nonzero if the last output must be `high`.
- `out`: the output slice. An empty slice does nothing.

**Result:** `out[k] = low + (high - low) k / d`, where `d = m - 1` if `include_high` and `d = m` if not (`m` is `size(out)`). One output is `low`. The last output is exactly `high` if `include_high` and `m > 1`. Example: `low = 1`, `high = 3`, 3 outputs, with `include_high` gives `[1, 2, 3]`.

**It fails when:** `low` is not finite or is negative, or `high` is not finite or not greater than `low` (an input error). `out` is then unchanged.

<a id="zoom_fft"></a>

### zoom_fft(x, low, high, rate, include_high, out, scratch, detail, std_dev, variance)

Zooms into one band of a real signal. It gives the spectrum between two frequencies with as many points as you want.

**Inputs:**
- `x`: the real samples. At least 1. Finite.
- `low`: the first frequency of the band. Finite, not negative.
- `high`: the last frequency. Greater than `low` and not above `rate`.
- `rate`: the sampling rate. Finite, positive. Same unit as `low` and `high`.
- `include_high`: nonzero if the last output must be at `high`.
- `out`: the complex output. Its length is the number of points.
- `scratch`: at least `size(x) + czt_scratch_len(size(x), size(out))` complex items for a nonempty output.

**Result:** `out[k]` is the sum over n of `x[n] exp(-2 pi i n f[k] / rate)`, where `f[k]` is the grid of [band_frequencies](#band_frequencies). One output is at `low`. An empty output does nothing after the input checks.

**It fails when:** `x`, `low`, `high` or `rate` breaks a rule (an input error); `x` is empty, or `scratch` is too short (a length error); the scratch length does not fit in `c_size_t` (an overflow error). `out` is then unchanged.

`std_dev` and `variance` are optional. Give both or neither.
With both, this calls the `_u` function described below.
A missing partner returns `status_length` before the C call.

<a id="dtft_band"></a>

### dtft_band(x, start, step, out, scratch, detail, std_dev, variance)

Finds the spectrum of real or complex samples at equally spaced frequencies, with the band given in cycles for each sample.

**Inputs:**
- `x`: real or complex samples. At least 1. Finite.
- `start`: the first frequency, in cycles for each sample. Finite, from -1 to 1.
- `step`: the gap between frequencies, in cycles for each sample. Finite, from -1 to 1.
- `out`: the complex output. Its length is the number of points.
- `scratch`: at least `size(x) + czt_scratch_len(size(x), size(out))` complex items. An empty output needs no scratch.

**Result:** `out[k]` is the sum over j of `x[j] exp(-2 pi i j (start + k step))`.

**It fails when:** the rules of [czt](#czt) are broken, or `scratch` is too short for the converted input. The output is unchanged.

`std_dev` and `variance` are optional. Give both or neither.
With both, this calls the `_u` function described below.
A missing partner returns `status_length` before the C call.

Real input selects the real C function. `dtft_band_real` is an alias with the same arguments.

<a id="frft"></a>

### frft(x, alpha, out, scratch, detail, std_dev, variance)

Finds the spectrum with one frequency step `alpha`. At `alpha = 1/n` it gives the usual discrete Fourier transform.

**Inputs:**
- `x`: the complex samples. At least 1. Finite.
- `alpha`: the frequency step, in cycles for each sample. Finite, from -1 to 1.
- `out`: the output. Its length need not equal the length of `x`.
- `scratch`: as for [czt](#czt).

**Result:** `out[k]` is the sum over j of `x[j] exp(-2 pi i j k alpha)`.

**It fails when:** `alpha` is not finite or is outside -1 to 1 (an input error), or a rule of [czt](#czt) is broken. The output is unchanged.

`std_dev` and `variance` are optional. Give both or neither.
With both, this calls the `_u` function described below.
A missing partner returns `status_length` before the C call.

<a id="frft_inverse"></a>

### frft_inverse(x, out, scratch, detail)

Goes back from a spectrum to the signal. It inverts [frft](#frft) at `alpha = 1/n`.

**Inputs:**
- `x`: the complex spectrum of length `n`.
- `out`: the output. Its length must be `n`.
- `scratch`: as for [czt](#czt).

**Result:** The inverse discrete Fourier transform: the sum with `alpha = -1/n`, with each output divided by `n`.

**It fails when:** `out` has another length than `x` (a length error that names `out`), or a rule of [czt](#czt) is broken. The output is unchanged.

<a id="czt_u"></a>

### czt_u(x, std_dev, start, step, out, variance, scratch, detail)

Does [czt](#czt) and also tells how uncertain each output value is, when the samples are uncertain.

**Inputs:**
- `x`: the complex samples, as for [czt](#czt).
- `std_dev`: complex pairs, with the real and imaginary standard uncertainties. One pair for all, or one for each sample.
- `start`, `step`: as for [czt](#czt).
- `out`, `variance`: the outputs, of the same length.
- `scratch`: at least `n + m + czt_scratch_len(n, m)` complex items.

**Result:** The values of [czt](#czt), and for each value the variance of the real part, the variance of the imaginary part and their covariance.

**It fails when:** a rule of [czt](#czt) is broken; `std_dev` has a wrong length or a negative or not finite item; `variance` has a wrong length. The output is unchanged for an input error.

<a id="frft_u"></a>

### frft_u(x, std_dev, alpha, out, variance, scratch, detail)

Does [frft](#frft) and also tells how uncertain each output value is.

**Inputs:**
- `x`: the complex samples.
- `std_dev`: as for [czt_u](#czt_u).
- `alpha`: as for [frft](#frft).
- `out`, `variance`: the outputs, of the same length.
- `scratch`: as for [czt_u](#czt_u).

**Result:** The values of [frft](#frft) with their variances, as in [czt_u](#czt_u).

**It fails when:** a rule of [frft](#frft) or [czt_u](#czt_u) is broken. The output is unchanged for an input error.

<a id="dtft_band_u"></a>

### dtft_band_u(x, std_dev, start, step, out, variance, scratch, detail)

Does [dtft_band](#dtft_band) and also tells how uncertain each output value is.

**Inputs:**
- `x`: real or complex samples.
- `std_dev`: real values for real input, or pairs for complex input. One item for all, or one for each sample.
- `start`, `step`: as for [dtft_band](#dtft_band).
- `out`, `variance`: the outputs, of the same length.
- `scratch`: as for [czt_u](#czt_u).

**Result:** The values of [dtft_band](#dtft_band) with their variances.

**It fails when:** a rule of [dtft_band](#dtft_band) or [czt_u](#czt_u) is broken. The output is unchanged for an input error.

`dtft_band_real_u` is the explicit real-input alias.

<a id="zoom_fft_u"></a>

### zoom_fft_u(x, std_dev, low, high, rate, include_high, out, variance, scratch, detail)

Does [zoom_fft](#zoom_fft) and also tells how uncertain each output value is.

**Inputs:**
- `x`: the real samples.
- `std_dev`: one nonnegative finite value for each sample, or one for all.
- `low`, `high`, `rate`, `include_high`: as for [zoom_fft](#zoom_fft).
- `out`, `variance`: arrays of the same length.
- `scratch`: as for [czt_u](#czt_u).

**Result:** The values of [zoom_fft](#zoom_fft) with their variances.

**It fails when:** a rule of [zoom_fft](#zoom_fft) or [czt_u](#czt_u) is broken. The output is unchanged for an input error.

<a id="amplitude_phase_u"></a>

### amplitude_phase_u(value, variance, amplitude, phase, detail)

Turns the uncertainty of one complex spectrum value into an uncertainty of its amplitude and of its phase.

**Inputs:**
- `value`: one complex output value. Finite.
- `variance`: its `variance64` or `variance32` record. Finite, not negative, and the covariance must fit the two variances (positive semidefinite).

**Result:** The scalar outputs `amplitude` and `phase` of standard uncertainties. The phase uncertainty is in radians. In the example of the code, `10 + 0i` with variances `0.01` and `0.04` gives an amplitude uncertainty of 0.1 and a phase uncertainty of 0.02.

**It fails when:** `value` is not finite, or `variance` is not valid (an input error that names `value` or `variance`); or the squared amplitude is not greater than the sum of the two variances, because the value is then zero within its uncertainty.

## Uncertainty arrays

Give one `std_dev` item for all samples, or one for each sample.
Use a real array for real input, and complex records for complex input.
The record parts are the real and imaginary standard uncertainties.
Every part must be finite and not negative. Sample components are independent.
`variance` has the same length as `out` and the same precision.
For uncertainty calls, use at least `n + m + czt_scratch_len(n, m)` work items.
Here `czt_scratch_len(n, m)` means the count written by that function.

```fortran
! With x, out, scratch and detail from the example:
! Declare these arrays before executable statements.
! type(complex64) :: std_dev(1)
! type(variance64) :: variance(2)
std_dev = complex64(0.5_c_double, 0.5_c_double)
status = czt(x, 0.0_c_double, 0.5_c_double, out, scratch, detail, &
             std_dev=std_dev, variance=variance)
```

For this call use `scratch(12)` or larger.
The value of each component variance is 0.5. The covariance is zero.

## Release notes

- 0.1.0: local module for every C function in both precisions.
  Includes optional standard uncertainties, explicit `_u` calls and error details.

## Source

The source folder: https://github.com/ricemath/ricemath-czt/tree/main/fortran

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
