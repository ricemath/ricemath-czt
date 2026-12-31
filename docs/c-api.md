# C API of ricemath-czt

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-czt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-czt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-czt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-czt/blob/main/vb/README.md)

The crate `ricemath-czt-capi` (directory `capi/`) gives the functions of `ricemath-czt` to C.
The header is `capi/include/ricemath_czt.h`. `tools/gen_capi.py` writes it from the exports.

## Build and link

```sh
cargo build --release -p ricemath-czt-capi
gcc -std=c99 -I capi/include prog.c target/release/libricemath_czt_capi.a -ldl -lpthread -lm -o prog
```

- The static library is `target/release/libricemath_czt_capi.a`.
- The shared library is `target/release/libricemath_czt_capi.so` (`.dylib` or `.dll` on other systems).

A program finds the shared library by its name, not by the build folder: on Linux the SONAME is `libricemath_czt_capi.so`, and on macOS the install name is `@rpath/libricemath_czt_capi.dylib`. Put the library in a folder that the program searches, or set an rpath to it.
- The header needs C99 or C++11. It has `extern "C"` for C++.

## Prebuilt archives

You can use the C library without a Rust toolchain. A tag that starts with `v` or `c-v` builds the
archives and attaches them to the release.

1. Download the archive for your platform and `SHA256SUMS` from the release page.
2. Check it: `sha256sum -c SHA256SUMS --ignore-missing`.
3. Unpack it. It has `include/ricemath_czt.h`, `lib/` (shared and static library), and the licences.
4. Compile and link, for example on Linux:
   `cc -std=c99 -I pkg/include prog.c pkg/lib/libricemath_czt_capi.a -lm -ldl -lpthread -o prog`.
   On Windows link `ricemath_czt_capi.dll.lib` and keep the DLL next to the program.

| Archive name ends with | Platform | Processor | Format |
|---|---|---|---|
| `<target>` (normal, recommended) | each target below | any processor of the target | `.tar.gz` or `.zip` |
| `x86_64-unknown-linux-gnu-x86-64-v3` | Linux x86_64 | x86-64-v3 (AVX2) | `.tar.gz` |
| `x86_64-unknown-linux-gnu-x86-64-v4` | Linux x86_64 | x86-64-v4 (AVX-512) | `.tar.gz` |
| `x86_64-pc-windows-msvc-x86-64-v3` | Windows x86_64 | x86-64-v3 (AVX2) | `.zip` |
| `x86_64-pc-windows-msvc-x86-64-v4` | Windows x86_64 | x86-64-v4 (AVX-512) | `.zip` |

The normal archives are first and recommended. Each one is built for the baseline of its target:

| Platform | Target | Archive |
|---|---|---|
| Linux x86_64 | `x86_64-unknown-linux-gnu` | `.tar.gz` |
| Linux aarch64 | `aarch64-unknown-linux-gnu` | `.tar.gz` |
| macOS x86_64 | `x86_64-apple-darwin` | `.tar.gz` |
| macOS aarch64 | `aarch64-apple-darwin` | `.tar.gz` |
| Windows x86_64 | `x86_64-pc-windows-msvc` | `.zip` |
| Windows aarch64 | `aarch64-pc-windows-msvc` | `.zip` |

The release has 10 archives. The level archives use `-C target-cpu=<level> -C target-feature=-fma`, so no fused
multiply-add changes a result bit. The build replays the fixtures on each level library before it packs the archive;
the bits equal those of the normal archive. When the build machine has no v4, the archive is built but not run, and the
release text says so.

To see the level of your processor:

- Linux: `grep -o -w -E 'avx2|avx512f' /proc/cpuinfo | sort -u`. `avx2` (with `bmi2` and `fma`) means v3; `avx512f` means v4.
- Windows: run `python tools/cpu_level.py` from a checkout, or look for AVX2 and AVX-512 in your processor data sheet.
- Any system: `python3 -I tools/cpu_level.py` prints `x86-64`, `x86-64-v3` or `x86-64-v4`.

## Rules for all functions

- A function `name` of the Rust crate has the export `rm_czt_<name>` for `double` and
  `rm_czt_<name>_f32` for `float`. A function that has no float type has one export.
- A slice is a pointer and a length (a count of items, not bytes). A length of 0 needs no pointer.
- `rm_czt_complex64` and `rm_czt_complex32` are structs with `re` first, then `im`.
- A Rust `bool` is an `int32_t`: 0 is false, any other value is true.
- A Rust `usize` is a `size_t`. The crate has no 128-bit integer in its interface.
- A generic Rust function (`T` is `f32` or `f64`) has the C float type that fits: `double` or `float`.
- No state is kept between calls (no thread-local state). No function allocates. No panic goes through
  the boundary: the code has no panic path. The functions are safe to call from many threads when the
  output slices of the calls are different.
