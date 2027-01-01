# ricemath-czt for Blood

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-czt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-czt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-czt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-czt/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-czt/blob/main/blood/README.md)

**Blood itself is pre-alpha. It changes often and is not for production use. This package is tested with Blood 0.0.25 only.**

## What it does

This library finds which frequencies a sampled signal contains, and it lets you pick the frequencies yourself.
You can zoom into a narrow band or follow a spiral in the complex plane.
You can also get the uncertainty of each result.
The package `ricemath_czt` is written in Blood. It calls no C library and no Rust library.
Each function has a form for `f64` and a form with the ending `_f32` for `f32`.
A function writes its result into the slices that you give it. It fails with an `Error` value and does not stop the program.

## Install

Blood has no package registry. Add the package from its Git address with `blood pkg add`.
Name a tag or a full commit of the repository, and give the folder of the package with `--path`:

```sh
blood pkg add github:ricemath/ricemath-czt@TAG_OR_FULL_COMMIT --path blood/czt
```

Write for `TAG_OR_FULL_COMMIT` a tag that the repository has or a full 40-character commit. This page names no tag.
Run `blood guide packages` for the rules of packages. The name of the package is `ricemath_czt`.
Its source is in the `blood/czt` folder.

## Example

This program runs `czt_spiral` on two samples, then gives it a wrong input.
The code below is the program in `blood/example/`. The gate builds it, runs it and compares both the code and the output with this page.

```blood
namespace example

priv fn say(text: str) needs { std.sys.Stdio } fails { std.sys.IoError } {
    std.sys.Stdio.write_out(std.bytes.of_str("$text\n"))?
}

// Run the spiral and return the error text, or an empty text when it worked.
priv fn spiral(
    x: [ricemath_czt.Complex], a: ricemath_czt.Complex, w: ricemath_czt.Complex,
    mut out: [ricemath_czt.Complex], mut scratch: [ricemath_czt.Complex]
) -> str {
    try {
        ricemath_czt.czt_spiral(x, a, w, mut out, mut scratch)?
        ""
    } catch {
        ricemath_czt.Error.InvalidInput { name, reason } =>
            ricemath_czt.Error.message(ricemath_czt.Error.InvalidInput { name, reason }),
        ricemath_czt.Error.Length { name, expected, found } =>
            ricemath_czt.Error.message(ricemath_czt.Error.Length { name, expected, found }),
        ricemath_czt.Error.Overflow { function } =>
            ricemath_czt.Error.message(ricemath_czt.Error.Overflow { function }),
        ricemath_czt.Error.Write => ricemath_czt.Error.message(ricemath_czt.Error.Write)
    }
}

pub fn main() -> u8 needs { std.sys.Stdio } fails { std.sys.IoError } {
    let one = ricemath_czt.Complex.new(1.0, 0.0)
    let zero = ricemath_czt.Complex.new(0.0, 0.0)
    let x = [one, one]
    let out = [zero; 3]
    let scratch = [zero; 3]
    let problem = spiral(x, one, ricemath_czt.Complex.new(0.5, 0.0), mut out, mut scratch)
    if problem.len() > 0 { say(problem)?; return 1 }
    for v in out { say("${v.re} ${v.im}")? }
    say(spiral(x, zero, one, mut out, mut scratch))?
    0
}
```

Output:

```text
2.0 0.0
1.5 0.0
1.25 0.0
a: must be finite and nonzero
```

The first three lines are the real and imaginary part of the three outputs. The last line is the text of an error.

## Read an error

A function that is given a wrong input fails with a value of the enum `Error`. It does not change the output.
There are four cases:

- `InvalidInput { name, reason }`: the argument `name` broke the rule `reason`.
- `Length { name, expected, found }`: the slice `name` has the length `found`, and the length `expected` is needed.
- `Overflow { function }`: a value of `function` does not fit the number type.
- `Write`: a writer reported an error.

`Error.message(error)` gives the text of the error, as in the example above.
A `catch` of a call must have one arm for each of the four cases. The example shows this.
The file [COMPILER-BUGS.md](COMPILER-BUGS.md) lists the limits of Blood 0.0.25 that the package works around.

## Functions

Each function is a public function of the namespace `ricemath_czt`. Frequencies are in cycles for each sample, unless the text says another unit.
A complex number is a `Complex` with the fields `re` and `im`. The `f32` form uses `Complex_f32`.
Each `out` and `scratch` is a slice that you make. `out` is unchanged when a function fails.

### czt

