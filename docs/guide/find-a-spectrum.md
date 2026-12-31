<!-- user-page -->
# Find a spectrum

Use `czt_direct` to find the spectrum of a short signal at equally spaced frequencies.
Use `czt` for longer inputs with the same frequency settings.

## Example

The assertions show the real part and the size of the imaginary part.
The examples use volts (V) for samples.

```rust
use ricemath_czt::{Complex, czt_direct};
fn main() -> Result<(), ricemath_czt::Error> {
    let x = [Complex::new(1.0_f64, 0.0); 2]; // volts
    let mut out = [Complex::ZERO; 2];
    czt_direct(&x, 0.0, 0.5, &mut out)?; // cycles per sample
    let result = out.map(|v| format!("{:.3}, {:.3}", v.re, v.im.abs()));
    assert_eq!(result, ["2.000, 0.000", "0.000, 0.000"]); // volts
    Ok(())
}
```

The same call in Python:

```python
from pyrmathczt import czt_direct
out = czt_direct([1.0, 1.0], start=0.0, step=0.5, m=2)  # volts
assert [f"{v.real:.3f}, {abs(v.imag):.3f}" for v in out] == ["2.000, 0.000", "0.000, 0.000"]
```

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `x` | V in this example | Nonempty, finite complex samples | Length or input error |
| `start`, `step` | cycles per sample | Finite, from -1 to 1 inclusive | Input error |
| `out` / Python `m` | complex V / count | Any output length; `m` is nonnegative | Invalid Python count is rejected |

## Errors and action

`Length` means the input is empty. Supply samples.
`InvalidInput` names a bad sample or frequency setting. Fix that input.
`Overflow` means a sum is not finite. Reduce the sample scale.

Python reports these failures as `CztError` subclasses.

## Pitfalls

Frequencies are cycles per sample, not hertz. Divide hertz by the sample rate.
The sum has no amplitude normalization. An empty output still checks the input.
Rust `f32` uses `f32` arithmetic. Python selects it with `precision=32`.

## Related pages

[`czt_direct`](../pages/functions.md#czt_direct), [`czt`](../pages/functions.md#czt),
[zoom into a band](zoom-into-a-band.md), [uncertainty](numbers-with-an-uncertainty.md).
Python setup: [package page](../../python/README.md).
Rules and units: [`czt_direct` contract](../../spec/czt_direct.yaml).
