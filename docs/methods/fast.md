# Methods of src/fast.rs

## czt

What it calculates: the spectrum of `x` (n complex samples) at `m = out.len()` frequencies `start + k step`, in cycles per sample.

Equation: `out[k] = sum over j = 0..n-1 of x[j] e^(-2 pi i j (s + k t))`, with `s = start` and `t = step`. All frequencies are cycles per sample. No unit change is done.

Steps that the code does:
1. Check `x` (not empty, finite), then `start` and `step` (finite, in -1..=1). Errors name the argument. If `m = 0` it returns at once.
2. Find `total = czt_scratch_len(n, m)`. If `scratch` is shorter, return `Error::Length` named `scratch`. Let `len = total / 2`, a power of two. The first `len` items of scratch are `a`, the next `len` items are `b`.
3. Turn `s` and `t` into fixed-point numbers of `2^-96` units. Every phase below is a whole number modulo `2^97`, so the digits of large `k^2 t` stay exact.
4. `a[j] = x[j] e^(-i pi (2 j s + j^2 t))` for `j < n`; the rest of `a` is zero.
5. `b[j] = e^(i pi j^2 t)` for `j < m`, and `b[len - d] = e^(i pi d^2 t)` for `d = 1..n-1`; the rest of `b` is zero.
6. Forward FFT of `a` and of `b`, a product item by item, an inverse FFT of `a` (no scale), as in the private `fft`.
7. `out[k] = a[k] e^(-i pi k^2 t) / len`. The factor `1/len` is a product of `0.5`, one for each bit of `len`.

There is no iteration and no stop rule: the work is three FFTs of length `len`, so `O((n + m) log(n + m))`.

Range and errors: `x` not empty and finite; `start`, `step` in -1..=1; `scratch` has at least `czt_scratch_len(n, m)` items. `Error::Overflow` when that length does not fit in `usize`. `out` is unchanged on error.

Derivation: start from the defining sum above. The identity `j k = (j^2 + k^2 - (k - j)^2) / 2` holds for all integers. Put it in the exponent:
`e^(-2 pi i j (s + k t)) = e^(-2 pi i j s) e^(-i pi t j^2) e^(-i pi t k^2) e^(i pi t (k - j)^2)`.
Then `out[k] = e^(-i pi t k^2) sum_j a[j] c[k - j]`, with `a[j] = x[j] e^(-i pi (2 j s + t j^2))` and `c[d] = e^(i pi t d^2)`. This is a linear convolution of `a` (length n) with `c` for lags `-(n-1)..m-1`. A circular convolution of length `len >= n + m - 1` has no wrap-around for outputs `k < m` when the negative lags are stored at `len - d`. The FFT turns a circular convolution into a product of transforms, and the inverse FFT needs the factor `1/len`. This is the method of Bluestein; the works in the register are see-also only, because nobody read them.

## czt_scratch_len

What it calculates: the length of the `scratch` slice that `czt` needs for `n` inputs and `m` outputs.

Equation: `czt_scratch_len(n, m) = 2 * P`, where `P` is the smallest power of two with `P >= n + m - 1`. Units: complex items.

Steps that the code does: return `None` if `n = 0` or `m = 0`. Add `n + m`, subtract 1, take the next power of two, multiply by 2. Each step is checked: an overflow in any step gives `None`.

Range and errors: no panic. `None` for a size that does not fit in `usize`.

Definition: the rule above is the definition. The factor 2 is for the two arrays `a` and `b` of length `P` that `czt` uses; `P >= n + m - 1` is the condition for a circular convolution without wrap-around (see `czt`).
