# ricemath.czt for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#vb)

The functions in `ricemath.czt` find spectra at frequencies that you choose. They call the C library through one MEX file. Every number comes from the C library. The functions take `double` and `single` input. `single` input gives `single` output.

## Install

### Octave

Build the C library and the MEX file:

```sh
cargo build --release -p ricemath-czt-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_czt_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_czt_mex.mex
```

To use the functions from the folders, call `addpath` with `matlab/src`, `matlab/generated` and `target/matlab`. To install the package, run this in Octave:

```matlab
addpath('matlab/pkg');
tarball = build_pkg(tempname(), 'target/matlab/ricemath_czt_mex.mex');
pkg install -local tarball
pkg load ricemath-czt
```

`build_pkg` writes only under the folder that you give it. It returns the path of the tarball `ricemath-czt-<version>.tar.gz`.

### MATLAB

Build the MEX file with the `mex` command. The gate does not run this step, because it needs a MATLAB licence:

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_czt_capi.a -output ricemath_czt_mex
```

Then call `addpath` with `matlab/src` and `matlab/generated`. Running `checkcode` is a step for the owner.

## Quick start

The script `matlab/examples/example.m` makes five calls and one call with an error in the two-output form:

```matlab
% EXAMPLE  Typical calls of ricemath.czt: five results and one error in the two-output form.
%
%   Copyright (c) 2026 Kevin J. Rice (MIT License)
len = ricemath.czt.czt_scratch_len(5, 7);
fprintf('scratch length: %.12g\n', len);
freq = ricemath.czt.band_frequencies(0, 0.5, 0, 4);
fprintf('band frequencies: %s\n', mat2str(freq.', 12));
[amp, phase] = ricemath.czt.amplitude_phase_u(3, 4, 0.25, 0.5, 0.125);
fprintf('amplitude: %.12g\n', amp);
fprintf('phase: %.12g\n', phase);
spec = ricemath.czt.frft([1, 2, 3, 4], 0.5, 4);
fprintf('frft size: %d x %d\n', size(spec, 1), size(spec, 2));
[res, err] = ricemath.czt.czt_scratch_len(0, 7);
fprintf('error result empty: %d\n', isempty(res));
fprintf('error status: %d\n', err.status);
fprintf('error kind: %s\n', err.kind_name);
```

The test `matlab/tests/test_docs.m` keeps the output below equal to the real output.

<!-- expected output of matlab/examples/example.m -->

```text
scratch length: 32
band frequencies: [0 0.125 0.25 0.375]
amplitude: 0.728010988928
phase: 0.0938083151965
frft size: 4 x 1
error result empty: 1
error status: 2
error kind: length
```

## Functions

Every function is `ricemath.czt.<name>`. The C export has the prefix `rm_czt_` and the suffix `_f64` (or `_f32` for `single` input).

| Function | C export | What it does |
|---|---|---|
| [`czt`](#czt) | `rm_czt_czt_f64` | Finds the spectrum of a signal at frequencies that you choose, and does it fast. |
| [`czt_direct`](#czt_direct) | `rm_czt_czt_direct_f64` | Finds the same spectrum as `czt` with the plain sum. Use it for short signals. |
| [`czt_scratch_len`](#czt_scratch_len) | `rm_czt_czt_scratch_len_f64` | Gives the work length that `czt` needs for `n` inputs and `m` outputs. |
| [`czt_batch`](#czt_batch) | `rm_czt_czt_batch_f64` | Finds the spectrum of many rows of the same length in one call. |
| [`czt_spiral`](#czt_spiral) | `rm_czt_czt_spiral_f64` | Finds the spectrum at points on a spiral. Use it when the signal grows or decays. |
| [`band_frequencies`](#band_frequencies) | `rm_czt_band_frequencies_f64` | Writes the equally spaced frequencies of a band. |
| [`zoom_fft`](#zoom_fft) | `rm_czt_zoom_fft_f64` | Finds the spectrum of a signal in one band of frequencies. |
| [`dtft_band`](#dtft_band) | `rm_czt_dtft_band_f64` | Finds the discrete-time Fourier transform of a complex signal on a grid. |
| [`dtft_band_real`](#dtft_band_real) | `rm_czt_dtft_band_real_f64` | Finds the discrete-time Fourier transform of a real signal on a grid. |
| [`frft`](#frft) | `rm_czt_frft_f64` | Finds the fractional Fourier transform of a signal. |
| [`frft_inverse`](#frft_inverse) | `rm_czt_frft_inverse_f64` | Finds the inverse fractional Fourier transform. |
| [`czt_u`](#czt_u) | `rm_czt_czt_u_f64` | Finds `czt` and the variance of each output. |
| [`frft_u`](#frft_u) | `rm_czt_frft_u_f64` | Finds `frft` and the variance of each output. |
| [`dtft_band_u`](#dtft_band_u) | `rm_czt_dtft_band_u_f64` | Finds `dtft_band` and the variance of each output. |
| [`dtft_band_real_u`](#dtft_band_real_u) | `rm_czt_dtft_band_real_u_f64` | Finds `dtft_band_real` and the variance of each output. |
| [`zoom_fft_u`](#zoom_fft_u) | `rm_czt_zoom_fft_u_f64` | Finds `zoom_fft` and the variance of each output. |
| [`amplitude_phase_u`](#amplitude_phase_u) | `rm_czt_amplitude_phase_u_f64` | Finds the amplitude and the phase of a value, with its variance. |
| [`status_message`](#status_message) | `rm_czt_status_message` | Gives the text of a C status code. |
| [`version`](#version) | `rm_czt_version` | Gives the version text. |

### `czt`

**In plain words:** Finds the spectrum of a signal at frequencies that you choose, and does it fast.

**Call:** `out = ricemath.czt.czt(x, start, step, out_len)`. The two-output form adds a last output `err` with the C status and does not throw.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | vector (real or complex) | signal unit | The samples. | At least 1 sample; each part finite. |
| `start` | real number | cycles per sample | The first frequency. | Finite, from -1 to 1. |
| `step` | real number | cycles per sample | The gap between two frequencies. | Finite, from -1 to 1. |
| `out_len` | real number | count | The number of output values. | A whole number, 0 or more. |

**Result:** `out(k)` is the sum over n of `x(n)` times `e^(-2 pi i n (start + (k-1) step))`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:czt:<kind>` | `x` is empty, `start` or `step` is outside -1 to 1, or a value is not finite. | Give input that follows the limits above. |

**Example:**

```matlab
y = ricemath.czt.czt([1 2 3 4], 0, 0.25, 4);
disp(mat2str(y.', 6))
```

```text
[10+9.99201e-16i -2+2i -2+5.18002e-17i -2-2i]
```

**Method:** Bluestein method with a power-of-two FFT.

### `czt_direct`

**In plain words:** Finds the same spectrum as `czt` with the plain sum. Use it for short signals.

**Call:** `out = ricemath.czt.czt_direct(x, start, step, out_len)`. The two-output form adds a last output `err` with the C status and does not throw.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | vector (real or complex) | signal unit | The samples. | At least 1 sample; each part finite. |
| `start` | real number | cycles per sample | The first frequency. | Finite, from -1 to 1. |
| `step` | real number | cycles per sample | The gap between two frequencies. | Finite, from -1 to 1. |
| `out_len` | real number | count | The number of output values. | A whole number, 0 or more. |

**Result:** The same values as `czt`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:czt:<kind>` | The same cases as `czt`. | Give input that follows the limits above. |

**Example:**

```matlab
y = ricemath.czt.czt_direct([1 2 3 4], 0, 0.25, 4);
disp(mat2str(y.', 6))
```

```text
[10+0i -2+2i -2+7.34788e-16i -2-2i]
```

**Method:** The defining sum.

### `czt_scratch_len`

**In plain words:** Gives the work length that `czt` needs for `n` inputs and `m` outputs.

**Call:** `out = ricemath.czt.czt_scratch_len(n, m)`. The two-output form adds a last output `err` with the C status and does not throw.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real number | count | A count of items. | A whole number, 1 or more. |
| `m` | real number | count | A count of items. | A whole number, 1 or more. |

**Result:** Twice the smallest power of two that is at least `n + m - 1`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:czt:<kind>` | `n` or `m` is 0. | Give input that follows the limits above. |

**Example:**

```matlab
disp(ricemath.czt.czt_scratch_len(5, 7))
```

```text
32
```

**Method:** Add, take the next power of two, double.

### `czt_batch`

**In plain words:** Finds the spectrum of many rows of the same length in one call.

**Call:** `out = ricemath.czt.czt_batch(x, n, start, step, out_len)`. The two-output form adds a last output `err` with the C status and does not throw.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | vector (real or complex) | signal unit | The samples. | At least 1 sample; each part finite. |
| `n` | real number | count | A count of items. | A whole number, 1 or more. |
| `start` | real number | cycles per sample | The first frequency. | Finite, from -1 to 1. |
| `step` | real number | cycles per sample | The gap between two frequencies. | Finite, from -1 to 1. |
| `out_len` | real number | count | The number of output values. | A whole number, 0 or more. |

**Result:** A column with the output rows one after the other.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:czt:<kind>` | `n` is 0, or the length of `x` is not a multiple of `n`. | Give input that follows the limits above. |

**Example:**

```matlab
y = ricemath.czt.czt_batch([1 2 3 4 5 6], 3, 0, 0.25, 2);
disp(mat2str(y.', 6))
```

```text
[6+6.66134e-16i 15+1.4988e-15i]
```

**Method:** The method of `czt`, with the kernel computed once.

### `czt_spiral`

**In plain words:** Finds the spectrum at points on a spiral. Use it when the signal grows or decays.

**Call:** `out = ricemath.czt.czt_spiral(x, a_re, a_im, w_re, w_im, out_len)`. The two-output form adds a last output `err` with the C status and does not throw.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | vector (real or complex) | signal unit | The samples. | At least 1 sample; each part finite. |
| `a_re` | real number | none | Real part of the first spiral point. | Finite; `a` not zero. |
| `a_im` | real number | none | Imaginary part of the first spiral point. | Finite. |
| `w_re` | real number | none | Real part of the spiral step factor. | Finite; `w` not zero. |
| `w_im` | real number | none | Imaginary part of the spiral step factor. | Finite. |
| `out_len` | real number | count | The number of output values. | A whole number, 0 or more. |

**Result:** `out(k)` is the sum over n of `x(n) a^(-n) w^(k n)`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:czt:<kind>` | `x` is empty, or `a` or `w` is zero or not finite. | Give input that follows the limits above. |

**Example:**

```matlab
y = ricemath.czt.czt_spiral([1 1], 1, 0, 0.5, 0, 3);
disp(mat2str(y.', 6))
```

```text
[2 1.5 1.25]
```

**Method:** The defining sum.

### `band_frequencies`

**In plain words:** Writes the equally spaced frequencies of a band.

**Call:** `out = ricemath.czt.band_frequencies(low, high, include_high, out_len)`. The two-output form adds a last output `err` with the C status and does not throw.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `low` | real number | frequency | The first frequency of the band. | Finite, not negative. |
| `high` | real number | frequency | The end of the band. | Finite, greater than `low`. |
| `include_high` | real number | flag | 1 if the last value must be `high`, else 0. | 0 or 1. |
| `out_len` | real number | count | The number of output values. | A whole number, 0 or more. |

**Result:** `out(k) = low + (high - low) (k-1) / d`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:czt:<kind>` | `low` is negative, or `high` is not greater than `low`. | Give input that follows the limits above. |

**Example:**

```matlab
y = ricemath.czt.band_frequencies(0, 0.5, 0, 4);
disp(mat2str(y.', 6))
```

```text
[0 0.125 0.25 0.375]
```

**Method:** Equal steps from `low`.

### `zoom_fft`

**In plain words:** Finds the spectrum of a signal in one band of frequencies.

**Call:** `out = ricemath.czt.zoom_fft(x, low, high, rate, include_high, out_len)`. The two-output form adds a last output `err` with the C status and does not throw.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | vector (real or complex) | signal unit | The samples. | At least 1 sample; each part finite. |
| `low` | real number | frequency | The first frequency of the band. | Finite, not negative. |
| `high` | real number | frequency | The end of the band. | Finite, greater than `low`. |
| `rate` | real number | samples per time unit | The sample rate. | Finite, greater than 0. |
| `include_high` | real number | flag | 1 if the last value must be `high`, else 0. | 0 or 1. |
| `out_len` | real number | count | The number of output values. | A whole number, 0 or more. |

**Result:** The spectrum at the frequencies of `band_frequencies`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:czt:<kind>` | The band or the rate breaks a rule. | Give input that follows the limits above. |

**Example:**

```matlab
y = ricemath.czt.zoom_fft([1 2 3 4], 0, 0.5, 1, 0, 4);
disp(mat2str(y.', 6))
```

```text
[10+6.66134e-16i -0.414214-7.24264i -2+2i 2.41421-1.24264i]
```

**Method:** The method of `czt` on the band.

### `dtft_band`

**In plain words:** Finds the discrete-time Fourier transform of a complex signal on a grid.

**Call:** `out = ricemath.czt.dtft_band(x, start, step, out_len)`. The two-output form adds a last output `err` with the C status and does not throw.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | vector (real or complex) | signal unit | The samples. | At least 1 sample; each part finite. |
| `start` | real number | cycles per sample | The first frequency. | Finite, from -1 to 1. |
| `step` | real number | cycles per sample | The gap between two frequencies. | Finite, from -1 to 1. |
| `out_len` | real number | count | The number of output values. | A whole number, 0 or more. |

**Result:** The same values as `czt`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:czt:<kind>` | The same cases as `czt`. | Give input that follows the limits above. |

**Example:**

```matlab
y = ricemath.czt.dtft_band([1 2 3 4], 0, 0.25, 4);
disp(mat2str(y.', 6))
```

```text
[10+9.99201e-16i -2+2i -2+5.18002e-17i -2-2i]
```

**Method:** The method of `czt`.

### `dtft_band_real`

**In plain words:** Finds the discrete-time Fourier transform of a real signal on a grid.

**Call:** `out = ricemath.czt.dtft_band_real(x, start, step, out_len)`. The two-output form adds a last output `err` with the C status and does not throw.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | vector (real or complex) | signal unit | The samples. | At least 1 sample; each part finite. |
| `start` | real number | cycles per sample | The first frequency. | Finite, from -1 to 1. |
| `step` | real number | cycles per sample | The gap between two frequencies. | Finite, from -1 to 1. |
| `out_len` | real number | count | The number of output values. | A whole number, 0 or more. |

**Result:** The same values as `dtft_band`.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:czt:<kind>` | The same cases as `czt`. | Give input that follows the limits above. |

**Example:**

```matlab
y = ricemath.czt.dtft_band_real([1 2 3 4], 0, 0.25, 4);
disp(mat2str(y.', 6))
```

```text
[10+9.99201e-16i -2+2i -2+5.18002e-17i -2-2i]
```

**Method:** The method of `czt`.

### `frft`

**In plain words:** Finds the fractional Fourier transform of a signal.

**Call:** `out = ricemath.czt.frft(x, alpha, out_len)`. The two-output form adds a last output `err` with the C status and does not throw.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | vector (real or complex) | signal unit | The samples. | At least 1 sample; each part finite. |
| `alpha` | real number | turns | The order of the transform. | Finite. |
| `out_len` | real number | count | The number of output values. | A whole number, 0 or more. |

**Result:** A column with `out_len` values.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:czt:<kind>` | `x` is empty, or `alpha` is not finite. | Give input that follows the limits above. |

**Example:**

```matlab
y = ricemath.czt.frft([1 2 3 4], 1, 4);
disp(mat2str(y.', 6))
```

```text
[10+1.46958e-15i 10+2.45703e-15i 10+1.51651e-15i 10+2.7403e-15i]
```

**Method:** A chirp transform.

### `frft_inverse`

**In plain words:** Finds the inverse fractional Fourier transform.

**Call:** `out = ricemath.czt.frft_inverse(x, out_len)`. The two-output form adds a last output `err` with the C status and does not throw.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | vector (real or complex) | signal unit | The samples. | At least 1 sample; each part finite. |
| `out_len` | real number | count | The number of output values. | A whole number, 0 or more. |

**Result:** A column with `out_len` values.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:czt:<kind>` | `x` is empty. | Give input that follows the limits above. |

**Example:**

```matlab
y = ricemath.czt.frft_inverse([1 2 3 4], 4);
disp(mat2str(y.', 6))
```

```text
[2.5+1.66533e-16i -0.5-0.5i -0.5+8.2339e-17i -0.5+0.5i]
```

**Method:** A chirp transform.

### `czt_u`

**In plain words:** Finds `czt` and the variance of each output.

**Call:** `[v, w] = ricemath.czt.czt_u(x, std_dev, start, step, out_len)`. The two-output form adds a last output `err` with the C status and does not throw.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | vector (real or complex) | signal unit | The samples. | At least 1 sample; each part finite. |
| `std_dev` | real vector | signal unit | Standard deviation of each sample. | Same length as `x`; finite, not negative. |
| `start` | real number | cycles per sample | The first frequency. | Finite, from -1 to 1. |
| `step` | real number | cycles per sample | The gap between two frequencies. | Finite, from -1 to 1. |
| `out_len` | real number | count | The number of output values. | A whole number, 0 or more. |

**Result:** Two outputs: the values, and a table of `re`, `im`, `cov` for each value.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:czt:<kind>` | The cases of `czt`, or `std_dev` has a wrong length. | Give input that follows the limits above. |

**Example:**

```matlab
[v, w] = ricemath.czt.czt_u([1 2 3 4], [0.1 0.1 0.1 0.1], 0, 0.25, 2);
disp(mat2str(v.', 6))
disp(size(w))
```

```text
[10+1.08247e-15i -2+2i]
   2   3
```

**Method:** The method of `czt` with propagation of variance.

### `frft_u`

**In plain words:** Finds `frft` and the variance of each output.

**Call:** `[v, w] = ricemath.czt.frft_u(x, std_dev, alpha, out_len)`. The two-output form adds a last output `err` with the C status and does not throw.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | vector (real or complex) | signal unit | The samples. | At least 1 sample; each part finite. |
| `std_dev` | real vector | signal unit | Standard deviation of each sample. | Same length as `x`; finite, not negative. |
| `alpha` | real number | turns | The order of the transform. | Finite. |
| `out_len` | real number | count | The number of output values. | A whole number, 0 or more. |

**Result:** Two outputs: the values and the variance table.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:czt:<kind>` | The cases of `frft`, or `std_dev` has a wrong length. | Give input that follows the limits above. |

**Example:**

```matlab
[v, w] = ricemath.czt.frft_u([1 2 3 4], [0.1 0.1 0.1 0.1], 1, 2);
disp(mat2str(v.', 6))
disp(size(w))
```

```text
[10+1.99036e-15i 10+3.2113e-15i]
   2   3
```

**Method:** The method of `frft` with propagation of variance.

### `dtft_band_u`

**In plain words:** Finds `dtft_band` and the variance of each output.

**Call:** `[v, w] = ricemath.czt.dtft_band_u(x, std_dev, start, step, out_len)`. The two-output form adds a last output `err` with the C status and does not throw.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | vector (real or complex) | signal unit | The samples. | At least 1 sample; each part finite. |
| `std_dev` | real vector | signal unit | Standard deviation of each sample. | Same length as `x`; finite, not negative. |
| `start` | real number | cycles per sample | The first frequency. | Finite, from -1 to 1. |
| `step` | real number | cycles per sample | The gap between two frequencies. | Finite, from -1 to 1. |
| `out_len` | real number | count | The number of output values. | A whole number, 0 or more. |

**Result:** Two outputs: the values and the variance table.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:czt:<kind>` | The cases of `dtft_band`, or `std_dev` has a wrong length. | Give input that follows the limits above. |

**Example:**

```matlab
[v, w] = ricemath.czt.dtft_band_u([1 2 3 4], [0.1 0.1 0.1 0.1], 0, 0.25, 2);
disp(mat2str(v.', 6))
disp(size(w))
```

```text
[10+1.08247e-15i -2+2i]
   2   3
```

**Method:** The method of `czt` with propagation of variance.

### `dtft_band_real_u`

**In plain words:** Finds `dtft_band_real` and the variance of each output.

**Call:** `[v, w] = ricemath.czt.dtft_band_real_u(x, std_dev, start, step, out_len)`. The two-output form adds a last output `err` with the C status and does not throw.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | vector (real or complex) | signal unit | The samples. | At least 1 sample; each part finite. |
| `std_dev` | real vector | signal unit | Standard deviation of each sample. | Same length as `x`; finite, not negative. |
| `start` | real number | cycles per sample | The first frequency. | Finite, from -1 to 1. |
| `step` | real number | cycles per sample | The gap between two frequencies. | Finite, from -1 to 1. |
| `out_len` | real number | count | The number of output values. | A whole number, 0 or more. |

**Result:** Two outputs: the values and the variance table.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:czt:<kind>` | The cases of `dtft_band_real`, or `std_dev` has a wrong length. | Give input that follows the limits above. |

**Example:**

```matlab
[v, w] = ricemath.czt.dtft_band_real_u([1 2 3 4], [0.1 0.1 0.1 0.1], 0, 0.25, 2);
disp(mat2str(v.', 6))
disp(size(w))
```

```text
[10+1.08247e-15i -2+2i]
   2   3
```

**Method:** The method of `czt` with propagation of variance.

### `zoom_fft_u`

**In plain words:** Finds `zoom_fft` and the variance of each output.

**Call:** `[v, w] = ricemath.czt.zoom_fft_u(x, std_dev, low, high, rate, include_high, out_len)`. The two-output form adds a last output `err` with the C status and does not throw.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | vector (real or complex) | signal unit | The samples. | At least 1 sample; each part finite. |
| `std_dev` | real vector | signal unit | Standard deviation of each sample. | Same length as `x`; finite, not negative. |
| `low` | real number | frequency | The first frequency of the band. | Finite, not negative. |
| `high` | real number | frequency | The end of the band. | Finite, greater than `low`. |
| `rate` | real number | samples per time unit | The sample rate. | Finite, greater than 0. |
| `include_high` | real number | flag | 1 if the last value must be `high`, else 0. | 0 or 1. |
| `out_len` | real number | count | The number of output values. | A whole number, 0 or more. |

**Result:** Two outputs: the values and the variance table.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:czt:<kind>` | The cases of `zoom_fft`, or `std_dev` has a wrong length. | Give input that follows the limits above. |

**Example:**

```matlab
[v, w] = ricemath.czt.zoom_fft_u([1 2 3 4], [0.1 0.1 0.1 0.1], 0, 0.5, 1, 0, 2);
disp(mat2str(v.', 6))
disp(size(w))
```

```text
[10+1.08247e-15i -2+2i]
   2   3
```

**Method:** The method of `zoom_fft` with propagation of variance.

### `amplitude_phase_u`

**In plain words:** Finds the amplitude and the phase of a value, with its variance.

**Call:** `[v, w] = ricemath.czt.amplitude_phase_u(value_re, value_im, variance_re, variance_im, variance_cov)`. The two-output form adds a last output `err` with the C status and does not throw.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value_re` | real array | signal unit | Real part of the value. | Finite. |
| `value_im` | real array | signal unit | Imaginary part of the value. | Finite. |
| `variance_re` | real array | signal unit squared | Variance of the real part. | Finite, not negative. |
| `variance_im` | real array | signal unit squared | Variance of the imaginary part. | Finite, not negative. |
| `variance_cov` | real array | signal unit squared | Covariance of the two parts. | Finite. |

**Result:** Two outputs: amplitude and phase. They keep the shape of the input.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:czt:<kind>` | The variance is not valid. | Give input that follows the limits above. |

**Example:**

```matlab
[a, p] = ricemath.czt.amplitude_phase_u(3, 4, 0.25, 0.5, 0.125);
fprintf('%.12g %.12g\n', a, p);
```

```text
0.728010988928 0.0938083151965
```

**Method:** Error propagation.

### `status_message`

**In plain words:** Gives the text of a C status code.

**Call:** `text = ricemath.czt.status_message(status)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `status` | real number | none | A C status code. | A whole number, 0 to 5. |

**Result:** A character vector.

**Errors:** none.

**Example:**

```matlab
disp(ricemath.czt.status_message(2))
```

```text
a length is wrong
```

**Method:** A call of the C library.

### `version`

**In plain words:** Gives the version text of the library.

**Call:** `v = ricemath.czt.version()`

**Inputs:** none.

**Result:** A character vector.

**Errors:** none.

**Example:**

```matlab
disp(ricemath.czt.version())
```

```text
0.1.0
```

**Method:** A call of the C library.

## Errors

The one-output form throws an error with the identifier `ricemath:czt:<kind>`. The kinds are `invalid_input` (status 1), `length` (2), `overflow` (3), `null_pointer` (4) and `internal` (5). The two-output form (the last output is `err`) does not throw. `err` is empty on success. On failure the other outputs are empty and `err` has the fields `status`, `kind_name`, `name`, `reason` and `message`.

## Number types

`double` input calls the `f64` export. `single` input calls the `f32` export and gives `single`. Array inputs keep their shape. The result of a transform is a column vector.

## Accuracy

The MATLAB layer does no arithmetic. The result has the same bits as the Rust library. The test `matlab/tests/test_replay.m` checks every fixture row, bit for bit, in both number types.

## Release notes

The package is not published. It is not on File Exchange.

## Help

Type `help ricemath.czt.czt` in Octave or MATLAB. See [c-api.md](c-api.md) for the C library.

## Technical notes

The lint and test steps of `tools/gate.sh` check these files:

- `miss_hit` runs `mh_style`, `mh_lint` and `mh_metric --ci` on `matlab/`.
- The C gateway `matlab/src/mex_core.c` goes through gcc, clang-tidy and cppcheck.
- `python3 tools/matlab/gen_mex.py --check` checks that `matlab/generated/` matches the C header.
- `run_tests` runs every `matlab/tests/test_*.m`, with the fixture replay.

A lint exception is `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
