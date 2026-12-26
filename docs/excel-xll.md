# Excel XLL add-in of ricemath-czt

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#vb)

The XLL is an add-in for Excel on Windows. It gives you the functions of `ricemath-czt` as worksheet functions.
They find which frequencies a sampled signal contains, on a band or a spiral that you choose.
For plain-words explanations of each function, see [docs/pages/functions.md](pages/functions.md).

## Install

The XLL is for 64-bit Excel for Windows only. It is not signed and it is not published. You build it yourself
(see [Build](#build)). These steps are for the owner of the computer.

1. Copy `ricemath_czt.xll` to a trusted folder, for example a folder in your documents that only you can write to.
2. The XLL is never code-signed. Windows marks a file that came from another computer. Right-click the file,
   choose **Properties**, tick **Unblock** and choose **OK**. Do this before you add the file.
3. In Excel choose **File > Options > Add-ins**. At **Manage** choose **Excel Add-ins** and choose **Go**.
4. Choose **Browse**, choose the XLL file and choose **OK**.
5. Windows SmartScreen or Excel can show a warning about an unsigned add-in. Read the warning. If you trust the
   file that you built, allow it.

The build has no signing step and no certificate. Do not add one.

**Which route.** The Office.js add-in works on the web, on Mac and on Windows. The XLL works
on Windows desktop only. It needs no web server and it is faster on large sheets. Both use the same names
`CZT.<ID>`. Load only one of them in the same Excel.

## Quick start

Put four complex samples in cells A1:B4 (real in column A, imaginary in column B). Select six cells in two
columns and enter this array formula:

```text
=CZT.CZT(A1:B4, 0.1, 0.05, 3)
```

The result has one row for each output point: the real part, then the imaginary part.
A step of 2 is not allowed (the limit is -1 to 1). This gives an error:

```text
=CZT.CZT(A1:B4, 0.1, 2, 3)
```

The cell shows `#NUM!`.

## Functions

Complex samples are two columns: real and imaginary. Frequencies are in cycles per sample unless the function
says other units. A count is a whole number from 0 to 2^53.

| Excel name | Arguments | C function |
|---|---|---|
| `CZT.DIRECT` | x, start, step, m | `rm_czt_czt_direct` |
| `CZT.SCRATCH_LEN` | n, m | `rm_czt_czt_scratch_len` |
| `CZT.CZT` | x, start, step, m | `rm_czt_czt` |
| `CZT.CZT_BATCH` | x, n, start, step, m | `rm_czt_czt_batch` |
| `CZT.FRFT` | x, alpha, m | `rm_czt_frft` |
| `CZT.FRFT_INVERSE` | x | `rm_czt_frft_inverse` |
| `CZT.DTFT_BAND` | x, start, step, m | `rm_czt_dtft_band` |
| `CZT.DTFT_BAND_REAL` | x (one column, real), start, step, m | `rm_czt_dtft_band_real` |
| `CZT.CZT_SPIRAL` | x, a, w, m | `rm_czt_czt_spiral` |
| `CZT.BAND_FREQUENCIES` | low, high, m, include_high | `rm_czt_band_frequencies` |
| `CZT.ZOOM_FFT` | x, low, high, rate, m, include_high | `rm_czt_zoom_fft` |
| `CZT.CZT_U` | x, std_dev, start, step, m | `rm_czt_czt_u` |
| `CZT.FRFT_U` | x, std_dev, alpha, m | `rm_czt_frft_u` |
| `CZT.DTFT_BAND_U` | x, std_dev, start, step, m | `rm_czt_dtft_band_u` |
| `CZT.DTFT_BAND_REAL_U` | x (one column, real), std_dev (one column), start, step, m | `rm_czt_dtft_band_real_u` |
| `CZT.ZOOM_FFT_U` | x, std_dev, low, high, rate, m, include_high | `rm_czt_zoom_fft_u` |
| `CZT.AMPLITUDE_PHASE_U` | value, variance | `rm_czt_amplitude_phase_u` |

The enum numbers: `include_high` is 0 (leave out the upper edge) or any other number (include it). The C status
numbers are 0 OK, 1 invalid input, 2 length, 3 overflow, 4 null pointer, 5 internal (see [c-api.md](c-api.md)).

### `CZT.DIRECT`

**In plain words:** The chirp z-transform by the defining sum. Use it for a short input.

**Call:** `=CZT.DIRECT(x, start, step, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | range, 2 columns | sample | complex samples | no error cell |
| start | number | cycles per sample | first frequency | -1 to 1 |
| step | number | cycles per sample | frequency step | -1 to 1 |
| m | whole number | points | number of output points | 1 to 2^53 |

**Result:** Two columns (real, imaginary), one row for each output point.

**Errors:** `#NUM!` when `step` or `start` is outside -1 to 1 or `m` is not a whole number in range. `#VALUE!` when
the cells of `x` are not pairs or one cell is an error.

**Example:** `=CZT.DIRECT(A1:B4, 0.1, 0.05, 6)` fills six rows of two columns.

**Method:** The sum of each sample times a complex wave at each frequency, in the C function `rm_czt_czt_direct`.

### `CZT.SCRATCH_LEN`

**In plain words:** The number of complex scratch items that the fast transform needs.

**Call:** `=CZT.SCRATCH_LEN(n, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| n | whole number | samples | number of input samples | 1 to 2^53 |
| m | whole number | points | number of output points | 1 to 2^53 |

**Result:** One number.

**Errors:** `#NUM!` when `n` or `m` is 0 or not a whole number in range.

**Example:** `=CZT.SCRATCH_LEN(4, 6)` gives one number.

**Method:** The C function `rm_czt_czt_scratch_len`.

### `CZT.CZT`

**In plain words:** The fast chirp z-transform. It gives the spectrum at equally spaced frequencies.

**Call:** `=CZT.CZT(x, start, step, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | range, 2 columns | sample | complex samples | no error cell |
| start | number | cycles per sample | first frequency | -1 to 1 |
| step | number | cycles per sample | frequency step | -1 to 1 |
| m | whole number | points | number of output points | 1 to 2^53 |

**Result:** Two columns (real, imaginary), one row for each output point.

**Errors:** `#NUM!` when a number is outside its limit. `#VALUE!` when `x` has a wrong shape or an error cell.

**Example:** See [Example](#example). `CZT.CZT(x, 0.1, 0.05, 2)` and the error case `CZT.CZT(x, 0.1, 2, 2)` are
checked by the harness.

**Method:** Bluestein's algorithm with the fast transform of the library.

### `CZT.CZT_BATCH`

**In plain words:** The fast transform of many rows of the same length in one call.

**Call:** `=CZT.CZT_BATCH(x, n, start, step, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | range, 2 columns | sample | complex samples of all rows | n must divide the sample count |
| n | whole number | samples | samples in one input row | 1 to 2^53 |
| start | number | cycles per sample | first frequency | -1 to 1 |
| step | number | cycles per sample | frequency step | -1 to 1 |
| m | whole number | points | output points in one row | 1 to 2^53 |

**Result:** Two columns (real, imaginary), all output rows in turn.

**Errors:** `#NUM!` when `n` is 0 or does not divide the sample count, or a number is outside its limit.
`#VALUE!` for a wrong shape.

**Example:** `=CZT.CZT_BATCH(A1:B4, 2, 0.1, 0.05, 3)` gives six rows: two rows of three points.

**Method:** The C function `rm_czt_czt_batch`.

### `CZT.FRFT`

**In plain words:** The fractional Fourier sum.

**Call:** `=CZT.FRFT(x, alpha, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | range, 2 columns | sample | complex samples | no error cell |
| alpha | number | cycles per sample and output index | frequency step from 0 | finite |
| m | whole number | points | number of output points | 1 to 2^53 |

**Result:** Two columns (real, imaginary), one row for each output point.

**Errors:** `#NUM!` when `m` is 0 or a number is outside its limit. `#VALUE!` for a wrong shape.

**Example:** `=CZT.FRFT(A1:B4, 0.25, 3)` gives three rows.

**Method:** The C function `rm_czt_frft`.

### `CZT.FRFT_INVERSE`

**In plain words:** The inverse of the fractional Fourier sum at alpha = 1/n.

**Call:** `=CZT.FRFT_INVERSE(x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | range, 2 columns | spectrum value | real and imaginary columns | no error cell |

**Result:** Two columns (real, imaginary), one row for each sample.

**Errors:** `#VALUE!` for a wrong shape or an error cell.

**Example:** `=CZT.FRFT_INVERSE(A1:B4)` gives four rows.

**Method:** The C function `rm_czt_frft_inverse`.

### `CZT.DTFT_BAND`

**In plain words:** The spectrum of complex samples in a band.

**Call:** `=CZT.DTFT_BAND(x, start, step, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | range, 2 columns | sample | complex samples | no error cell |
| start | number | cycles per sample | first frequency | -1 to 1 |
| step | number | cycles per sample | frequency step | -1 to 1 |
| m | whole number | points | number of output points | 1 to 2^53 |

**Result:** Two columns (real, imaginary), one row for each output point.

**Errors:** `#NUM!` when a number is outside its limit. `#VALUE!` for a wrong shape.

**Example:** `=CZT.DTFT_BAND(A1:B4, 0.1, 0.05, 3)` gives three rows.

**Method:** The C function `rm_czt_dtft_band`.

### `CZT.CZT_SPIRAL`

**In plain words:** The transform at points on a spiral z = a w^-k.

**Call:** `=CZT.CZT_SPIRAL(x, a, w, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | range, 2 columns | sample | complex samples | no error cell |
| a | range, 2 cells | none | start point (real, imaginary) | not zero |
| w | range, 2 cells | none | ratio (real, imaginary) | not zero |
| m | whole number | points | number of output points | 1 to 2^53 |

**Result:** Two columns (real, imaginary), one row for each output point.

**Errors:** `#NUM!` when `a` or `w` is zero or `m` is out of range. `#VALUE!` for a wrong shape.

**Example:** `=CZT.CZT_SPIRAL(A1:B4, D1:E1, D2:E2, 3)` with `1, 0` in D1:E1 and `0.5, -0.5` in D2:E2.

**Method:** The C function `rm_czt_czt_spiral`.

### `CZT.BAND_FREQUENCIES`

**In plain words:** The equally spaced frequencies of a band.

**Call:** `=CZT.BAND_FREQUENCIES(low, high, m, include_high)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| low | number | unit of the sampling rate | lower edge | below `high` |
| high | number | same unit | upper edge | above `low` |
| m | whole number | points | number of frequencies | 1 to 2^53 |
| include_high | number | none | not 0 to include the upper edge | any number |

**Result:** One column, one row for each frequency.

**Errors:** `#NUM!` when `low` is above `high` or `m` is out of range.

**Example:** See [Example](#example). `CZT.BAND_FREQUENCIES(0.5, 1.5, 3, 1)` is checked by the harness.

**Method:** The C function `rm_czt_band_frequencies`.

### `CZT.ZOOM_FFT`

**In plain words:** The transform of a real signal in a band.

**Call:** `=CZT.ZOOM_FFT(x, low, high, rate, m, include_high)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | range, 1 column | sample | real samples | no error cell |
| low | number | unit of the rate | lower edge | below `high` |
| high | number | unit of the rate | upper edge | above `low` |
| rate | number | samples per unit | sampling rate | above 0 |
| m | whole number | points | number of output points | 1 to 2^53 |
| include_high | number | none | not 0 to include the upper edge | any number |

**Result:** Two columns (real, imaginary), one row for each output point.

**Errors:** `#NUM!` when a number is outside its limit. `#VALUE!` for a wrong shape.

**Example:** `=CZT.ZOOM_FFT(A1:A4, 0.5, 1.5, 4, 3, 1)` gives three rows.

**Method:** The C function `rm_czt_zoom_fft`.

### `CZT.CZT_U`

**In plain words:** The fast transform with the variance of each output value.

**Call:** `=CZT.CZT_U(x, std_dev, start, step, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | range, 2 columns | sample | complex samples | no error cell |
| std_dev | range, 2 columns | sample | standard deviation of each sample | not negative |
| start | number | cycles per sample | first frequency | -1 to 1 |
| step | number | cycles per sample | frequency step | -1 to 1 |
| m | whole number | points | number of output points | 1 to 2^53 |

**Result:** Five columns: real, imaginary, variance of real, variance of imaginary, covariance.

**Errors:** `#NUM!` when a number is outside its limit or `std_dev` is negative. `#VALUE!` for a wrong shape.

**Example:** `=CZT.CZT_U(A1:B4, D1:E4, 0.1, 0.05, 3)` gives three rows of five columns.

**Method:** The C function `rm_czt_czt_u`.

### `CZT.FRFT_U`

**In plain words:** The fractional Fourier sum with the variance of each output value.

**Call:** `=CZT.FRFT_U(x, std_dev, alpha, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | range, 2 columns | sample | complex samples | no error cell |
| std_dev | range, 2 columns | sample | standard deviation of each sample | not negative |
| alpha | number | cycles per sample and output index | frequency step from 0 | finite |
| m | whole number | points | number of output points | 1 to 2^53 |

**Result:** Five columns, as for `CZT.CZT_U`.

**Errors:** `#NUM!` when a number is outside its limit. `#VALUE!` for a wrong shape.

**Example:** `=CZT.FRFT_U(A1:B4, D1:E4, 0.25, 3)` gives three rows of five columns.

**Method:** The C function `rm_czt_frft_u`.

### `CZT.DTFT_BAND_U`

**In plain words:** The band spectrum with the variance of each output value.

**Call:** `=CZT.DTFT_BAND_U(x, std_dev, start, step, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | range, 2 columns | sample | complex samples | no error cell |
| std_dev | range, 2 columns | sample | standard deviation of each sample | not negative |
| start | number | cycles per sample | first frequency | -1 to 1 |
| step | number | cycles per sample | frequency step | -1 to 1 |
| m | whole number | points | number of output points | 1 to 2^53 |

**Result:** Five columns, as for `CZT.CZT_U`.

**Errors:** `#NUM!` when a number is outside its limit. `#VALUE!` for a wrong shape.

**Example:** `=CZT.DTFT_BAND_U(A1:B4, D1:E4, 0.1, 0.05, 3)` gives three rows of five columns.

**Method:** The C function `rm_czt_dtft_band_u`.

### `CZT.ZOOM_FFT_U`

**In plain words:** The band transform of a real signal with the variance of each output value.

**Call:** `=CZT.ZOOM_FFT_U(x, std_dev, low, high, rate, m, include_high)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| x | range, 1 column | sample | real samples | no error cell |
| std_dev | range, 1 column | sample | standard deviation of each sample | not negative |
| low | number | unit of the rate | lower edge | below `high` |
| high | number | unit of the rate | upper edge | above `low` |
| rate | number | samples per unit | sampling rate | above 0 |
| m | whole number | points | number of output points | 1 to 2^53 |
| include_high | number | none | not 0 to include the upper edge | any number |

**Result:** Five columns, as for `CZT.CZT_U`.

**Errors:** `#NUM!` when a number is outside its limit. `#VALUE!` for a wrong shape.

**Example:** `=CZT.ZOOM_FFT_U(A1:A4, C1:C4, 0.5, 1.5, 4, 3, 1)` gives three rows of five columns.

**Method:** The C function `rm_czt_zoom_fft_u`.

### `CZT.AMPLITUDE_PHASE_U`

**In plain words:** The uncertainty of the amplitude and of the phase of one complex output value, from its variance.

**Call:** `=CZT.AMPLITUDE_PHASE_U(value, variance)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| value | range, 2 cells | none | real and imaginary cells | finite |
| variance | range, 3 cells | none | variance of real, of imaginary, covariance | a valid variance |

**Result:** One row, two columns: the uncertainty of the amplitude and the uncertainty of the phase (radians). It is a first-order estimate.

**Errors:** `#VALUE!` when `variance` does not have 3 cells. `#NUM!` when the variance is not valid, or when the squared amplitude is not above the total variance (the value is zero within its uncertainty).

**Example:** See [Example](#example). `CZT.AMPLITUDE_PHASE_U(value, variance)` with `3, 4` and `0.1, 0.2, 0.05` gives 0.460434577329 and 0.0593295878968. It is
checked by the harness.

**Method:** The C function `rm_czt_amplitude_phase_u`.

## Errors

| Excel error | Cause | Fix |
|---|---|---|
| `#NUM!` | A number is outside its limit, a count is not a whole number from 0 to 2^53, or the C library gives the invalid input status. | Change the number. |
| `#VALUE!` | The cells have a wrong shape, a cell is an error or not a number, or the C library gives another status. | Check the range. |

## Number types

All numbers are 64-bit floating point numbers of Excel. A count must be a whole number from 0 to 2^53. A count
above 2^53 gives `#NUM!`.

## Accuracy

Each UDF gives the same bits as the C function that it calls. The harness proves this for each UDF with the
fixtures of the project, under wine.

## Release notes

The XLL is not published and has no version number yet.

## Help

Open an issue in the repository of the project, or see <https://justanyone.com>.

## Technical notes

### Build

The gate builds the XLL with the cross compiler mingw-w64 over the static library of `capi/` for the Rust target
`x86_64-pc-windows-gnu`. The commands are in `tools/gate.sh` (steps "XLL: capi static library", "XLL: cross build
with -Werror", "XLL: clang-tidy and cppcheck" and "XLL: UDF harness under wine"). The output is
`target/xll/ricemath_czt.xll`. The build links `libgcc` statically, so the XLL needs no extra DLL of the compiler.

### The declarations

`excel-xll/src/xll_abi.h` holds the declarations of the Excel C API (the `XLOPER12` type, the type codes, the
callback numbers and the error codes). They are our own text, written from the public reference of the Excel C
API. The tree has no Microsoft SDK file and the build fetches none. We chose this so that the licence of the
declarations is clear: they are part of this project. The size checks in the header pin the layout of each type.

### Lint and tests

- The C files compile with `gcc -std=c11 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow
  -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference
  -Wdouble-promotion -Wvla -Werror`.
- `clang-tidy` (the file `excel-xll/.clang-tidy`) and `cppcheck` check the sources and the harness.
- The harness `excel-xll/tests/harness.c` plays the part of Excel. It runs under wine and loads the XLL. It checks
  the registration, the bits of each UDF, the error cases and the replay of every fixture row.
- The wine prefix is `target/xll/wine`. The gate sets `WINEDLLOVERRIDES="mscoree,mshtml="` so that wine does not
  ask to install Mono or Gecko.
- A lint exception has the form `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.
- `excel-xll/tests/docs.c` is part of the harness. It calls the UDFs, prints the example below, and compares it
  with this document. It also checks that this document names each registered Excel name. When one example line
  differs, the harness fails and prints the line.

### Example

The harness prints three UDF results of different modules and one `#NUM!` case with 12 significant digits.
Each result row is `(real, imaginary)` or one number. `x` is the samples 1, 2, 3, 4 (imaginary parts 0).

<!-- expected output of the XLL harness example -->
```text
CZT.BAND_FREQUENCIES(0.5, 1.5, 3, 1) = (0.5); (1); (1.5)
CZT.CZT(x, 0.1, 0.05, 2) = (2.30901699437, -7.83296611865); (-2.55570654372, -5.70727151514)
CZT.AMPLITUDE_PHASE_U(value, variance) = (0.460434577329, 0.0593295878968)
CZT.CZT(x, 0.1, 2, 2) = #NUM!
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
