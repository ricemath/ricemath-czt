# ricemath-czt for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-czt/blob/main/docs/pages/under-construction.md#vb)

## What it does

This library finds which frequencies a sampled signal contains.
You pick the frequencies. You can zoom into a narrow band or follow a spiral.
You can also get the uncertainty of each result.
Your COBOL program calls the C library with `CALL`.
Both 32-bit and 64-bit numbers are supported.
You need GnuCOBOL 3 or later (`cobc`).

## Install

Build the C library once. It makes the file `target/release/libricemath_czt_capi.a`.

```sh
cargo build --release --manifest-path capi/Cargo.toml
```

Copy the folder `cobol/copy` next to your program. It holds the copybooks:

- `RMCZTST.cpy`: the status codes.
- `RMCZTCON.cpy`: constants (name and reason sizes, `include_high` values).
- `RMCZTDET.cpy`: the error detail record.
- `RMCZTC64.cpy` and `RMCZTC32.cpy`: tables of complex numbers.
- `RMCZTV64.cpy` and `RMCZTV32.cpy`: tables of variances.

A copybook has the words `:TAG:` and `:N:`. Use `COPY ... REPLACING` to give the name and the size.
Build your program with the static library. Add `cobol/src/rm_czt_cobol.c` when you call a function that is marked as a pointer entry point below.

```sh
cobc -x -free -fstatic-call -I cobol/copy -o spectrum cobol/examples/spectrum.cob \
  target/release/libricemath_czt_capi.a -ldl -lpthread -lm
```

You can also link the shared library: drop `-fstatic-call` and give `-L target/release -lricemath_czt_capi`.

## Example

This program takes four samples and prints their spectrum at four frequencies.
It then calls the library with no samples, to show an error.
The source is `cobol/examples/spectrum.cob`.

```cobol
      *> Example: the spectrum of four samples on a band, and one error.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SPECTRUM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMCZTST.
       COPY RMCZTDET REPLACING ==:TAG:== BY ==ERR-INFO==.
       COPY RMCZTC64 REPLACING ==:TAG:== BY ==SAMPLES== ==:N:== BY ==4==.
       COPY RMCZTC64 REPLACING ==:TAG:== BY ==SPECTRUM== ==:N:== BY ==4==.
       COPY RMCZTC64 REPLACING ==:TAG:== BY ==SCRATCH== ==:N:== BY ==64==.
       01 START-F   COMP-2 VALUE 0.0.
       01 STEP-F    COMP-2 VALUE 0.25.
       01 SAMPLE-COUNT  UNSIGNED-LONG VALUE 4.
       01 OUT-COUNT     UNSIGNED-LONG VALUE 4.
       01 SCRATCH-COUNT UNSIGNED-LONG VALUE 64.
       01 ZERO-COUNT    UNSIGNED-LONG VALUE 0.
       01 STATUS-CODE   BINARY-LONG.
       01 TEXT-BUFFER   PIC X(64).
       01 TEXT-LENGTH   UNSIGNED-LONG.
       01 K             BINARY-LONG.
       01 SHOW-K        PIC 9.
       01 SHOW-RE       PIC ---9.9999.
       01 SHOW-IM       PIC ---9.9999.
       PROCEDURE DIVISION.
       MAIN.
           MOVE 1 TO SAMPLES-RE(1) MOVE 0 TO SAMPLES-IM(1)
           MOVE 2 TO SAMPLES-RE(2) MOVE 0 TO SAMPLES-IM(2)
           MOVE 3 TO SAMPLES-RE(3) MOVE 0 TO SAMPLES-IM(3)
           MOVE 4 TO SAMPLES-RE(4) MOVE 0 TO SAMPLES-IM(4)
           CALL STATIC "rm_czt_czt" USING BY REFERENCE SAMPLES
               BY VALUE SAMPLE-COUNT BY VALUE START-F BY VALUE STEP-F
               BY REFERENCE SPECTRUM BY VALUE OUT-COUNT
               BY REFERENCE SCRATCH BY VALUE SCRATCH-COUNT
               BY REFERENCE ERR-INFO RETURNING STATUS-CODE
           IF STATUS-CODE NOT = RM-CZT-STATUS-OK
              DISPLAY "unexpected status " STATUS-CODE
              MOVE 1 TO RETURN-CODE
              STOP RUN
           END-IF
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 4
              COMPUTE SHOW-RE ROUNDED = SPECTRUM-RE(K)
              COMPUTE SHOW-IM ROUNDED = SPECTRUM-IM(K)
              MOVE K TO SHOW-K
              DISPLAY "bin " SHOW-K ":" SHOW-RE SHOW-IM "i"
           END-PERFORM
           CALL STATIC "rm_czt_czt" USING BY REFERENCE SAMPLES
               BY VALUE ZERO-COUNT BY VALUE START-F BY VALUE STEP-F
               BY REFERENCE SPECTRUM BY VALUE OUT-COUNT
               BY REFERENCE SCRATCH BY VALUE SCRATCH-COUNT
               BY REFERENCE ERR-INFO RETURNING STATUS-CODE
           CALL STATIC "rm_czt_status_message" USING
               BY VALUE STATUS-CODE BY REFERENCE TEXT-BUFFER BY VALUE 64
               RETURNING TEXT-LENGTH
      *> The C library ends each text with a NUL byte: change it to a space.
           INSPECT TEXT-BUFFER REPLACING ALL X"00" BY SPACE
           INSPECT ERR-INFO-NAME REPLACING ALL X"00" BY SPACE
           INSPECT ERR-INFO-REASON REPLACING ALL X"00" BY SPACE
           MOVE STATUS-CODE TO SHOW-K
           DISPLAY "status " SHOW-K ": " FUNCTION TRIM(TEXT-BUFFER)
           DISPLAY "argument " FUNCTION TRIM(ERR-INFO-NAME) ": "
               FUNCTION TRIM(ERR-INFO-REASON)
           STOP RUN.
```