Finds the spectrum of a signal at frequencies that you choose, and does it fast. Use it for long inputs.
`czt(x, start, step, out, scratch)`

- `x`: the complex samples. At least 1. Each part must be finite.
- `start`: the first frequency, in cycles for each sample. Finite, from -1 to 1.
- `step`: the gap between two frequencies, in cycles for each sample. Finite, from -1 to 1.
- `out`: the output slice. Its length sets how many frequencies you get. An empty slice does nothing.
- `scratch`: the work buffer, at least `czt_scratch_len(x.len(), out.len())` items.

Result: `out[k]` is the sum over n of `x[n]` times `e^(-2 pi i n (start + k step))`.

### czt_direct

Finds the same spectrum by adding up the plain sum. Use it for short inputs, for a few frequencies, or to check `czt`.
`czt_direct(x, start, step, out)`

- `x`, `start`, `step`, `out`: as for `czt`.

Result: as for `czt`. `start = 0` and `step = 1 / x.len()` give the usual discrete Fourier transform.

### czt_scratch_len

Tells you how long the `scratch` buffer must be for `czt`. Call it before you make the buffer.
`czt_scratch_len(n, m)`

- `n`: the number of input samples. Must be at least 1 to get a length.
- `m`: the number of output values. Must be at least 1 to get a length.

Result: an `Option` of twice the smallest power of two that is at least `n + m - 1`. For example, `n = 5` and `m = 4` give 16. The length counts complex items.

### czt_batch

Finds the spectrum of many signals of the same length in one call. Use it when you have many rows of data.
`czt_batch(x, n, start, step, out, scratch)`

- `x`: the complex samples of all rows, one row after the other. Its length is a positive multiple of `n`.
- `n`: the samples in each row. Must be positive.
- `start`, `step`: as for `czt`, in cycles for each sample, from -1 to 1.
- `out`: the output of all rows. Each output row has `m = out.len() / rows` values.
- `scratch`: at least `czt_scratch_len(n, m) + n + m` items for a nonempty output.

Result: each output row has the same bits as one call of `czt` on the same input row.

### czt_spiral

Finds the spectrum of a signal at points on a spiral. Use it when the signal grows or decays and you need points off the unit circle.
`czt_spiral(x, a, w, out, scratch)`

- `x`: the complex samples. At least 1. Each part must be finite.
- `a`: the first point of the spiral, a complex number. Finite and not zero.
- `w`: the step factor of the spiral, a complex number. Finite and not zero.
- `out`: the output slice. An empty slice is valid.
- `scratch`: at least `out.len()` items.

Result: `out[k]` is the sum over n of `x[n] a^(-n) w^(k n)`.

### band_frequencies

Writes the list of frequencies of a band, equally spaced. Use it as the axis of a plot of a `zoom_fft` result.
`band_frequencies(low, high, include_high, out)`

- `low`: the first frequency. Finite, not negative.
- `high`: the last frequency. Finite, greater than `low`.
- `include_high`: true if the last output must be `high`.
- `out`: the output slice of `f64`. An empty slice does nothing.

Result: `out[k] = low + (high - low) k / d`, where `d = m - 1` if `include_high` and `d = m` if not (`m` is `out.len()`).
Example: `low = 1`, `high = 3`, 3 outputs, with `include_high` gives `[1, 2, 3]`.

### zoom_fft

Zooms into one band of a real signal. It gives the spectrum between two frequencies with as many points as you want.
`zoom_fft(x, low, high, rate, include_high, out, scratch)`

- `x`: the real samples. At least 1. Finite.
- `low`: the first frequency of the band. Finite, not negative.
- `high`: the last frequency. Greater than `low` and not above `rate`.
- `rate`: the sampling rate. Finite, positive. Same unit as `low` and `high`.
- `include_high`: true if the last output must be at `high`.
- `out`: the complex output. Its length is the number of points.
- `scratch`: at least `x.len() + czt_scratch_len(x.len(), out.len())` complex items for a nonempty output.

Result: `out[k]` is the sum over n of `x[n] exp(-2 pi i n f[k] / rate)`, where `f[k]` is the grid of `band_frequencies`.

### dtft_band

Finds the spectrum of complex samples at equally spaced frequencies, with the band given in cycles for each sample.
`dtft_band(x, start, step, out, scratch)`

- `x`: complex samples. At least 1. Finite.
- `start`: the first frequency, in cycles for each sample. Finite, from -1 to 1.
- `step`: the gap between frequencies, in cycles for each sample. Finite, from -1 to 1.
- `out`: the complex output. Its length is the number of points.
- `scratch`: at least `x.len() + czt_scratch_len(x.len(), out.len())` complex items. An empty output needs no scratch.

