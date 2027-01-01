# ricemath-czt

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-czt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-czt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-czt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-czt/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-czt/blob/main/blood/README.md)

This library finds which [frequencies](https://en.wikipedia.org/wiki/Frequency) a sampled signal contains, and it lets you pick the frequencies yourself. You can look at a narrow band in fine detail, or follow a spiral in the [complex plane](https://en.wikipedia.org/wiki/Complex_plane), and not only the usual evenly spaced list of the [discrete Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform).

It is a [chirp z-transform](https://en.wikipedia.org/wiki/Chirp_Z-transform) for f32 and f64. It is no_std, uses no allocation and gives the same bits on every platform through libm.

**What you can do with it:**
- Find the spectrum of a signal at any list of equally spaced frequencies: `czt`, or `czt_direct` for a short input.
- Zoom into one band of a real signal with as many points as you want: `zoom_fft`, with `band_frequencies` for the axis.
- Get the discrete Fourier transform and its inverse: `frft` and `frft_inverse`.
- Take the spectrum of real or complex samples on a band: `dtft_band`.
- Transform many signals of the same length in one call: `czt_batch`.
- Look at points on a spiral: `czt_spiral`.
- Find the uncertainty of each output value: `czt_u`, `zoom_fft_u`, `frft_u`, `dtft_band_u` and `amplitude_phase_u`.

See the [library page](docs/pages/functions.md) for plain-words explanations, drawings and the details of each function.
The [guide to numbers with an uncertainty](docs/guide/numbers-with-an-uncertainty.md) shows the plain call and the uncertain call side by side.

The [bibliography](docs/pages/bibliography.md) names the source of each function.

## Number types

The plain form `name` uses `f64`. The same generic function takes `f32` when its inputs use `f32`; conversion to `f32` rounds once. The `name_u` form takes measured numbers with uncertainty. The `name_ratio` form takes integers and exact ratios. A ratio result is exact only when its listed formula uses exact rational arithmetic; otherwise inputs are rounded once and the plain result is returned. A 64-bit integer that `f64` cannot hold is an error. The list is in [docs/number-forms.tsv](docs/number-forms.tsv).

For two unit samples at frequencies 0 and 0.5, the plain `czt` result is `[2, 0]`. Calling `czt` with `f32` inputs gives `[2, 0]` in `f32`. The `czt_u` form with zero measurement uncertainty gives values `[2, 0]` and variances `[0, 0]`. The `czt_ratio` form with exact inputs `0` and `1/2` gives `[2, 0]`.

## Install

See the [task guides](docs/guide/index.md) to choose a function and run an example.

Add the crate to your project:

```sh
cargo add ricemath-czt
```

The crate needs Rust 1.85 or later. For use without the standard library, turn off the default features: `cargo add ricemath-czt --no-default-features`.

## Quick start

This program finds the spectrum of two equal samples at two frequencies.

```rust
use ricemath_czt::{Complex, czt_direct};
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let x = [Complex::new(1.0_f64, 0.0), Complex::new(1.0, 0.0)];
    let mut out = [Complex::new(0.0, 0.0); 2];
    czt_direct(&x, 0.0, 0.5, &mut out)?;
    let mut stdout = std::io::stdout();
    writeln!(stdout, "out[0] = {:.3}", out[0].re)?;
    writeln!(stdout, "out[1] is zero: {}", out[1].re.abs() < 1e-12)?;
    Ok(())
}
```

It prints:

```text
out[0] = 2.000
out[1] is zero: true
```

## Functions

- `czt_direct`, `czt`, `czt_scratch_len`, `czt_spiral`, `zoom_fft`, `band_frequencies`, type `Complex`
- `frft`, `frft_inverse`, `dtft_band` for real and complex samples, `czt_batch`
- `czt_u`, `zoom_fft_u`, `frft_u`, `dtft_band_u`, `amplitude_phase_u`, type `Variance`

The [library page](docs/pages/functions.md) explains each function in plain words.
See [docs/fourier-extensions.md](docs/fourier-extensions.md) for formulas, buffer sizes and uncertainty rules.
The measured error against the fixtures is in `docs/validation-report.json`.

## Other languages

The list of languages is at the top of this page. Each language has its own page.

- C: a C library and a generated header. See [docs/c-api.md](docs/c-api.md).
- Go: a pure Go port of every function (package `czt`, standard library only, `float32` and `float64`). See [go/README.md](go/README.md).
- Ada: a native Ada 2022 port of every function (crate `ricemath_czt`, generic over the float type, errors as values). See [docs/ada.md](docs/ada.md).
- Excel: the [Excel add-in](docs/excel.md) and the [Excel XLL](docs/excel-xll.md).
- MATLAB and Octave: functions `ricemath.czt` over one MEX gateway. See [docs/matlab.md](docs/matlab.md).
- Perl: module `Math::RiceMath::Czt` over the C library with FFI::Platypus. See [docs/perl.md](docs/perl.md).
- JavaScript and TypeScript: the package `@ricemath/czt` for browsers and Node. See [wasm/js/README.md](wasm/js/README.md).
- Python: the package `pyrmathczt` over the C library. See [python/README.md](python/README.md).
- Fortran: the [Fortran module](fortran/README.md) for both precisions and optional uncertainties.
- COBOL: the [COBOL copybooks and examples](cobol/README.md) for GnuCOBOL 3 or later.

## Limits

No general FFT library: the internal FFT is private, because `rustfft` serves that need. There is no two-dimensional transform and no threads.

## Licence

MIT OR Apache-2.0.

## Release notes

- 0.1.0: the first release. It has `czt_direct`, `czt`, `zoom_fft`, `frft`, `frft_inverse`, `dtft_band`, `czt_batch` and the uncertainty functions `czt_u`, `zoom_fft_u`, `frft_u` and `dtft_band_u`. The fast transform is faster than before, with bit-identical results.
- Next: the list of changes is in [CHANGELOG.md](CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
