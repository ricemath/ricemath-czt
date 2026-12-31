<!-- user-page -->
# Recover a signal

Use `frft_inverse` to recover samples from an ordinary discrete Fourier transform.
Make that forward transform with `frft` and `alpha = 1 / n`.

## Example

The assertions show the real part and the size of the imaginary part.
The examples use volts (V) for samples.

```rust
use ricemath_czt::{Complex, czt_scratch_len, frft, frft_inverse};
fn main() -> Result<(), Box<dyn core::error::Error>> {
    let x = [Complex::new(1.0_f64, 0.0); 2]; // volts
    let mut spectrum = [Complex::ZERO; 2];
    let size = czt_scratch_len(x.len(), spectrum.len()).ok_or("size overflow")?;
    let mut scratch = vec![Complex::ZERO; size];
    frft(&x, 0.5, &mut spectrum, &mut scratch)?; // alpha = 1 / 2
    let mut recovered = [Complex::ZERO; 2];
    frft_inverse(&spectrum, &mut recovered, &mut scratch)?;
    let result = recovered.map(|v| format!("{:.3}, {:.3}", v.re, v.im.abs()));
    assert_eq!(result, ["1.000, 0.000", "1.000, 0.000"]); // volts
    Ok(())
}
```

The same call in Python:

```python
from pyrmathczt import frft, frft_inverse
spectrum = frft([1.0, 1.0], alpha=0.5)  # volts; alpha = 1 / 2
recovered = frft_inverse(spectrum)
assert [f"{v.real:.3f}, {abs(v.imag):.3f}" for v in recovered] == ["1.000, 0.000", "1.000, 0.000"]
```

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `x` | V here | Nonempty, finite complex values | Length or input error |
| `alpha` (forward) | cycles per sample and output index | Finite, from -1 to 1 inclusive | Input error |
| `out` | complex V | Inverse length equals input length | Length error |
| `scratch` | complex items | At least `czt_scratch_len(n, n)` for this pair | Length error |

## Errors and action

For `Length`, supply samples and matching inverse lengths, or resize scratch.
For `InvalidInput`, correct the named argument. Python raises `CztError`.
If size calculation fails, reduce the buffer sizes.

Python reports these failures as `CztError` subclasses.

## Pitfalls

This inverse includes division by the input length. Do not divide again.
It inverts the ordinary DFT, not an arbitrary `alpha` or a zoomed band.
This fractional Fourier sum is not the optics fractional Fourier transform.
Rust `f32` uses `f32` transform arithmetic. Python selects `precision=32`.

## Related pages

[`frft` and `frft_inverse`](../fourier-extensions.md),
[find a spectrum](find-a-spectrum.md), [guide index](index.md).
Python setup: [package page](../../python/README.md).
Rules and units: [`frft` contract](../../spec/frft.yaml).
