# Fourier extensions

`frft(x, alpha, out, scratch)` writes the sum
`y[k] = sum_j x[j] exp(-2 pi i j k alpha)`.
This is the fractional Fourier sum of Bailey and Swarztrauber (1991).
It is not the optics transform of the same name.
The input and output counts can differ. At `alpha = 1/n`, with `n` outputs,
it is the discrete Fourier transform. `frft_inverse` gives its inverse.
The inverse uses `alpha = -1/n` and divides each output by `n`.
The inverse input and output counts must match.

`dtft_band(x, start, step, out, scratch)` accepts real or complex samples.
Its output frequencies are `start + k step` in cycles per sample.
Its defining sum is `sum_j x[j] exp(-2 pi i j (start + k step))`.
`start`, `step` and `alpha` must be finite and in `-1..=1`.
The output grid can cross a period boundary. Frequencies are periodic with period 1.

`czt_batch(x, n, start, step, out, scratch)` treats `x` as consecutive rows
of length `n`. The input count must be a positive multiple of `n`.
The output count must be a multiple of the row count.
Each output row has the same bits as a separate `czt` call.
The batch reuses the input and output chirps and the kernel FFT.

## Caller buffers

Let `n` be the input row count of samples. Let `m` be the output row count of samples.
Let `work = czt_scratch_len(n, m)`. Buffer counts below are complex items.

| Function | Scratch count for nonempty output |
|---|---|
| `frft`, `frft_inverse` | `work` |
| `dtft_band` | `n + work` |
| `czt_batch` | `n + m + work` |
| Each uncertainty function | `n + m + work` |

Empty output needs no scratch. Inputs are still checked.
Uncertainty output has the same count as value output.
`zoom_fft_u` takes `(values, variances)` as its output argument.
The other uncertainty functions take separate value and variance slices.
The Rust code allocates no memory. It uses the private FFT.
No dependency was added. No existing transform was changed.

## Uncertainty

`czt_u`, `zoom_fft_u`, `frft_u` and `dtft_band_u` return the transform values
and exact variances of the linear sum. Their value bits match the plain call.
The components of all input samples are independent. This includes the real
and imaginary parts of each complex sample.

`std_dev` has one standard uncertainty per real sample, or one complex pair
per complex sample. One item can give the same uncertainties to all samples.
A complex pair gives separate real and imaginary standard uncertainties.
Every component must be finite and nonnegative. Errors name `std_dev`.
An all-zero input uncertainty gives zero output uncertainty.

For kernel `A[k,j] = c + i s`, and input component variances `v_r`, `v_i`,
the output record `Variance { re, im, cov }` contains:

- `re = sum_j (c*c*v_r + s*s*v_i)`.
- `im = sum_j (s*s*v_r + c*c*v_i)`.
- `cov = sum_j c*s*(v_r - v_i)`.

The variance components have squared sample units.
For real input, `v_i = 0`.
Set `S = sum_j (v_r + v_i)`, and compute the CZT `C` of `v_r - v_i`
at twice the start and twice the step. Then the record is
`((S + Re C)/2, (S - Re C)/2, Im C/2)`.
This identity gives exact propagation for the linear map.
Floating-point roundoff still applies. Small negative variances from roundoff are set to zero.
The value and variance transforms each cost `O((n+m) log(n+m))`.

`amplitude_phase_u(value, variance)` returns standard uncertainties for amplitude
and phase. Phase uses radians. This helper uses first derivatives.
Its estimates are an approximation because amplitude and phase are nonlinear.
The helper rejects an output whose squared amplitude is no greater than
`variance.re + variance.im`. Such an output is zero within its uncertainty.
It also rejects nonfinite inputs and invalid covariance matrices.
A fixed-seed Monte Carlo test checks the derivative estimates.

## JavaScript

The same functions use camelCase names in `@ricemath/czt`.
The package manages scratch memory. Values use flat real and imaginary pairs.
`frft(x, alpha, m)` defaults `m` to the input sample count.
`frftInverse(x)` returns the same sample count.
`cztBatch(x, n, start, step, m)` takes the output count per row as `m`.
`dtftBand(x, start, step, m, stdDev, real)` takes real samples when `real` is true.
Pass `undefined` for `stdDev` to get a plain real band transform.

`czt`, `frft`, `dtftBand` and `zoomFft` accept optional `stdDev` after the output count.
The result then has `values` and `variance` typed arrays.
`variance` contains triples: real variance, imaginary variance, covariance.
The explicit functions `cztU`, `frftU`, `dtftBandU` and `zoomFftU` take `stdDev`
immediately after the sample array.
For real input, a scalar gives one uncertainty for all samples.
For complex input, a scalar gives the same uncertainty for both components.
A two-element array can give separate component uncertainties for all samples.
Errors name `std_dev` in both languages.
`amplitudePhaseU([re, im], [varRe, varIm, cov])` returns the two standard uncertainties.