- `out` and `scratch` must not overlap each other or an input.
- Frequencies for `czt` and `czt_direct` are in cycles for each sample, from -1 to 1.

## Status and detail

Each function returns an `int32_t`:

| Constant | Value | Meaning |
|---|---|---|
| `RM_CZT_STATUS_OK` | 0 | success |
| `RM_CZT_STATUS_INVALID_INPUT` | 1 | an input breaks a rule (or a pointer is misaligned) |
| `RM_CZT_STATUS_LENGTH` | 2 | a length is wrong |
| `RM_CZT_STATUS_OVERFLOW` | 3 | a result does not fit |
| `RM_CZT_STATUS_NULL_POINTER` | 4 | a pointer is null and its length is not 0 |
| `RM_CZT_STATUS_INTERNAL` | 5 | any other failure |

The last argument `rm_czt_detail *detail` can be `NULL`. When it is not, a failed call writes the
`kind` (the same as the status), the argument `name` and the `reason` as text with a zero end
(cut to 31 and 63 characters). A successful call does not touch it.
Input errors leave `out` and `*size_out` unchanged. For uncertainty calls,
a later variance error can occur after values have been written.
The content of `scratch` is never kept.
`rm_czt_status_message(status, buffer, size)`
writes a short text for a status into `buffer`, and returns the size that the text needs with its zero end.
Call it with `NULL` and 0 to get the size.

## Functions

All functions return the status. `n` is `x_len`, `m` is `out_len`.

| Function | Inputs | Result |
|---|---|---|
| `rm_czt_czt_direct(x, x_len, start, step, out, out_len, detail)` | `x`: complex samples; `start`, `step`: cycles for each sample | `out[k] = sum x[n] e^(-2 pi i n (start + k step))` by the defining sum |
| `rm_czt_czt(x, x_len, start, step, out, out_len, scratch, scratch_len, detail)` | as above; `scratch` of at least `rm_czt_czt_scratch_len(n, m)` complex items | the same values by Bluestein's method |
| `rm_czt_czt_scratch_len(n, m, size_out, detail)` | `n`, `m`: counts of items | writes the needed `scratch_len` to `*size_out` |
| `rm_czt_czt_spiral(x, x_len, a, w, out, out_len, scratch, scratch_len, detail)` | `a`, `w`: nonzero complex numbers; `scratch_len` at least `out_len` | the sum at `z_k = a w^-k` |
| `rm_czt_band_frequencies(low, high, include_high, out, out_len, detail)` | `low`, `high`: frequencies, `0 <= low < high` | `out_len` equally spaced frequencies |
| `rm_czt_zoom_fft(x, x_len, low, high, rate, include_high, out, out_len, scratch, scratch_len, detail)` | real `x`; `low`, `high`, `rate` in one unit, `0 <= low < high <= rate`; `scratch_len` at least `x_len` plus `rm_czt_czt_scratch_len(x_len, out_len)` | the transform of `x` on the band |
| `rm_czt_frft(x, x_len, alpha, out, out_len, scratch, scratch_len, detail)` | `alpha`: cycles per sample and output index | `out[k] = sum x[n] e^(-2 pi i n k alpha)` |
| `rm_czt_frft_inverse(x, x_len, out, out_len, scratch, scratch_len, detail)` | spectrum `x` | the inverse of `rm_czt_frft` at `alpha = 1/n` |
| `rm_czt_dtft_band(x, x_len, start, step, out, out_len, scratch, scratch_len, detail)` | complex `x`; `start`, `step` in cycles per sample | the spectrum at `start + k step`; `rm_czt_dtft_band_real` takes real `x` |
| `rm_czt_czt_batch(x, x_len, n, start, step, out, out_len, scratch, scratch_len, detail)` | `x` holds rows of `n` samples | one `czt` for each row, rows one after another |
| `rm_czt_czt_u`, `rm_czt_frft_u`, `rm_czt_dtft_band_u`, `rm_czt_dtft_band_real_u`, `rm_czt_zoom_fft_u` | the inputs of the function without `_u`, and `std_dev` with `std_dev_len` after `x_len`; one value for all samples or one for each sample, in the unit of the sample; a complex sample has a real part and an imaginary part; finite and not negative | the values (same bits as the function without `_u`) and `variance[k] = {re, im, cov}`, in squared units; the sample errors are independent |
| `rm_czt_amplitude_phase_u(value, variance, amplitude, phase, detail)` | one complex value and its variance | the standard uncertainty of the amplitude and of the phase (radians); an output that is zero within its uncertainty gives an error that names `value` |
| `rm_czt_status_message(status, buffer, size)` | a status; a text buffer with its size in bytes | the size that the text needs |

