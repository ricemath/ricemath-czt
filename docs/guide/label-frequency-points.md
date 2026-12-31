<!-- user-page -->
# Label frequency points

Use `band_frequencies` to get the frequency of each band output.
Pass the same endpoints, output count and endpoint flag as the transform.

## Example

The assertions show the frequency axis in hertz (Hz).

```rust
use ricemath_czt::band_frequencies;
fn main() -> Result<(), ricemath_czt::Error> {
    let mut axis = [0.0_f64; 3];
    band_frequencies(1.0, 3.0, true, &mut axis)?; // Hz
    assert_eq!(axis, [1.0, 2.0, 3.0]); // Hz
    Ok(())
}
```

The same call in Python:

```python
from pyrmathczt import band_frequencies
axis = band_frequencies(low=1.0, high=3.0, include_high=True, m=3)  # Hz
assert axis == [1.0, 2.0, 3.0]
```

## Inputs

| Name | Unit | Range | Outside the range |
|---|---|---|---|
| `low`, `high` | Hz here | Finite; `0 <= low < high` | Input error |
| `include_high` | none | Boolean | Use a Boolean |
| `out` / `m` | Hz / count | Any output length; `m >= 0` | Invalid Python count is rejected |

## Errors and action

`InvalidInput` names `low` or `high`. Fix the endpoint.
On error the Rust output stays unchanged. Python raises `CztError`.

Python reports these failures as `CztError` subclasses.

## Pitfalls

All frequencies use the endpoint unit. The grid does not check a sample rate.
With `include_high=false`, the grid stops before `high`.
One output is `low`, even when `include_high=true`. Empty output is valid.
For `f32`, the grid uses `f64` and rounds each result once.
Python selects this form with `precision=32`.

## Related pages

[`band_frequencies`](../pages/functions.md#band_frequencies),
[zoom into a band](zoom-into-a-band.md), [guide index](index.md).
Python setup: [package page](../../python/README.md).
Rules and units: [`band_frequencies` contract](../../spec/band_frequencies.yaml).
