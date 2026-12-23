# ricemath-czt

Chirp z-transform for f32 and f64: the spectrum on any arc or spiral of the z-plane, and a zoom into one frequency band with as many points as you want. no_std, no allocation, bit-identical on every platform through libm.

## Status

Started. Nothing is published. `PLAN.md` lists the functions that follow.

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

## C library

`capi/` has a C library and a generated header. See `docs/c-api.md`.

## JavaScript and TypeScript

`wasm/` builds the local package `@ricemath/czt` for browsers and Node.
See [wasm/js/README.md](wasm/js/README.md) for installation, functions and errors.

## Python

`python/` has the local package `pyrmathczt` over the C library.
See [python/README.md](python/README.md) for installation, functions and errors.

## Limits

No general FFT library: the internal FFT is private, because `rustfft` serves that need. no two-dimensional transform, no threads.

## Licence

MIT OR Apache-2.0. See `PROVENANCE.md` for the sources.
