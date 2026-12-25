# ricemath-czt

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

<!-- bibliography-line --> Sources: 11 of 16 public functions show their method and sources; 5 are open gaps. See the [bibliography](docs/pages/bibliography.md).

## Status

Started. The crate is public as 0.1.0. `PLAN.md` lists the functions that follow.

## Example

```rust
use ricemath_czt::{Complex, czt_direct};
let x = [Complex::new(1.0, 0.0), Complex::new(1.0, 0.0)];
let mut out = [Complex::new(0.0, 0.0); 2];
czt_direct(&x, 0.0, 0.5, &mut out).unwrap();
assert_eq!(out[0].re, 2.0);
```

## Functions

- `czt_direct`, `czt`, `czt_scratch_len`, `czt_spiral`, `zoom_fft`, `band_frequencies`, type `Complex`
- `frft`, `frft_inverse`, `dtft_band` for real and complex samples, `czt_batch`
- `czt_u`, `zoom_fft_u`, `frft_u`, `dtft_band_u`, `amplitude_phase_u`, type `Variance`

See [docs/fourier-extensions.md](docs/fourier-extensions.md) for formulas, buffer sizes and uncertainty rules.

Each function has a spec file in `spec/`. The measured error against the fixtures is in `docs/validation-report.json`.

## C library

`capi/` has a C library and a generated header. See `docs/c-api.md`.

A pure Go port of every function is in `go/` (package `czt`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).
A native Ada 2022 port of every function is in `ada/` (crate `ricemath_czt`, generic over the float type, errors as values).
- [Excel XLL](docs/excel-xll.md)
- MATLAB and Octave functions `ricemath.czt` over one MEX gateway: [docs/matlab.md](docs/matlab.md)
- Perl module `Math::RiceMath::Czt` over the C library with FFI::Platypus: [docs/perl.md](docs/perl.md)

## JavaScript and TypeScript

`wasm/` builds the local package `@ricemath/czt` for browsers and Node.
See [wasm/js/README.md](wasm/js/README.md) for installation, functions and errors.

- [Excel add-in](docs/excel.md)

## Python

`python/` has the local package `pyrmathczt` over the C library.
See [python/README.md](python/README.md) for installation, functions and errors.

## Limits

No general FFT library: the internal FFT is private, because `rustfft` serves that need. no two-dimensional transform, no threads.

## Licence

MIT OR Apache-2.0. See `PROVENANCE.md` for the sources.

## Fortran

Use the [Fortran module](fortran/README.md) for both precisions and optional uncertainties.
The gate needs gfortran and fpm on PATH or in `$HOME/.local/rlang/bin`.

## COBOL

Use the [COBOL copybooks and examples](cobol/README.md) with GnuCOBOL 3 or later.
The gate needs `cobc` on PATH.
