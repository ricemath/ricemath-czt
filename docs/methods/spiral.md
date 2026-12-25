# Methods of src/spiral.rs

## czt_spiral

What it calculates: the spectrum of `x` at points `z_k = a w^(-k)` of the complex plane.

Equation: `out[k] = sum over n of x[n] z_k^(-n) = sum over n of x[n] a^(-n) w^(k n)`. `a` and `w` are complex and have no unit.

Steps that the code does:
1. Check `x`, then `a` and `w` (finite, not zero). An empty `out` returns `Ok`.
2. `scratch` needs `out.len()` items. The results are first written there and copied to `out` at the end, so an error leaves `out` unchanged.
3. `point = 1/a` for `x.len() > 1`, formed with a scaled inverse that does not square large parts. For each next `k`, `point = point * w`; so `point = w^k / a`.
4. For each `k`, `power = 1`, then `power = power * point` for each next `n`; the sum adds `x[n] * power`.
5. After each product and sum the value must be finite, else `Error::Overflow`.

The work is `x.len() * out.len()`. Powers come by repeated multiplication, so roundoff grows with `n (k + 1)` times epsilon.

Range and errors: `Error::Length` (`x` empty or `scratch` short), `Error::InvalidInput` (`x`, `a`, `w`), `Error::Overflow`.

Definition: the sum on `z_k = a w^(-k)` is the definition of the transform on a spiral. On the unit circle with `a = 1` and `w = e^(2 pi i step)` it equals `czt_direct` at `start = 0`.
