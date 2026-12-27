# pyrmathczt

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#vb)

Compute a chirp z-transform or zoom into a frequency band.
The package calls the ricemath-czt C library with `ctypes`.
It needs Python 3.10 or later and has no dependency.
Nothing is published in this release.

## Install

From the repository root, build the library and install the package from the local folder:

```sh
cargo build --offline --locked --release --manifest-path capi/Cargo.toml
cp target/release/libricemath_czt_capi.so python/pyrmathczt/
pip install ./python
```

The wheel holds the library file. On macOS the file is `libricemath_czt_capi.dylib`.
On Windows it is `ricemath_czt_capi.dll`. The package has the version of the root Cargo.toml.

## Example

```python
import pyrmathczt

print(pyrmathczt.czt_spiral(x=[1, 1, 1], a=1, w=0.5, m=3))
```

Output:

```text
[(3+0j), (1.75+0j), (1.3125+0j)]
```

## Read an error

A rejected call raises a subclass of `CztError`. The table below gives its Python base class. It has three fields:

- `kind`: `InvalidInput`, `Length`, `Overflow`, `NullPointer` or `Internal`.
- `name`: the argument that broke the rule.
- `reason`: the rule.

| Kind | Exception class | Python base |
|---|---|---|
| `InvalidInput` | `CztInvalidInputError` | `ValueError` |
| `Length` | `CztLengthError` | `ValueError` |
| `Overflow` | `CztOverflowError` | `OverflowError` |
| `NullPointer`, `Internal` | `CztInternalError` | `ValueError` |

```python
try:
    pyrmathczt.czt([1], 0.0, 2.0, 1)
except ValueError as error:
    print(error.kind, error.name, error.reason)
# InvalidInput step must be from -1 to 1 cycles for each sample
```

## Functions

Numerical functions take `precision=64` or `precision=32`.
The integer helper `czt_scratch_len` has no precision argument.
The Rust output buffers are not visible:
you give the output length `m` and get a `list`. Complex values are Python `complex`.

- `czt_direct(x, start, step, m)` -> `list[complex]`: the defining sum. `start` and `step` are in cycles per sample.
- `czt(x, start, step, m)` -> `list[complex]`: the fast transform, Bluestein's method.
- `czt_scratch_len(n, m)` -> `int | None`: the scratch size in complex items, or `None`.
- `czt_spiral(x, a, w, m)` -> `list[complex]`: the transform on the spiral `z_k = a * w**-k`.
- `zoom_fft(x, low, high, rate, include_high, m)` -> `list[complex]`: a real signal in a band. `low`, `high` and `rate` are in hertz.
- `band_frequencies(low, high, include_high, m)` -> `list[float]`: the frequencies of a band, in hertz.
- `frft(x, alpha, *, std_dev=None)` -> `list[complex]`: `sum x[j] exp(-2 pi i j k alpha)` for `k` from 0 to `len(x) - 1`. `alpha` is in cycles per sample and output index. `frft_inverse(x)` is its inverse at `alpha = 1/n`.
- `dtft_band(x, start, step, m, *, std_dev=None)` -> `list[complex]`: the spectrum of real or complex samples at `start + k * step`, in cycles per sample.
- `czt_batch(x, n, start, step, m)` -> `list[complex]`: rows of `n` samples, `m` outputs for each row, one after another.
- `czt`, `frft`, `dtft_band` and `zoom_fft` take the optional `std_dev`; `czt_u`, `frft_u`, `dtft_band_u` and `zoom_fft_u` take it after `x`.
  `std_dev` is one standard uncertainty for all samples or one for each sample, in the unit of the sample.
  For complex samples give a `complex` whose real part and imaginary part are the two uncertainties.
  Each value is finite and not negative. Otherwise the error names `std_dev`. The errors of the samples are independent.
  The result is `(values, variances)`. Each variance is `(var Re y, var Im y, cov)`, in squared units. The values have the bits of the call without `std_dev`.
- `amplitude_phase_u(value, variance)` -> `(float, float)`: the standard uncertainties of the amplitude and of the phase in radians. An output that is zero within its uncertainty raises an error.

Example with uncertainty:

```python
values, variances = pyrmathczt.czt(x=[1, 1], start=0.0, step=0.5, m=2, std_dev=0.5)
amplitude, phase = pyrmathczt.amplitude_phase_u(values[0], variances[0])
print(f"{abs(values[0]):.3f} +- {amplitude:.3f}")
# 2.000 +- 0.707
```

Each function has type hints and a docstring with an example. The package has a `py.typed` marker.
The functions are safe to call from several threads.

## Release notes

- 0.1.0: first release. See the [changelog](https://github.com/ricemath/ricemath-czt/blob/main/CHANGELOG.md) for the list of changes.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
