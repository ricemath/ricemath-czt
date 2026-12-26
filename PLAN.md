# PLAN: ricemath-czt

Status: seeded. The seed holds the error type, `czt_direct`, type `Complex`, the fixtures of every planned function and
the gate. The other functions come row by row. The crate and the Python package are published as 0.1.0.

Chirp z-transform for f32 and f64: the spectrum on any arc or spiral of the z-plane, and a zoom into one frequency band with as many points as you want. no_std, no allocation, bit-identical on every platform through libm.

## Functions

- `complex`: Complex (seed)
- `direct`: czt_direct(x, start, step, out) (seed)
- `fast`: czt_scratch_len(n, m) -> Option<usize>, czt(x, start, step, out, scratch: &mut [Complex<T>])
- `zoom`: zoom_fft(x: &[T], low, high, rate, include_high: bool, out, scratch), band_frequencies(low, high, include_high: bool, out: &mut [T])
- `spiral`: czt_spiral(x, a: Complex<T>, w: Complex<T>, out, scratch) (z_k = a w^-k, the sum is of x[n] z_k^-n)

Signatures are the short form: a function that can fail gives `Result<_, Error>`, `out` and `work` or
`scratch` are slices of the caller, and a float function is generic over the sealed trait `Float`.

## Limits of the scope

No general FFT library: the internal FFT is private, because `rustfft` serves that need. `czt_batch` repeats one transform for rows of the same length; there is no other batch. No two-dimensional transform, no threads.

## Design

- `no_std` with no allocation: the caller gives each buffer. No `unsafe`. Dependency: `libm` for each elementary function, so results have the same bits on every platform.
- An error names the argument and the rule. A function that returns an error leaves `out` unchanged where
  that costs nothing, and its doc comment says so.
- No function panics for any input. Integer results that do not fit give `Error::Overflow`.

## Fixtures

`tests/fixtures/values.tsv` has the columns function, args, error, value, scale. Arguments have a semicolon
between them, list items a comma, and lists of lists a vertical bar. The generator sums the definition with mpmath at 50 digits.

## Rows

1. `CZT-FAST-TRANSFORM`: the fast chirp z-transform by Bluestein's method with a private power-of-two FFT
2. `CZT-ZOOM`: zoom into a frequency band of a real signal
3. `CZT-SPIRAL`: the general transform on a spiral of the z-plane
4. The C library in `capi/`, then the wasm package in `wasm/`, then the Python package in `python/`.
