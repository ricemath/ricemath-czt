# Methods of src/band.rs

## frft

What it calculates: the fractional Fourier sum, not the optics transform.

Equation: `out[k] = sum over j of x[j] e^(-2 pi i j k alpha)`. `alpha` is in cycles per sample. `alpha = 1/n` gives the DFT.

Steps that the code does: if `alpha` is not in -1..=1 (a NaN also fails), return `Error::InvalidInput` named `alpha`. Else call `czt(x, 0, alpha, out, scratch)`. The count of outputs need not equal the count of inputs.

Range and errors: those of `czt`, and `alpha` in -1..=1. `out` is unchanged on error.

Definition: the sum above is the definition used in this crate. It is the `czt` sum with `start = 0` and `step = alpha`. Bailey and Swarztrauber is a see-also work; nobody read it for this crate.

## frft_inverse

What it calculates: the inverse of `frft` at `alpha = 1/n`, the inverse DFT.

Equation: `out[j] = (1/n) sum over k of x[k] e^(+2 pi i j k / n)`.

Steps that the code does:
1. If `out.len() != x.len()`, return `Error::Length` named `out`.
2. `inverse = 1/n`, with `n` converted bit by bit to a float.
3. Call `czt(x, 0, -inverse, out, scratch)`; on error return it.
4. Multiply each output by `inverse`.

Range and errors: those of `czt`.

Derivation: from the DFT `X[k] = sum over j of x[j] w^(j k)`, `w = e^(-2 pi i / n)`. Put `X` in the sum `sum over k of X[k] w^(-k m)`. It equals `sum over j of x[j] sum over k of w^(k (j - m))`. The inner sum is `n` for `j = m` (all terms 1) and 0 for `j != m` (a geometric series with ratio `w^(j - m) != 1` and `(w^(j - m))^n = 1`). So the sum is `n x[m]`, and `x[m] = (1/n) sum over k of X[k] w^(-k m)`. The second sum is the `czt` sum with `step = -1/n`.

## dtft_band

What it calculates: the spectrum of real or complex samples at the frequencies `start + k step`, in cycles per sample.

Equation: `out[k] = sum over j of x[j] e^(-2 pi i j (start + k step))`.

Steps that the code does:
1. If `out` is empty, check the samples (not empty, finite), then call `czt` with a one-item zero input so that `start` and `step` are checked. Nothing is written.
2. Find `work = czt_scratch_len(x.len(), out.len())`; the scratch needs `x.len() + work` items, else `Error::Length` named `scratch`; a sum that does not fit gives `Error::Overflow`.
3. Copy each sample to the first `x.len()` scratch items as a complex number (a real sample gets imaginary part 0).
4. Call `czt` on that copy with the rest of the scratch.

Range and errors: those of `czt`. Output is unchanged on error.

Definition: the sum above is the definition of a sampled part of the discrete-time Fourier transform. The code only converts the samples and calls `czt`.
