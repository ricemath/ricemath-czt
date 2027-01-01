# ricemath-czt

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-czt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-czt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-czt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-czt/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-czt/blob/main/blood/README.md)

Each language has each function of the C header, except the cases in [docs/language-coverage.md](https://github.com/ricemath/ricemath-czt/blob/main/docs/language-coverage.md): R, Excel, Excel XLL and Ada have no separate 32-bit functions, and JavaScript gives the real-sample band transform with `real = true`. The gate checks this.

## In plain words

This library finds which [frequencies](https://en.wikipedia.org/wiki/Frequency) a sampled signal contains, and it lets you pick the frequencies yourself. You can look at a narrow band in fine detail, or follow a spiral in the [complex plane](https://en.wikipedia.org/wiki/Complex_plane), and not only the usual evenly spaced list of the <abbr title="the standard way to turn a list of samples into a list of frequency values">discrete Fourier transform</abbr>.

**What you can do with it:**
- Find the [spectrum](https://en.wikipedia.org/wiki/Frequency_spectrum) of a signal at any list of equally spaced frequencies: [czt](#czt), or [czt_direct](#czt_direct) for a short input.
- Zoom into one band of a real signal, for example 1 kHz to 3 kHz, with as many points as you want: [zoom_fft](#zoom_fft). [band_frequencies](#band_frequencies) gives the frequency of each point.
- Get the usual discrete Fourier transform and its inverse: [frft](#frft) and [frft_inverse](#frft_inverse).
- Take the spectrum of real or complex samples on a band in cycles per sample: [dtft_band](#dtft_band).
- Transform many signals of the same length in one call: [czt_batch](#czt_batch).
- Look at the signal at points on a spiral, so that a decaying or growing signal shows its rate: [czt_spiral](#czt_spiral).
- Find how much the output can vary when each sample has an uncertainty: [czt_u](#czt_u), [zoom_fft_u](#zoom_fft_u), [frft_u](#frft_u) and [dtft_band_u](#dtft_band_u). Then turn one result into an amplitude and a phase with their uncertainties: [amplitude_phase_u](#amplitude_phase_u).
- Read the [guide to numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md): what `std_dev` means, and the plain and uncertain calls side by side.

**Who uses it:**
- Signal-processing engineers, who need to see a narrow band of a long recording, for example the sidebands near one carrier tone of a radio signal.
- Vibration and acoustics engineers, who read the exact frequency of a machine tone, so that a small drift shows early.
- Measurement scientists, who must state how large the uncertainty of each spectrum value is.
- Embedded-systems developers, who want a small library that needs no memory allocation and gives the same bits on every platform.

**Main topics:**
- [Chirp Z-transform](https://en.wikipedia.org/wiki/Chirp_Z-transform): the transform of the library. It is the sum of the signal times a complex wave at each frequency that you choose.
- [Discrete Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform): the usual evenly spaced spectrum. The library gives it as a special case.
- [Fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform): the quick way to compute the sum. The library has its own, for lengths that are a power of two.
- [Bluestein's algorithm](https://en.wikipedia.org/wiki/Bluestein%27s_FFT_algorithm): the trick that turns the sum at any frequencies into a convolution that the fast transform can do.
- [Z-transform](https://en.wikipedia.org/wiki/Z-transform): the sum of the signal at points of the complex plane. The unit circle gives the spectrum. Other points give a spiral.
- [Discrete-time Fourier transform](https://en.wikipedia.org/wiki/Discrete-time_Fourier_transform): the spectrum of a sampled signal at every frequency. The library samples a part of it.
- [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): how the uncertainty of the samples becomes the uncertainty of the spectrum.

**A small example.** Two samples, both 1. At the frequency 0 the two samples add up to 2. At the frequency 0.5 cycles for each sample they cancel, so the result is 0 (the code allows an error of 1e-15). These numbers come from the first example in the code.

```rust
use ricemath_czt::{Complex, czt_direct};
let x = [Complex::new(1.0, 0.0), Complex::new(1.0, 0.0)];
let mut out = [Complex::new(0.0, 0.0); 2];
czt_direct(&x, 0.0, 0.5, &mut out).unwrap(); // frequencies 0 and 0.5
assert_eq!(out[0].re, 2.0);
assert!(out[1].re < 1e-15 && out[1].re > -1e-15);
```

![Two pictures of the complex plane. Left: the unit circle with five points on one arc, where czt, czt_direct and zoom_fft look at the signal. Right: points on an inward spiral, where czt_spiral looks at the signal](../images/z-plane-paths.svg)

## Number types

The plain form `name` uses `f64`. The same generic function takes `f32` when its inputs use `f32`; conversion to `f32` rounds once. The `name_u` form takes measured numbers with uncertainty. The `name_ratio` form takes integers and exact ratios. A ratio result is exact only when its listed formula uses exact rational arithmetic; otherwise inputs are rounded once and the plain result is returned. A 64-bit integer that `f64` cannot hold is an error. The list is in [docs/number-forms.tsv](../number-forms.tsv).

For two unit samples at frequencies 0 and 0.5, `czt` returns `[2, 0]`; `czt` with `f32` inputs returns `[2, 0]` in `f32`. With zero measurement uncertainty, `czt_u` returns values `[2, 0]` and variances `[0, 0]`. With exact inputs 0 and 1/2, `czt_ratio` returns `[2, 0]`.

## Words to know

- **[Frequency](https://en.wikipedia.org/wiki/Frequency)**: how often something repeats. This library gives it in cycles for each sample, or in the unit of the sampling rate (for example [hertz](https://en.wikipedia.org/wiki/Hertz)).
- **Cycles for each sample**: the frequency divided by the [sampling rate](https://en.wikipedia.org/wiki/Sampling_(signal_processing)#Sampling_rate). The value 0.5 means one cycle for every two samples. The functions accept `-1` to `1`.
- **[Sampling rate](https://en.wikipedia.org/wiki/Sampling_(signal_processing)#Sampling_rate)** (`rate`): how many samples you take each second.
- **[Spectrum](https://en.wikipedia.org/wiki/Frequency_spectrum)**: the list of values that tells how much of each frequency the signal contains.
- **[Complex number](https://en.wikipedia.org/wiki/Complex_number)**: a number with a real part (`re`) and an imaginary part (`im`). The type is `Complex`.
- **[Complex plane](https://en.wikipedia.org/wiki/Complex_plane)** (the z-plane): the flat picture where each complex number is a point.
- **[Unit circle](https://en.wikipedia.org/wiki/Unit_circle)**: the circle of radius 1 in the complex plane. The points on it are the pure frequencies.
- **[Z-transform](https://en.wikipedia.org/wiki/Z-transform)**: the sum of a signal at a point of the complex plane.
- **[Chirp Z-transform](https://en.wikipedia.org/wiki/Chirp_Z-transform)** (CZT): the Z-transform at points along an arc or a spiral. A <abbr title="a wave whose frequency changes steadily with time">chirp</abbr> is the helper wave that makes the fast method work.
- **[Discrete Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform)** (DFT): the spectrum at n evenly spaced frequencies for n samples.
- **[Fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform)** (FFT): a quick way to compute the DFT.
- **[Convolution](https://en.wikipedia.org/wiki/Convolution)**: the sum that slides one list over another. The fast method turns the CZT into a convolution.
- **<abbr title="a work area that the caller gives to the function, so that the library needs no memory allocation">Scratch</abbr>**: the work buffer (`scratch`) that you pass in. [czt_scratch_len](#czt_scratch_len) says how long it must be.
- **[Amplitude](https://en.wikipedia.org/wiki/Amplitude)** and **[phase](https://en.wikipedia.org/wiki/Phase_(waves))**: the size of a spectrum value, and the angle of its wave. The phase is in [radians](https://en.wikipedia.org/wiki/Radian).
- **[Standard uncertainty](https://en.wikipedia.org/wiki/Standard_deviation)** (`std_dev`): the size of the likely error of a sample.
- **[Variance](https://en.wikipedia.org/wiki/Variance)** and **[covariance](https://en.wikipedia.org/wiki/Covariance)**: the square of that size, and how two errors move together. The type is `Variance`, with `re`, `im` and `cov`.
- **[Floating-point number](https://en.wikipedia.org/wiki/Floating-point_arithmetic)** (`f32`, `f64`): a computer number of single or double [precision](https://en.wikipedia.org/wiki/Double-precision_floating-point_format). The trait `Float` stands for both.
- **[Round-off error](https://en.wikipedia.org/wiki/Round-off_error)**: the small error of each computer calculation.
- **<abbr title="a Rust crate that does not need the operating system or a heap, so that it also runs on small chips">no_std</abbr>**: the library uses no operating system services and no memory allocation.

## How the parts fit together

![A map of the functions. czt is in the centre. dtft_band, frft, frft_inverse and zoom_fft call it. czt_batch and czt_direct give the same result. The functions that end in _u add uncertainties. amplitude_phase_u takes one of their results](../images/call-map.svg)

- **Core:** [czt](#czt) is the main function. [czt_direct](#czt_direct) gives the same result by the plain sum, and is the reference. [czt_scratch_len](#czt_scratch_len) says how long the `scratch` buffer must be. [czt_batch](#czt_batch) does many rows at once.
- **Spiral:** [czt_spiral](#czt_spiral) is for points that leave the unit circle. It uses the plain sum.
- **Bands:** [zoom_fft](#zoom_fft) (real samples) and [dtft_band](#dtft_band) (real or complex samples) look at one band. [band_frequencies](#band_frequencies) gives the frequency of each output.
- **Fractional sums:** [frft](#frft) is [czt](#czt) with a start of 0. [frft_inverse](#frft_inverse) undoes it.
- **Uncertainty:** [czt_u](#czt_u), [zoom_fft_u](#zoom_fft_u), [frft_u](#frft_u) and [dtft_band_u](#dtft_band_u) are the plain functions plus the variance of each output. [amplitude_phase_u](#amplitude_phase_u) comes last.
- **The usual order of calls:** 1. Choose the band. 2. Call [czt_scratch_len](#czt_scratch_len) and make the buffers. 3. Call [czt](#czt) or a band function. 4. For uncertainty, call the `_u` form in step 3, then [amplitude_phase_u](#amplitude_phase_u).
- **Which to use:** use [czt](#czt) for long inputs and [czt_direct](#czt_direct) for short ones or to check a result. Use [zoom_fft](#zoom_fft) when you know the band in hertz. Use [dtft_band](#dtft_band) or [czt](#czt) when you know it in cycles per sample.

![A band of a spectrum, drawn first with few points and then with many points between the low and the high frequency, as zoom_fft gives them](../images/zoom-band.svg)

## Transforms

### czt

**Sources:** derived; method: [czt](../methods/fast.md#czt); works: bluestein1970, rabiner1969. See the [bibliography](bibliography.md).

**In plain words:** Finds the spectrum of a signal at frequencies that you choose, and does it fast. Use it for long inputs.

**Inputs:**
- `x`: the complex samples. At least 1. Each part must be finite.
- `start`: the first frequency, in cycles for each sample. Finite, from -1 to 1.
- `step`: the gap between two frequencies, in cycles for each sample. Finite, from -1 to 1.
- `out`: the output slice. Its length sets how many frequencies you get. An empty slice does nothing.
- `scratch`: the work buffer, at least [czt_scratch_len](#czt_scratch_len)`(x.len(), out.len())` items.

**Result:** `out[k]` is the sum over n of `x[n]` times `e^(-2 pi i n (start + k step))`.

**It fails when:** `x` is empty, or `scratch` is too short (a length error); `x`, `start` or `step` is not finite, or `start` or `step` is outside -1 to 1 (an input error); the scratch length does not fit in `usize` (an overflow error). `out` is then unchanged.

**Method:** Bluestein's method with a private power-of-two FFT.

**More detail:** Each output value says how much of one frequency the signal has, as a complex number: its size is the amplitude and its angle is the phase. The sum is the [chirp z-transform](https://en.wikipedia.org/wiki/Chirp_Z-transform) on the unit circle. [Bluestein's method](https://en.wikipedia.org/wiki/Bluestein%27s_FFT_algorithm) rewrites the sum as a [convolution](https://en.wikipedia.org/wiki/Convolution) that a [fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform) can do. The time is about `(n + m) log (n + m)` for `n` inputs and `m` outputs. The code reduces the chirp phase modulo 2 in exact fixed-point numbers, so that it keeps its digits for large `k`.

**How it fits:** [czt_direct](#czt_direct) gives the same values by the slow sum. Call [czt_scratch_len](#czt_scratch_len) to size `scratch`. [zoom_fft](#zoom_fft), [frft](#frft) and [dtft_band](#dtft_band) call it, and [czt_batch](#czt_batch) does many rows.

### czt_direct

**Sources:** definition; method: [czt_direct](../methods/direct.md#czt_direct); works: rabiner1969. See the [bibliography](bibliography.md).

**In plain words:** Finds the spectrum of a signal at frequencies that you choose, by adding up the plain sum. Use it for short inputs, for a few frequencies, or to check [czt](#czt).

**Inputs:**
- `x`: the complex samples. At least 1. Each part must be finite.
- `start`: the first frequency, in cycles for each sample. Finite, from -1 to 1.
- `step`: the gap between two frequencies, in cycles for each sample. Finite, from -1 to 1.
- `out`: the output slice. Its length sets how many frequencies you get.

**Result:** `out[k]` is the sum over n of `x[n]` times `e^(-2 pi i n (start + k step))`. `start = 0` and `step = 1 / x.len()` give the usual discrete Fourier transform.

**It fails when:** `x` is empty (a length error); `x`, `start` or `step` is not finite, or `start` or `step` is outside -1 to 1 (an input error). `out` is then unchanged.

**Method:** The defining sum. The work is `x.len() * out.len()`.

**More detail:** The sum adds, for each frequency, every sample times a complex wave of that frequency. A result with a large real part means that the signal has much of that frequency. The method is the definition of the [discrete-time Fourier transform](https://en.wikipedia.org/wiki/Discrete-time_Fourier_transform) at the frequencies you choose. It is simple and slow. The library uses it as the reference for [czt](#czt). The code removes whole turns from the angle before it takes sine and cosine.

**How it fits:** [czt](#czt) gives the same values faster on long inputs. [czt_spiral](#czt_spiral) allows points off the unit circle. [dtft_band](#dtft_band) takes real samples too.

### czt_scratch_len

**Sources:** definition; method: [czt_scratch_len](../methods/fast.md#czt_scratch_len); works: none. See the [bibliography](bibliography.md).

**In plain words:** Tells you how long the `scratch` buffer must be for [czt](#czt). Call it before you make the buffer.

**Inputs:**
- `n`: the number of input samples. Must be at least 1 to get a length.
- `m`: the number of output values. Must be at least 1 to get a length.

**Result:** Twice the smallest power of two that is at least `n + m - 1`. For example, `n = 5` and `m = 4` give 16. The length counts complex items.

**It fails when:** it never fails. It returns `None` when `n` or `m` is 0, or when the length does not fit in `usize`.

**Method:** Add, take the next power of two, double.

**More detail:** The fast method needs two work arrays of a power-of-two length, at least `n + m - 1`, because the [fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform) of the code works on such lengths. The result is twice that length. The functions that convert their input first, such as [dtft_band](#dtft_band) and [czt_batch](#czt_batch), need more items on top: see their sections.

**How it fits:** Use it before [czt](#czt), [czt_batch](#czt_batch), [frft](#frft) and [dtft_band](#dtft_band).

### czt_batch

**Sources:** gap: entry and method section not written yet; a later part of this row. See the [bibliography](bibliography.md).

**In plain words:** Finds the spectrum of many signals of the same length in one call. Use it when you have many rows of data.

**Inputs:**
- `x`: the complex samples of all rows, one row after the other. Its length is a positive multiple of `n`.
- `n`: the samples in each row. Must be positive.
- `start`, `step`: as in [czt](#czt), in cycles for each sample, from -1 to 1.
- `out`: the output of all rows. Its length is a multiple of the number of rows. Each output row has `m = out.len() / rows` values.
- `scratch`: at least `czt_scratch_len(n, m) + n + m` items for a nonempty output.

**Result:** Each output row has the same bits as one call of [czt](#czt) on the same input row.

**It fails when:** `n` is 0 (an input error); `x` or `out` has a wrong length, or `scratch` is too short (length errors); the sizes do not fit in `usize` (an overflow error). The rules for samples and frequencies are those of [czt](#czt). The output is unchanged.

**Method:** The same method as [czt](#czt). The kernel FFT is computed once for all rows.

**More detail:** Each row is a separate signal, and each gets the same frequencies. The chirp factors and the [FFT](https://en.wikipedia.org/wiki/Fast_Fourier_transform) of the kernel do not depend on the signal. So the code makes them once and reuses them. This saves time when there are many rows. The values are the same as with [czt](#czt), bit for bit.

**How it fits:** It gives the same result as many calls of [czt](#czt). Use [czt_scratch_len](#czt_scratch_len) for the first part of the scratch size.

### czt_spiral

**Sources:** definition; method: [czt_spiral](../methods/spiral.md#czt_spiral); works: rabiner1969. See the [bibliography](bibliography.md).

**In plain words:** Finds the spectrum of a signal at points on a spiral. Use it when the signal grows or decays and you need points off the unit circle.

**Inputs:**
- `x`: the complex samples. At least 1. Each part must be finite.
- `a`: the first point of the spiral, a complex number. Finite and not zero.
- `w`: the step factor of the spiral, a complex number. Finite and not zero.
- `out`: the output slice. An empty slice is valid.
- `scratch`: at least `out.len()` items.

**Result:** `out[k]` is the sum over n of `x[n] a^(-n) w^(k n)`, which is the sum of `x[n] z_k^(-n)` at the point `z_k = a w^(-k)`.

**It fails when:** `x` is empty, or `scratch` is too short (a length error); a part of `x`, `a` or `w` is not finite, or `a` or `w` is zero (an input error); a needed inverse, power, term or sum is not finite (an overflow error). `out` is then unchanged.

**Method:** The defining sum, in `x.len() * out.len()` time. Powers are formed by repeated multiplication.

**More detail:** If `|w|` is 1, the points lie on a circle of radius `|a|`, as in [czt_direct](#czt_direct). If `|w|` is not 1, the points spiral in or out, and the powers grow or shrink exponentially with `k n`. Then the [round-off error](https://en.wikipedia.org/wiki/Round-off_error) grows with `n (k + 1)` times the machine epsilon, times the sum of the absolute sizes of the terms, and cancellation can make the relative error large. Underflow can lose small terms. This is the [z-transform](https://en.wikipedia.org/wiki/Z-transform) on a spiral. In the example of the code, `x = [1, 1]`, `a = 1` and `w = 0.5` give `[2, 1.5, 1.25]`.

**How it fits:** [czt_direct](#czt_direct) and [czt](#czt) do the same job on the unit circle. This function has no fast form in the library.

## Frequency bands

### band_frequencies

**Sources:** definition; method: [band_frequencies](../methods/zoom.md#band_frequencies); works: none. See the [bibliography](bibliography.md).

**In plain words:** Writes the list of frequencies of a band, equally spaced. Use it as the axis of a plot of a [zoom_fft](#zoom_fft) result.

**Inputs:**
- `low`: the first frequency. Finite, not negative.
- `high`: the last frequency. Finite, greater than `low`.
- `include_high`: true if the last output must be `high`.
- `out`: the output slice. An empty slice does nothing.

**Result:** `out[k] = low + (high - low) k / d`, where `d = m - 1` if `include_high` and `d = m` if not (`m` is `out.len()`). One output is `low`. The last output is exactly `high` if `include_high` and `m > 1`. Example: `low = 1`, `high = 3`, 3 outputs, with `include_high` gives `[1, 2, 3]`.

**It fails when:** `low` is not finite or is negative, or `high` is not finite or not greater than `low` (an input error). `out` is then unchanged.

**Method:** Equal steps from `low`.

**More detail:** The unit is the unit that you give, for example hertz. It must be the same unit as `rate` in [zoom_fft](#zoom_fft). With `include_high` false, the band is half open: `high` is not an output, so that two bands can follow one another without a repeated point. This is the same grid that [zoom_fft](#zoom_fft) uses.

**How it fits:** Call it with the same `low`, `high`, `include_high` and length as [zoom_fft](#zoom_fft) to label its outputs.

### zoom_fft

**Sources:** derived; method: [zoom_fft](../methods/zoom.md#zoom_fft); works: bluestein1970. See the [bibliography](bibliography.md).

**In plain words:** Zooms into one band of a real signal. It gives the spectrum between two frequencies with as many points as you want.

**Inputs:**
- `x`: the real samples. At least 1. Finite.
- `low`: the first frequency of the band. Finite, not negative.
- `high`: the last frequency. Greater than `low` and not above `rate`.
- `rate`: the sampling rate. Finite, positive. Same unit as `low` and `high`.
- `include_high`: true if the last output must be at `high`.
- `out`: the complex output. Its length is the number of points.
- `scratch`: at least `x.len() + czt_scratch_len(x.len(), out.len())` complex items for a nonempty output.

**Result:** `out[k]` is the sum over n of `x[n] exp(-2 pi i n f[k] / rate)`, where `f[k]` is the grid of [band_frequencies](#band_frequencies). One output is at `low`. An empty output does nothing after the input checks.

**It fails when:** `x`, `low`, `high` or `rate` breaks a rule (an input error); `x` is empty, or `scratch` is too short (a length error); the scratch length does not fit in `usize` (an overflow error). `out` is then unchanged.

**Method:** [czt](#czt) with `start = low / rate` and `step = (high - low) / rate` divided by the number of intervals.

**More detail:** A plain FFT gives few points in a band if the signal is short. This function computes new points only in the band that you care about, so you see a peak in fine detail. The result does not add information that the samples lack: the [resolution](https://en.wikipedia.org/wiki/Spectral_resolution) is still set by the length of the recording. It only lets you read the spectrum between the usual FFT points.

**How it fits:** It calls [czt](#czt). [band_frequencies](#band_frequencies) gives the frequency of each output. [dtft_band](#dtft_band) takes the band in cycles per sample and accepts complex samples. [zoom_fft_u](#zoom_fft_u) adds uncertainties.

### dtft_band

**Sources:** definition; method: [dtft_band](../methods/band.md#dtft_band); works: none. See the [bibliography](bibliography.md).

**In plain words:** Finds the spectrum of real or complex samples at equally spaced frequencies, with the band given in cycles for each sample.

**Inputs:**
- `x`: real or complex samples. At least 1. Finite.
- `start`: the first frequency, in cycles for each sample. Finite, from -1 to 1.
- `step`: the gap between frequencies, in cycles for each sample. Finite, from -1 to 1.
- `out`: the complex output. Its length is the number of points.
- `scratch`: at least `x.len() + czt_scratch_len(x.len(), out.len())` complex items. An empty output needs no scratch.

**Result:** `out[k]` is the sum over j of `x[j] exp(-2 pi i j (start + k step))`.

**It fails when:** the rules of [czt](#czt) are broken, or `scratch` is too short for the converted input. The output is unchanged.

**Method:** Converts the samples to complex numbers, then calls [czt](#czt).

**More detail:** This is a part of the [discrete-time Fourier transform](https://en.wikipedia.org/wiki/Discrete-time_Fourier_transform), sampled at your frequencies. The frequencies can cross a period boundary: they are periodic with period 1. The trait `Sample` lets one function take real or complex input.

**How it fits:** It is [czt](#czt) with real input allowed. [zoom_fft](#zoom_fft) takes the band in hertz. [dtft_band_u](#dtft_band_u) adds uncertainties.

### dtft_band_real

**In plain words:** Finds the spectrum of real samples at equally spaced frequencies, with the band given in cycles for each sample.

**Inputs:**
- `x`: real samples. At least 1. Finite.
- `start`, `step`: as for [dtft_band](#dtft_band).
- `out`: the complex output. Its length is the number of points.
- `scratch`: as for [dtft_band](#dtft_band).

**Result:** As [dtft_band](#dtft_band) with real input.

**It fails when:** a rule of [dtft_band](#dtft_band) is broken. The output is unchanged.

**How it fits:** It is [dtft_band](#dtft_band) for real samples only. [dtft_band_real_u](#dtft_band_real_u) adds uncertainties.

**Excel, Perl and Excel XLL:** Each folder has the same function. The Excel form is `CZT.DTFT_BAND_REAL`.

## Fractional sums

### frft

**Sources:** definition; method: [frft](../methods/band.md#frft); works: bailey1991. See the [bibliography](bibliography.md).

**In plain words:** Finds the spectrum with one frequency step `alpha`. At `alpha = 1/n` it gives the usual discrete Fourier transform.

**Inputs:**
- `x`: the complex samples. At least 1. Finite.
- `alpha`: the frequency step, in cycles for each sample. Finite, from -1 to 1.
- `out`: the output. Its length need not equal the length of `x`.
- `scratch`: as for [czt](#czt).

**Result:** `out[k]` is the sum over j of `x[j] exp(-2 pi i j k alpha)`.

**It fails when:** `alpha` is not finite or is outside -1 to 1 (an input error), or a rule of [czt](#czt) is broken. The output is unchanged.

**Method:** [czt](#czt) with `start = 0` and `step = alpha`.

**More detail:** This is the fractional Fourier sum of Bailey and Swarztrauber. It is not the <abbr title="the rotation of the time-frequency plane, used in optics">fractional Fourier transform of optics</abbr>. With `n` outputs and `alpha = 1/n`, it is the [discrete Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform). Other values of `alpha` give a finer or a coarser grid of frequencies.

**How it fits:** [frft_inverse](#frft_inverse) undoes the case `alpha = 1/n`. [frft_u](#frft_u) adds uncertainties.

### frft_inverse

**Sources:** derived; method: [frft_inverse](../methods/band.md#frft_inverse); works: bailey1991. See the [bibliography](bibliography.md).

**In plain words:** Goes back from a spectrum to the signal. It inverts [frft](#frft) at `alpha = 1/n`.

**Inputs:**
- `x`: the complex spectrum of length `n`.
- `out`: the output. Its length must be `n`.
- `scratch`: as for [czt](#czt).

**Result:** The inverse discrete Fourier transform: the sum with `alpha = -1/n`, with each output divided by `n`.

**It fails when:** `out` has another length than `x` (a length error that names `out`), or a rule of [czt](#czt) is broken. The output is unchanged.

**Method:** [czt](#czt) with `step = -1/n`, then a division by `n`.

**More detail:** The [discrete Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform) followed by this inverse gives back the first signal, up to round-off error. In the example of the code, the spectrum `[2, 0]` gives a signal with `y[1] = 1`.

**How it fits:** It pairs with [frft](#frft) at `alpha = 1/n`. Both call [czt](#czt).

## Uncertainty

All functions of this group take `std_dev`: the standard uncertainty of each sample, finite and not negative. Give one value for all samples, or one for each sample. The real and imaginary parts of each sample are independent. `variance` has the same length as `out`, and each item has `re`, `im` and `cov` (squared units of the samples). The output values are the same as those of the plain function.

### czt_u

**Sources:** gap: entry and method section not written yet; a later part of this row. See the [bibliography](bibliography.md).

**In plain words:** Does [czt](#czt) and also tells how uncertain each output value is, when the samples are uncertain.

**Inputs:**
- `x`: the complex samples, as for [czt](#czt).
- `std_dev`: complex pairs, with the real and imaginary standard uncertainties. One pair for all, or one for each sample.
- `start`, `step`: as for [czt](#czt).
- `out`, `variance`: the outputs, of the same length.
- `scratch`: at least `n + m + czt_scratch_len(n, m)` complex items.

**Result:** The values of [czt](#czt), and for each value the variance of the real part, the variance of the imaginary part and their covariance.

**It fails when:** a rule of [czt](#czt) is broken; `std_dev` has a wrong length or a negative or not finite item; `variance` has a wrong length. The output is unchanged for an input error.

**Method:** Squared kernels: one more [czt](#czt) at twice the frequency, in `O((n+m) log(n+m))` time.

**More detail:** The spectrum is a sum of the samples times fixed numbers, so it is a linear map. For a linear map, the variance of the output follows exactly from the variance of the input, as in [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). The code finds it from one more transform at twice the start and twice the step, and not from `n` times `m` terms. Zero input uncertainty gives zero output uncertainty. The code sets small negative variances, which round-off can cause, to zero.

**How it fits:** Pass one output item and its variance to [amplitude_phase_u](#amplitude_phase_u). [frft_u](#frft_u), [dtft_band_u](#dtft_band_u) and [zoom_fft_u](#zoom_fft_u) are the same idea for [frft](#frft), [dtft_band](#dtft_band) and [zoom_fft](#zoom_fft).

### frft_u

**Sources:** gap: entry and method section not written yet; a later part of this row. See the [bibliography](bibliography.md).

**In plain words:** Does [frft](#frft) and also tells how uncertain each output value is.

**Inputs:**
- `x`: the complex samples.
- `std_dev`: as for [czt_u](#czt_u).
- `alpha`: as for [frft](#frft).
- `out`, `variance`: the outputs, of the same length.
- `scratch`: as for [czt_u](#czt_u).

**Result:** The values of [frft](#frft) with their variances, as in [czt_u](#czt_u).

**It fails when:** a rule of [frft](#frft) or [czt_u](#czt_u) is broken. The output is unchanged for an input error.

**Method:** As [czt_u](#czt_u), with `start = 0` and `step = alpha`.

**More detail:** The result is the discrete Fourier transform with exact variances when `alpha = 1/n`. The values have the same bits as those of [frft](#frft). This is not the optics transform.

**How it fits:** It adds uncertainty to [frft](#frft), as [czt_u](#czt_u) does to [czt](#czt).

### dtft_band_u

**Sources:** gap: entry and method section not written yet; a later part of this row. See the [bibliography](bibliography.md).

**In plain words:** Does [dtft_band](#dtft_band) and also tells how uncertain each output value is.

**Inputs:**
- `x`: real or complex samples.
- `std_dev`: real values for real input, or pairs for complex input. One item for all, or one for each sample.
- `start`, `step`: as for [dtft_band](#dtft_band).
- `out`, `variance`: the outputs, of the same length.
- `scratch`: as for [czt_u](#czt_u).

**Result:** The values of [dtft_band](#dtft_band) with their variances.

**It fails when:** a rule of [dtft_band](#dtft_band) or [czt_u](#czt_u) is broken. The output is unchanged for an input error.

**Method:** As [czt_u](#czt_u).

**More detail:** For a real sample, the imaginary part has no uncertainty. The values have the same bits as those of [dtft_band](#dtft_band). The variance has squared sample units.

**How it fits:** It adds uncertainty to [dtft_band](#dtft_band). [czt_u](#czt_u) takes complex samples only.

### dtft_band_real_u

**In plain words:** Does [dtft_band_real](#dtft_band_real) and also tells how uncertain each output value is.

**Inputs:**
- `x`: real samples.
- `std_dev`: one real value for all samples, or one for each sample.
- `start`, `step`: as for [dtft_band](#dtft_band).
- `out`, `variance`: the outputs, of the same length.
- `scratch`: as for [czt_u](#czt_u).

**Result:** The values of [dtft_band_real](#dtft_band_real) with their variances. The imaginary part has no uncertainty.

**It fails when:** a rule of [dtft_band_real](#dtft_band_real) is broken. The output is unchanged for an input error.

**How it fits:** It is [dtft_band_u](#dtft_band_u) for real samples.

### zoom_fft_u

**Sources:** gap: entry and method section not written yet; a later part of this row. See the [bibliography](bibliography.md).

**In plain words:** Does [zoom_fft](#zoom_fft) and also tells how uncertain each output value is.

**Inputs:**
- `x`: the real samples.
- `std_dev`: one nonnegative finite value for each sample, or one for all.
- `low`, `high`, `rate`, `include_high`: as for [zoom_fft](#zoom_fft).
- `output`: a pair, `(values, variances)`, of the same length.
- `scratch`: as for [czt_u](#czt_u).

**Result:** The values of [zoom_fft](#zoom_fft) with their variances.

**It fails when:** a rule of [zoom_fft](#zoom_fft) or [czt_u](#czt_u) is broken. The output is unchanged for an input error.

**Method:** As [czt_u](#czt_u), with the start and step of [zoom_fft](#zoom_fft).

**More detail:** Use it for a measured real signal, when you know the noise of each sample. The values have the same bits as those of [zoom_fft](#zoom_fft). [band_frequencies](#band_frequencies) gives the frequency of each point.

**How it fits:** It adds uncertainty to [zoom_fft](#zoom_fft), as [czt_u](#czt_u) does to [czt](#czt).

### amplitude_phase_u

**Sources:** derived; method: [amplitude_phase_u](../methods/uncertainty.md#amplitude_phase_u); works: none. See the [bibliography](bibliography.md).

**In plain words:** Turns the uncertainty of one complex spectrum value into an uncertainty of its amplitude and of its phase.

**Inputs:**
- `value`: one complex output value. Finite.
- `variance`: its `Variance` record. Finite, not negative, and the covariance must fit the two variances (positive semidefinite).

**Result:** The pair `(amplitude, phase)` of standard uncertainties. The phase uncertainty is in radians. In the example of the code, `10 + 0i` with variances `0.01` and `0.04` gives an amplitude uncertainty of 0.1 and a phase uncertainty of 0.02.

**It fails when:** `value` is not finite, or `variance` is not valid (an input error that names `value` or `variance`); or the squared amplitude is not greater than the sum of the two variances, because the value is then zero within its uncertainty.

**Method:** First derivatives of amplitude and phase.

**More detail:** Amplitude and phase are not linear in the real and imaginary parts, so this result is an approximation of first order, unlike the variances of the linear sum. It is good when the value is large next to its uncertainty. A test in the repository checks it against a [Monte Carlo](https://en.wikipedia.org/wiki/Monte_Carlo_method) run with a fixed seed.

**How it fits:** Feed it an item from [czt_u](#czt_u), [frft_u](#frft_u), [dtft_band_u](#dtft_band_u) or [zoom_fft_u](#zoom_fft_u).

## Release notes

- 0.1.0: first release. See the [changelog](https://github.com/ricemath/ricemath-czt/blob/main/CHANGELOG.md) for the list of changes.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