Result: `out[k]` is the sum over j of `x[j] exp(-2 pi i j (start + k step))`.

### dtft_band_real

Finds the spectrum of real samples at equally spaced frequencies, with the band given in cycles for each sample.
`dtft_band_real(x, start, step, out, scratch)`

- `x`: real samples (`f64`). At least 1. Finite.
- `start`, `step`, `out`, `scratch`: as for `dtft_band`.

Result: as for `dtft_band` with real input.

### frft

Finds the spectrum with one frequency step `alpha`. At `alpha = 1/n` it gives the usual discrete Fourier transform.
`frft(x, alpha, out, scratch)`

- `x`: the complex samples. At least 1. Finite.
- `alpha`: the frequency step, in cycles for each sample. Finite, from -1 to 1.
- `out`: the output. Its length need not equal the length of `x`.
- `scratch`: as for `czt`.

Result: `out[k]` is the sum over j of `x[j] exp(-2 pi i j k alpha)`.

### frft_inverse

Goes back from a spectrum to the signal. It inverts `frft` at `alpha = 1/n`.
`frft_inverse(x, out, scratch)`

- `x`: the complex spectrum of length `n`.
- `out`: the output. Its length must be `n`.
- `scratch`: as for `czt`.

Result: the inverse discrete Fourier transform: the sum with `alpha = -1/n`, with each output divided by `n`.

### czt_u

Does `czt` and also tells how uncertain each output value is, when the samples are uncertain.
`czt_u(x, std_dev, start, step, out, variance, scratch)`

- `x`: the complex samples, as for `czt`.
- `std_dev`: complex pairs, with the real and imaginary standard uncertainties. One pair for all, or one for each sample.
- `start`, `step`: as for `czt`.
- `out`, `variance`: the outputs, of the same length. `variance` holds `Variance` records with the fields `re`, `im` and `cov`.
- `scratch`: at least `n + m + czt_scratch_len(n, m)` complex items.

Result: the values of `czt`, and for each value the variance of the real part, the variance of the imaginary part and their covariance.

### frft_u

Does `frft` and also tells how uncertain each output value is.
`frft_u(x, std_dev, alpha, out, variance, scratch)`

- `x`, `alpha`: as for `frft`.
- `std_dev`, `out`, `variance`, `scratch`: as for `czt_u`.

Result: the values of `frft` with their variances, as in `czt_u`.

### dtft_band_u

Does `dtft_band` and also tells how uncertain each output value is.
`dtft_band_u(x, std_dev, start, step, out, variance, scratch)`

- `x`: complex samples. `std_dev`: complex pairs, one for all samples or one for each sample.
- `start`, `step`: as for `dtft_band`.
- `out`, `variance`, `scratch`: as for `czt_u`.

Result: the values of `dtft_band` with their variances.

### dtft_band_u_real

Does `dtft_band_real` and also tells how uncertain each output value is.
`dtft_band_u_real(x, std_dev, start, step, out, variance, scratch)`

- `x`: real samples. `std_dev`: one real value for all samples, or one for each sample.
- `start`, `step`: as for `dtft_band`.
- `out`, `variance`, `scratch`: as for `czt_u`.

Result: the values of `dtft_band_real` with their variances. The imaginary part has no uncertainty.

### amplitude_phase_u

Turns the uncertainty of one complex spectrum value into an uncertainty of its amplitude and of its phase.
`amplitude_phase_u(value, variance)`

- `value`: one complex output value. Finite.
- `variance`: its `Variance` record. Finite, not negative, and the covariance must fit the two variances (positive semidefinite).

Result: the pair `(amplitude, phase)` of standard uncertainties. The phase uncertainty is in radians.

Not in this language: `zoom_fft_u`: Blood 0.0.25 cannot make a mutable tuple of two slice views, which its output argument needs; `zoom_fft_u_f32`: the same reason; the number forms with the endings `_ratio`, `_i64`, `_u` and `_propagate`: they need the shared number types as a Blood package; `czt_batch_ratio`, `czt_direct_ratio`, `czt_ratio`, `frft_ratio` and `zoom_fft_ratio`: they are number forms with the ending `_ratio`.

## Release notes

- 0.1.0: first release of the Blood package. It has the functions above, each with an `f64` and an `f32` form. See the changelog for the list of changes.

## Source

The source of the package is the folder [blood/czt](https://github.com/ricemath/ricemath-czt/tree/main/blood/czt).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