The output:

```text
bin 1:  10.0000   0.0000i
bin 2:  -2.0000   2.0000i
bin 3:  -2.0000   0.0000i
bin 4:  -2.0000  -2.0000i
status 2: a length is wrong
argument x: the length is wrong
```

## How to pass the arguments

- A 64-bit number is `COMP-2`. A 32-bit number is `COMP-1`.
- `size_t` is `UNSIGNED-LONG`. `int32_t` (status, `include_high`) is `BINARY-LONG`.
- A table of numbers or of complex numbers goes `BY REFERENCE`. Make it a group with `OCCURS`, as the copybooks do.
- A 64-bit scalar goes `BY VALUE`. Lengths go `BY VALUE`.
- The result of each call is the status. Use `RETURNING` with a `BINARY-LONG` item.
- The error detail record is the last argument. It goes `BY REFERENCE`.
- The C library ends each text with a NUL byte. Use `INSPECT ... REPLACING ALL X"00" BY SPACE` before you show a text.

## How to read an error

Each function returns a status. Zero (`RM-CZT-STATUS-OK`) means success. Any other value is an error:

| Status | Name | Meaning |
|---|---|---|
| 0 | `RM-CZT-STATUS-OK` | The call worked. |
| 1 | `RM-CZT-STATUS-INVALID-INPUT` | An input breaks a rule. |
| 2 | `RM-CZT-STATUS-LENGTH` | A length is wrong. |
| 3 | `RM-CZT-STATUS-OVERFLOW` | A result does not fit. |
| 4 | `RM-CZT-STATUS-NULL-POINTER` | A pointer is null. |
| 5 | `RM-CZT-STATUS-INTERNAL` | Any other failure. |

Your program does not stop on an error. `out` stays as it was.
The detail record names the argument and gives a reason in words.
Call `rm_czt_status_message` with a status, a text buffer and its size to get the words of a status.

## Optional uncertainty

COBOL has no optional arguments. Where a function takes an optional `std_dev` array in Python or in Fortran, call the function with `_u` at the end. It takes the `std_dev` array and a table of variances.
The `_u` functions in this page are `czt_u`, `frft_u`, `dtft_band_u`, `dtft_band_real_u`, `zoom_fft_u` and `amplitude_phase_u`.

## Functions

Each function has a 64-bit name and a 32-bit name with `_f32` at the end.
The names below are the entry names for `CALL STATIC`.

### czt

