# pyrmathczt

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

A rejected call raises a subclass of `CztError`. It is also a `ValueError`;
an overflow is also an `OverflowError`. It has three fields:

- `kind`: `InvalidInput`, `Length`, `Overflow`, `NullPointer` or `Internal`.
- `name`: the argument that broke the rule.
- `reason`: the rule.

```python
try:
    pyrmathczt.czt([1], 0.0, 2.0, 1)
except ValueError as error:
    print(error.kind, error.name, error.reason)
# InvalidInput step must be from -1 to 1 cycles for each sample
```

## Functions

Each function takes `precision=64` or `precision=32`. The Rust output buffers are not visible:
you give the output length `m` and get a `list`. Complex values are Python `complex`.

- `czt_direct(x, start, step, m)` -> `list[complex]`: the defining sum. `start` and `step` are in cycles per sample.
- `czt(x, start, step, m)` -> `list[complex]`: the fast transform, Bluestein's method.
- `czt_scratch_len(n, m)` -> `int | None`: the scratch size in complex items, or `None`.
- `czt_spiral(x, a, w, m)` -> `list[complex]`: the transform on the spiral `z_k = a * w**-k`.
- `zoom_fft(x, low, high, rate, include_high, m)` -> `list[complex]`: a real signal in a band. `low`, `high` and `rate` are in hertz.
- `band_frequencies(low, high, include_high, m)` -> `list[float]`: the frequencies of a band, in hertz.

Each function has type hints and a docstring with an example. The package has a `py.typed` marker.
The functions are safe to call from several threads.
