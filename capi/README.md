# C library

Build `ricemath-czt-capi` to get the static and shared libraries.
Include `include/ricemath_czt.h`. See [the C API page](../docs/c-api.md) for the pointer rules and status codes.

## Number types

The plain functions use `double`. The `_f32` functions use `float`, including their buffers.
The `_ratio` functions take `rm_ratio { int64_t num; int64_t den; }` for each real scalar input.
The `_i64` functions take `int64_t` for those inputs. An `int32_t` fits without loss.
C can change an `int64_t` to `double` without a message, also above 2^53.
Use `_i64` to detect that loss. An integer that cannot be held exactly gives `RM_CZT_STATUS_INVALID_INPUT`.
This rule also applies to a ratio that reduces to an integer.
A zero denominator gives the same error. Each other ratio rounds once to `double`.

These transforms have rounded ratio forms, as set by `docs/number-forms.tsv`.
Their sample, output and scratch buffers keep the plain types.
There is no exact ratio output in this index. An exact-result form must return an error if its ratio does not fit.
All buffers belong to the caller. The library does not allocate memory.

For example, with `x = {{1, 0}, {1, 0}}`, two output items, and a null detail pointer:

```c
rm_czt_complex64 x[2] = {{1, 0}, {1, 0}}, out[2];
rm_czt_complex32 xf[2] = {{1, 0}, {1, 0}}, outf[2];
rm_czt_czt_direct(x, 2, 0.0, 0.5, out, 2, NULL); /* out: (2,0), (0,0) */
rm_czt_czt_direct_f32(xf, 2, 0.0f, 0.5f, outf, 2, NULL); /* same output */
rm_czt_czt_direct_ratio(x, 2, (rm_ratio){0, 1}, (rm_ratio){1, 2}, out, 2, NULL); /* same output */
rm_czt_czt_direct_i64(x, 2, 0, 0, out, 2, NULL); /* out: (2,0), (2,0) */
```

Each call returns `RM_CZT_STATUS_OK`. Small round-off can occur in the second complex output.
An integer form cannot express the half-step of the ratio example.

All real functions have a native `_f32` form.
There is no ratio or integer form of `frft_inverse`, `czt_spiral` or `amplitude_phase_u`:
they take complex or structure inputs with no real scalar parameter.
`dtft_band` has generic sample input without a generated ratio form.
`band_frequencies` has a real output slice without a generated ratio form.
`czt_scratch_len` takes counts, so it needs no real-number form.
The status text helper also has no real-number form.
The generator reads the shared index. A `-` entry does not create a C export.