Finds the spectrum of a signal at frequencies that you choose, and does it fast. Use it for long inputs.

**Inputs:**
- `x`: the complex samples. At least 1. Each part must be finite.
- `start`: the first frequency, in cycles for each sample. Finite, from -1 to 1.
- `step`: the gap between two frequencies, in cycles for each sample. Finite, from -1 to 1.
- `out`: the output table. Its length sets how many frequencies you get. An empty table does nothing.
- `scratch`: the work buffer, at least `czt_scratch_len` items for the number of samples and the length of out.

**Result:** `out[k]` is the sum over n of `x[n]` times `e^(-2 pi i n (start + k step))`.

**It fails when:** `x` is empty, or `scratch` is too short (a length error); `x`, `start` or `step` is not finite, or `start` or `step` is outside -1 to 1 (an input error); the scratch length does not fit in `size_t` (an overflow error). `out` is then unchanged.

**How to call it:**
- 64-bit (COMP-2): `CALL STATIC "rm_czt_czt"`
- 32-bit (COMP-1): `CALL STATIC "rmcobol_czt_f32"` (pointer entry point of `rm_czt_cobol.c`, see below)

### czt_direct

Finds the spectrum of a signal at frequencies that you choose, by adding up the plain sum. Use it for short inputs, for a few frequencies, or to check `czt`.

**Inputs:**
- `x`: the complex samples. At least 1. Each part must be finite.
- `start`: the first frequency, in cycles for each sample. Finite, from -1 to 1.
- `step`: the gap between two frequencies, in cycles for each sample. Finite, from -1 to 1.
- `out`: the output table. Its length sets how many frequencies you get.

**Result:** `out[k]` is the sum over n of `x[n]` times `e^(-2 pi i n (start + k step))`. `start = 0` and `step = 1 / the number of samples` give the usual discrete Fourier transform.

**It fails when:** `x` is empty (a length error); `x`, `start` or `step` is not finite, or `start` or `step` is outside -1 to 1 (an input error). `out` is then unchanged.

**How to call it:**
- 64-bit (COMP-2): `CALL STATIC "rm_czt_czt_direct"`
- 32-bit (COMP-1): `CALL STATIC "rmcobol_czt_direct_f32"` (pointer entry point of `rm_czt_cobol.c`, see below)

### czt_scratch_len

Tells you how long the `scratch` buffer must be for `czt`. Call it before you make the buffer.

**Inputs:**
- `n`: the number of input samples. Must be at least 1 to get a length.
- `m`: the number of output values. Must be at least 1 to get a length.

**Result:** Twice the smallest power of two that is at least `n + m - 1`. For example, `n = 5` and `m = 4` give 16. The length counts complex items.

**It fails when:** it never fails. It returns `None` when `n` or `m` is 0, or when the length does not fit in `size_t`.

**How to call it:**
- 64-bit (COMP-2): `CALL STATIC "rm_czt_czt_scratch_len"`

### czt_batch

Finds the spectrum of many signals of the same length in one call. Use it when you have many rows of data.

**Inputs:**
- `x`: the complex samples of all rows, one row after the other. Its length is a positive multiple of `n`.
- `n`: the samples in each row. Must be positive.
- `start`, `step`: as in `czt`, in cycles for each sample, from -1 to 1.
- `out`: the output of all rows. Its length is a multiple of the number of rows. Each output row has `m = the length of out / rows` values.
- `scratch`: at least `czt_scratch_len(n, m) + n + m` items for a nonempty output.

**Result:** Each output row has the same bits as one call of `czt` on the same input row.

**It fails when:** `n` is 0 (an input error); `x` or `out` has a wrong length, or `scratch` is too short (length errors); the sizes do not fit in `size_t` (an overflow error). The rules for samples and frequencies are those of `czt`. The output is unchanged.

**How to call it:**
- 64-bit (COMP-2): `CALL STATIC "rm_czt_czt_batch"`
- 32-bit (COMP-1): `CALL STATIC "rmcobol_czt_batch_f32"` (pointer entry point of `rm_czt_cobol.c`, see below)

### czt_spiral

Finds the spectrum of a signal at points on a spiral. Use it when the signal grows or decays and you need points off the unit circle.