Each numerical function has an `_f32` export (for example `rm_czt_czt_f32`).
The two exceptions are `rm_czt_czt_scratch_len` and `rm_czt_status_message`.
The results have the same bits as the Rust functions. The documents of the Rust crate give the exact rules
and the errors of each function.

A bad `std_dev` (negative, not finite, or of the wrong length) gives `RM_CZT_STATUS_INVALID_INPUT` or the length status,
and `detail.name` is `std_dev`.

## Fixture results file

The program `wasm/examples/fixture_results.rs` runs every row of `tests/fixtures/values.tsv` through the Rust core.
It prints the results to standard output. The Perl, MATLAB/Octave and XLL replays compare their result bits with it.
Run it from the repository root:

    cargo run --offline --locked --quiet -p ricemath-czt-wasm --example fixture_results

The fields of a line are separated by tabs. A row has one `R` line:

    R  type  function-number  name:case  arguments  results  status  detail

The last line is `END` and the number of `R` lines.

- `type` is `f64`, `f32`, or `text` (a function with text or integers only). The program writes `f64`.
- `function-number` is the position of the function name in the sorted list of the names in the fixture file, from 0.
- `name:case` has the function name and the case. The fixture file has no case name, so the case is the line number of the row.
- A floating-point number is its bits as 16 (`f64`) or 8 (`f32`) hexadecimal digits.
  An integer is `i` and its decimal digits. A text is `t` and its UTF-8 bytes as hexadecimal digits.
  A complex number is two numbers. An empty list is `-`.
- A slice argument is `n` and its length, then its elements.
- `status` is the C status number (0 is success). `detail` is the name of the detail field that the C function sets, or `-`.

A row that no public Rust function can run is listed by exact name in the constant `EXCEPTIONS` of the program, with the reason.
The list is empty now. The program ends with a failure status when a result is outside the tolerance of the Rust tests.

## Example with uncertainty

It prints the value and its uncertainty of one output:

```c
const rm_czt_complex64 x[2] = {{1.0, 0.0}, {1.0, 0.0}};
const rm_czt_complex64 sigma[1] = {{0.5, 0.5}};
rm_czt_complex64 out[1], scratch[8];
rm_czt_variance64 var[1];
rm_czt_detail detail;
double amplitude, phase;
rm_czt_czt_u(x, 2, sigma, 1, 0.0, 0.5, out, 1, var, 1, scratch, 8, &detail);
rm_czt_amplitude_phase_u(out[0], var[0], &amplitude, &phase, &detail);
printf("amplitude %.3f +- %.3f\n", hypot(out[0].re, out[0].im), amplitude);
```

## Example

The block below the program shows its output.

<!-- example-source -->
```c
#include <stdio.h>

#include "ricemath_czt.h"

int main(void)
{
    const rm_czt_complex64 x[2] = {{1.0, 0.0}, {1.0, 0.0}};
    const rm_czt_complex64 a = {1.0, 0.0};
    const rm_czt_complex64 w = {0.5, 0.0};
    rm_czt_complex64 out[3] = {{0.0, 0.0}, {0.0, 0.0}, {0.0, 0.0}};
    rm_czt_complex64 scratch[3];
    rm_czt_detail detail;
    int32_t status = rm_czt_czt_spiral(x, 2, a, w, out, 3, scratch, 3, &detail);
    size_t k;

    printf("status %d\n", (int)status);
    for (k = 0; k < 3; k++) {
        printf("out[%u] = %.4f\n", (unsigned)k, out[k].re);
    }
    status = rm_czt_czt_spiral(x, 2, a, w, out, 3, scratch, 2, &detail);
    printf("status %d kind %d name %s\n", (int)status, (int)detail.kind, detail.name);
    return 0;
}
```

<!-- example-output -->
```text
status 0
out[0] = 2.0000
out[1] = 1.5000
out[2] = 1.2500
status 2 kind 2 name scratch
```

## Release notes

- 0.1.0: first release. See the [changelog](https://github.com/ricemath/ricemath-czt/blob/main/CHANGELOG.md) for the list of changes.

## Technical notes

The gate fails when the committed header differs from the exports.

The gate builds the example program, runs it and compares its output with the block below it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-APACHE), at your option.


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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
