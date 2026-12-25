# Methods of src/direct.rs

## czt_direct

What it calculates: the spectrum of `x` at `out.len()` frequencies `start + k step`, by the defining sum.

Equation: `out[k] = sum over n of x[n] e^(-2 pi i n f_k)`, with `f_k = start + k step`, in cycles per sample.

Steps that the code does:
1. Check `x` (not empty, finite) and `start`, `step` (in -1..=1; a NaN fails the range test).
2. For each `k`, `f_k = start + k step` in the float type `T`. The counters `k` and `n` are floats that increase by 1.
3. For each `n`, `unit(n f_k) = e^(-2 pi i n f_k)`. `unit` removes the whole turns first (`turns - round(turns)`), then multiplies by `2 pi` and takes `sin_cos`.
4. The terms are summed in order of `n`.

There is no stop rule other than the end of the loops. The work is `x.len() * out.len()`.

Range and errors: `Error::Length` when `x` is empty; `Error::InvalidInput` for `x`, `start` or `step`. `out` is unchanged on error.

Definition: the sum above is the definition of the chirp z-transform on an arc of the unit circle. It is the reference of the fast method. With `start = 0` and `step = 1/n` it is the usual discrete Fourier transform.