**Inputs:**
- `x`: the complex samples. At least 1. Each part must be finite.
- `a`: the first point of the spiral, a complex number. Finite and not zero.
- `w`: the step factor of the spiral, a complex number. Finite and not zero.
- `out`: the output table. An empty table is valid.
- `scratch`: at least `the length of out` items.

**Result:** `out[k]` is the sum over n of `x[n] a^(-n) w^(k n)`, which is the sum of `x[n] z_k^(-n)` at the point `z_k = a w^(-k)`.

**It fails when:** `x` is empty, or `scratch` is too short (a length error); a part of `x`, `a` or `w` is not finite, or `a` or `w` is zero (an input error); a needed inverse, power, term or sum is not finite (an overflow error). `out` is then unchanged.

**How to call it:**
- 64-bit (COMP-2): `CALL STATIC "rmcobol_czt_spiral"` (pointer entry point of `rm_czt_cobol.c`, see below)
- 32-bit (COMP-1): `CALL STATIC "rmcobol_czt_spiral_f32"` (pointer entry point of `rm_czt_cobol.c`, see below)

### band_frequencies

Writes the list of frequencies of a band, equally spaced. Use it as the axis of a plot of a `zoom_fft` result.

**Inputs:**
- `low`: the first frequency. Finite, not negative.
- `high`: the last frequency. Finite, greater than `low`.
- `include_high`: true if the last output must be `high`.
- `out`: the output table. An empty table does nothing.

**Result:** `out[k] = low + (high - low) k / d`, where `d = m - 1` if `include_high` and `d = m` if not (`m` is `the length of out`). One output is `low`. The last output is exactly `high` if `include_high` and `m > 1`. Example: `low = 1`, `high = 3`, 3 outputs, with `include_high` gives `[1, 2, 3]`.

**It fails when:** `low` is not finite or is negative, or `high` is not finite or not greater than `low` (an input error). `out` is then unchanged.

**How to call it:**
- 64-bit (COMP-2): `CALL STATIC "rm_czt_band_frequencies"`
- 32-bit (COMP-1): `CALL STATIC "rmcobol_band_frequencies_f32"` (pointer entry point of `rm_czt_cobol.c`, see below)

### zoom_fft

Zooms into one band of a real signal. It gives the spectrum between two frequencies with as many points as you want.

**Inputs:**
- `x`: the real samples. At least 1. Finite.
- `low`: the first frequency of the band. Finite, not negative.
- `high`: the last frequency. Greater than `low` and not above `rate`.
- `rate`: the sampling rate. Finite, positive. Same unit as `low` and `high`.
- `include_high`: true if the last output must be at `high`.
- `out`: the complex output. Its length is the number of points.
- `scratch`: at least `the number of samples + czt_scratch_len(the number of samples, the length of out)` complex items for a nonempty output.

**Result:** `out[k]` is the sum over n of `x[n] exp(-2 pi i n f[k] / rate)`, where `f[k]` is the grid of `band_frequencies`. One output is at `low`. An empty output does nothing after the input checks.

**It fails when:** `x`, `low`, `high` or `rate` breaks a rule (an input error); `x` is empty, or `scratch` is too short (a length error); the scratch length does not fit in `size_t` (an overflow error). `out` is then unchanged.

**How to call it:**
- 64-bit (COMP-2): `CALL STATIC "rm_czt_zoom_fft"`
- 32-bit (COMP-1): `CALL STATIC "rmcobol_zoom_fft_f32"` (pointer entry point of `rm_czt_cobol.c`, see below)

### dtft_band

Finds the spectrum of real or complex samples at equally spaced frequencies, with the band given in cycles for each sample.

**Inputs:**
- `x`: real or complex samples. At least 1. Finite.
- `start`: the first frequency, in cycles for each sample. Finite, from -1 to 1.
- `step`: the gap between frequencies, in cycles for each sample. Finite, from -1 to 1.
- `out`: the complex output. Its length is the number of points.
- `scratch`: at least `the number of samples + czt_scratch_len(the number of samples, the length of out)` complex items. An empty output needs no scratch.

**Result:** `out[k]` is the sum over j of `x[j] exp(-2 pi i j (start + k step))`.

