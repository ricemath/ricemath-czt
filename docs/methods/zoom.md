# Methods of src/zoom.rs

## band_frequencies

What it calculates: equally spaced frequencies from `low` toward `high`, in the unit of `low` and `high`.

Equation: `out[k] = low + (high - low) k / d`, with `d = m - 1` if `include_high` (and `m > 1`), else `d = m`; `m = out.len()`. `d` is at least 1.

Steps that the code does:
1. Check `low` (finite, not negative) and `high` (finite, greater than `low`).
2. `d = intervals(m, include_high)`: `m - 1` or `m`, at least 1, as a float made bit by bit.
3. Each item is computed in `f64` and converted to `T`. If `include_high`, `m > 1` and `k = m - 1`, the item is exactly `high`.

Range and errors: `Error::InvalidInput` names `low` or `high`. An empty `out` does nothing. `out` is unchanged on error.

Definition: the formula is the definition of an equally spaced grid of `m` points that starts at `low`.

## zoom_fft

What it calculates: the spectrum of a real signal at the grid of `band_frequencies`.

Equation: `out[k] = sum over n of x[n] e^(-2 pi i n f[k] / rate)`. `low`, `high` and `rate` have one unit (for example hertz); `f[k]` is in that unit.

Steps that the code does:
1. Check the band (as in `band_frequencies`), then `rate` (finite, positive), `high <= rate`, `x` (not empty, finite). An empty `out` returns `Ok`.
2. Scratch needs `x.len() + czt_scratch_len(x.len(), out.len())` items, else `Error::Length` named `scratch`; a size that does not fit gives `Error::Overflow`.
3. Copy `x` as complex values with imaginary part 0 to the first scratch items.
4. `start = low / rate` and `step = ((high - low) / rate) / d` in `f64`, converted to `T`; `d` as in `band_frequencies`.
5. Call `czt(input, start, step, out, work)`.

Range and errors: `0 <= low < high <= rate`, `rate > 0`. `out` is unchanged on error.

Derivation: put `f[k] = low + (high - low) k / d` from `band_frequencies` in the exponent. Then `f[k] / rate = start + k step` with `start = low / rate` and `step = (high - low) / (rate d)`. So the sum is the `czt` sum with these two numbers, in cycles per sample. Bluestein's method (see `czt`) computes it.
