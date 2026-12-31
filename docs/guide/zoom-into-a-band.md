<!-- user-page -->
# Zoom into a band

Use `zoom_fft` to inspect a band of a real signal in hertz.
Use `band_frequencies` with the same settings to label its outputs.

## Example

The assertions show the real part and the size of the imaginary part.
The examples use volts (V) for samples.

```rust
use ricemath_czt::{Complex, czt_scratch_len, zoom_fft};
fn main() -> Result<(), Box<dyn core::error::Error>> {
    let x = [1.0_f64, 0.0]; // volts
    let mut out = [Complex::ZERO; 3];
    let size = x.len() + czt_scratch_len(x.len(), out.len()).ok_or("size overflow")?;
    let mut scratch = vec![Complex::ZERO; size];
    zoom_fft(&x, 1.0, 3.0, 8.0, true, &mut out, &mut scratch)?; // Hz
    let result = out.map(|v| format!("{:.3}, {:.3}", v.re, v.im.abs()));
    assert_eq!(result, ["1.000, 0.000", "1.000, 0.000", "1.000, 0.000"]); // volts
    Ok(())
}
```

The same call in Python:

```python
from pyrmathczt import zoom_fft
out = zoom_fft([1.0, 0.0], low=1.0, high=3.0, rate=8.0,
               include_high=True, m=3)  # Hz; samples in volts
assert [f"{v.real:.3f}, {abs(v.imag):.3f}" for v in out] == ["1.000, 0.000", "1.000, 0.000", "1.000, 0.000"]
```

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `x` | V here | Nonempty, finite real samples | Length or input error |
| `low`, `high`, `rate` | Hz | Finite; `0 <= low < high <= rate`; `rate > 0` | Input error |
| `include_high` | none | Boolean | Use a Boolean |
| `out` / `m` | complex V / count | Any output length; `m >= 0` | Invalid count is rejected |
| `scratch` | complex items | `x.len() + czt_scratch_len(n, m)` for nonempty output | Length error |

## Errors and action

Fix the argument named by `InvalidInput`. Supply samples for `Length` on `x`.
Resize scratch for `Length` on `scratch`. Python allocates it for you.
`Overflow` from sizing means the buffers cannot fit. Reduce the sizes.

Python reports these failures as `CztError` subclasses.

## Pitfalls

Use one frequency unit for all three settings. Output has the sample unit.
One output samples `low`. Empty output still checks inputs.
For `f32`, ratios use `f64` then round before the transform.
Python uses `precision=32` for this form. More points do not add input samples.

## Related pages

[`zoom_fft`](../pages/functions.md#zoom_fft), [frequency labels](label-frequency-points.md),
[complex samples](find-a-spectrum.md), [uncertainty](numbers-with-an-uncertainty.md).
Python setup: [package page](../../python/README.md).
Rules and units: [`zoom_fft` contract](../../spec/zoom_fft.yaml).