**It fails when:** the rules of `czt` are broken, or `scratch` is too short for the converted input. The output is unchanged.

**How to call it:**
- 64-bit (COMP-2): `CALL STATIC "rm_czt_dtft_band"`
- 32-bit (COMP-1): `CALL STATIC "rmcobol_dtft_band_f32"` (pointer entry point of `rm_czt_cobol.c`, see below)
- real samples, 64-bit: `CALL STATIC "rm_czt_dtft_band_real"`
- real samples, 32-bit: `CALL STATIC "rmcobol_dtft_band_real_f32"`

### frft

Finds the spectrum with one frequency step `alpha`. At `alpha = 1/n` it gives the usual discrete Fourier transform.

**Inputs:**
- `x`: the complex samples. At least 1. Finite.
- `alpha`: the frequency step, in cycles for each sample. Finite, from -1 to 1.
- `out`: the output. Its length need not equal the length of `x`.
- `scratch`: as for `czt`.

**Result:** `out[k]` is the sum over j of `x[j] exp(-2 pi i j k alpha)`.

**It fails when:** `alpha` is not finite or is outside -1 to 1 (an input error), or a rule of `czt` is broken. The output is unchanged.

**How to call it:**
- 64-bit (COMP-2): `CALL STATIC "rm_czt_frft"`
- 32-bit (COMP-1): `CALL STATIC "rmcobol_frft_f32"` (pointer entry point of `rm_czt_cobol.c`, see below)

### frft_inverse

Goes back from a spectrum to the signal. It inverts `frft` at `alpha = 1/n`.

**Inputs:**
- `x`: the complex spectrum of length `n`.
- `out`: the output. Its length must be `n`.
- `scratch`: as for `czt`.

**Result:** The inverse discrete Fourier transform: the sum with `alpha = -1/n`, with each output divided by `n`.

**It fails when:** `out` has another length than `x` (a length error that names `out`), or a rule of `czt` is broken. The output is unchanged.

**How to call it:**
- 64-bit (COMP-2): `CALL STATIC "rm_czt_frft_inverse"`
- 32-bit (COMP-1): `CALL STATIC "rm_czt_frft_inverse_f32"`

### czt_u

Does `czt` and also tells how uncertain each output value is, when the samples are uncertain.

**Inputs:**
- `x`: the complex samples, as for `czt`.
- `std_dev`: complex pairs, with the real and imaginary standard uncertainties. One pair for all, or one for each sample.
- `start`, `step`: as for `czt`.
- `out`, `variance`: the outputs, of the same length.
- `scratch`: at least `n + m + czt_scratch_len(n, m)` complex items.

**Result:** The values of `czt`, and for each value the variance of the real part, the variance of the imaginary part and their covariance.

**It fails when:** a rule of `czt` is broken; `std_dev` has a wrong length or a negative or not finite item; `variance` has a wrong length. The output is unchanged for an input error.

**How to call it:**
- 64-bit (COMP-2): `CALL STATIC "rm_czt_czt_u"`
- 32-bit (COMP-1): `CALL STATIC "rmcobol_czt_u_f32"` (pointer entry point of `rm_czt_cobol.c`, see below)

### frft_u

Does `frft` and also tells how uncertain each output value is.

**Inputs:**
- `x`: the complex samples.
- `std_dev`: as for `czt_u`.
- `alpha`: as for `frft`.
- `out`, `variance`: the outputs, of the same length.
- `scratch`: as for `czt_u`.

**Result:** The values of `frft` with their variances, as in `czt_u`.

**It fails when:** a rule of `frft` or `czt_u` is broken. The output is unchanged for an input error.

**How to call it:**
- 64-bit (COMP-2): `CALL STATIC "rm_czt_frft_u"`
- 32-bit (COMP-1): `CALL STATIC "rmcobol_frft_u_f32"` (pointer entry point of `rm_czt_cobol.c`, see below)

### dtft_band_u

Does `dtft_band` and also tells how uncertain each output value is.

**Inputs:**
- `x`: real or complex samples.
- `std_dev`: real values for real input, or pairs for complex input. One item for all, or one for each sample.
- `start`, `step`: as for `dtft_band`.
- `out`, `variance`: the outputs, of the same length.
- `scratch`: as for `czt_u`.

**Result:** The values of `dtft_band` with their variances.

**It fails when:** a rule of `dtft_band` or `czt_u` is broken. The output is unchanged for an input error.

**How to call it:**
- 64-bit (COMP-2): `CALL STATIC "rm_czt_dtft_band_u"`
- 32-bit (COMP-1): `CALL STATIC "rmcobol_dtft_band_u_f32"` (pointer entry point of `rm_czt_cobol.c`, see below)
- real samples, 64-bit: `CALL STATIC "rm_czt_dtft_band_real_u"`
- real samples, 32-bit: `CALL STATIC "rmcobol_dtft_band_real_u_f32"`

### zoom_fft_u

Does `zoom_fft` and also tells how uncertain each output value is.

**Inputs:**
- `x`: the real samples.
- `std_dev`: one nonnegative finite value for each sample, or one for all.
- `low`, `high`, `rate`, `include_high`: as for `zoom_fft`.
- `output`: a pair, `(values, variances)`, of the same length.
- `scratch`: as for `czt_u`.

**Result:** The values of `zoom_fft` with their variances.

**It fails when:** a rule of `zoom_fft` or `czt_u` is broken. The output is unchanged for an input error.

**How to call it:**
- 64-bit (COMP-2): `CALL STATIC "rm_czt_zoom_fft_u"`
- 32-bit (COMP-1): `CALL STATIC "rmcobol_zoom_fft_u_f32"` (pointer entry point of `rm_czt_cobol.c`, see below)

### amplitude_phase_u

Turns the uncertainty of one complex spectrum value into an uncertainty of its amplitude and of its phase.

**Inputs:**
- `value`: one complex output value. Finite.
- `variance`: its `Variance` record. Finite, not negative, and the covariance must fit the two variances (positive semidefinite).

**Result:** The pair `(amplitude, phase)` of standard uncertainties. The phase uncertainty is in radians. In the example of the code, `10 + 0i` with variances `0.01` and `0.04` gives an amplitude uncertainty of 0.1 and a phase uncertainty of 0.02.

**It fails when:** `value` is not finite, or `variance` is not valid (an input error that names `value` or `variance`); or the squared amplitude is not greater than the sum of the two variances, because the value is then zero within its uncertainty.

**How to call it:**
- 64-bit (COMP-2): `CALL STATIC "rmcobol_amplitude_phase_u"` (pointer entry point of `rm_czt_cobol.c`, see below)
- 32-bit (COMP-1): `CALL STATIC "rmcobol_amplitude_phase_u_f32"` (pointer entry point of `rm_czt_cobol.c`, see below)

## Functions that cannot be called directly

GnuCOBOL cannot pass a 32-bit `COMP-1` scalar `BY VALUE` (it sends a 64-bit number), and it cannot pass a C struct by value.
So these C functions cannot be called with `CALL` on their own:

- `rm_czt_czt_spiral`, `rm_czt_czt_spiral_f32`: they take the complex numbers `a` and `w` by value.
- `rm_czt_amplitude_phase_u`, `rm_czt_amplitude_phase_u_f32`: they take a complex value and a variance by value.
- Every `_f32` function that takes a `float` scalar: `czt_direct`, `czt`, `band_frequencies`, `zoom_fft`, `frft`, `dtft_band`, `dtft_band_real`, `czt_batch`, `czt_u`, `frft_u`, `dtft_band_u`, `dtft_band_real_u` and `zoom_fft_u`.

For each of them, `cobol/src/rm_czt_cobol.c` has an entry point with the name `rmcobol_` plus the C name without `rm_czt_`.
It takes each such scalar by pointer. Give it the item `BY REFERENCE`. The other arguments stay as they are.
The 64-bit functions with scalar `COMP-2` arguments, and `frft_inverse_f32`, `czt_scratch_len` and `status_message`, are called directly.

The library has no callback argument. No function needs a `PROCEDURE-POINTER`.

## Release notes

- 0.1.0: copybooks for every struct, status code and constant of the C header; every C function in both precisions, with the `_u` functions for uncertainty; pointer entry points for the functions that COBOL cannot call directly.

## Source

The source folder: https://github.com/ricemath/ricemath-czt/tree/main/cobol

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
