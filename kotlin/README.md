# ricemath-czt for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-czt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-czt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-czt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-czt/blob/main/vb/README.md)

## What it does

This library finds which frequencies a sampled signal contains.
You pick the frequencies. You can zoom into a narrow band or follow a spiral.
You can also get the uncertainty of each result.
The package `com.ricemath.czt.kotlin` is a thin layer over the Java package `com.ricemath.czt`.
It adds named arguments, default values and results with field names. It does no calculation.
It runs on the desktop and server JVM with Java 22 or later. It does not run on Android.

## Install

Build the package from the source folder. Do these steps from the repository root:

```sh
cargo build --release -p ricemath-czt-capi
javac --release 22 -d target/kotlin/java $(find java/src/main/java -name '*.java')
kotlinc -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes kotlin/src/main/kotlin
```

Put `target/kotlin/classes` and `target/kotlin/java` on the class path of your program.
Set the system property `ricemath.czt.lib` to the path of the C library file in `target/release/`.
Run your program with `--enable-native-access=ALL-UNNAMED`.

## Example

```kotlin
import com.ricemath.czt.kotlin.cztSpiral

fun main() {
    val x = doubleArrayOf(1.0, 0.0, 1.0, 0.0, 1.0, 0.0)
    println(cztSpiral(x, aRe = 1.0, wRe = 0.5, m = 3).toList())
}
```

Output:

```text
[3.0, 0.0, 1.75, 0.0, 1.3125, 0.0]
```

A complex array holds pairs: the real part, then the imaginary part.
The result has three complex numbers: 3, 1.75 and 1.3125.

## Read an error

A rejected call throws `CztException`. It is an unchecked exception. It has three fields:

- `kind()`: `INVALID_INPUT`, `LENGTH`, `OVERFLOW`, `NULL_POINTER` or `INTERNAL`.
- `argument()`: the argument that broke the rule.
- `reason()`: the rule.

```kotlin
try {
    czt(doubleArrayOf(1.0, 0.0), step = 2.0, m = 1)
} catch (error: CztException) {
    println("${error.kind()} ${error.argument()} ${error.reason()}")
}
```

Output:

```text
INVALID_INPUT step must be from -1 to 1 cycles for each sample
```

The process does not stop. A status code of the C library never reaches your code as a number.

## Read a result with a standard deviation

A function with a name that ends in `U` takes `sd`, the standard uncertainty of each sample.
`sd` has the same layout as `x`.
It returns `Uncertain` (or `Uncertain32` for floats) with two fields:

- `values`: the outputs as pairs: real part, imaginary part.
- `variance`: the variances as triples: real part, imaginary part and covariance.
  The unit of a variance is the square of the unit of `x`.

The standard deviation of an output is the square root of its variance.
`amplitudePhaseU` returns `AmplitudePhase` (or `AmplitudePhase32`) with the fields `amplitude` and `phase`.
`phase` is in radians.

## Functions

Each function is a top-level function of the package `com.ricemath.czt.kotlin`.
Each function has a form for `DoubleArray` and a form for `FloatArray`. They share one line below.
You give the output length `m`. Frequencies are in cycles per sample, unless the text says another unit.
A function that has `start` takes 0.0 when you give no `start`.
A function that has `includeHigh` takes `false` when you give none.

| Function | Inputs, with units | Result, with unit |
| --- | --- | --- |
| `cztDirect(x, start, step, m)` | `x`: complex samples; `start`, `step`: cycles per sample | `m` complex values of the defining sum |
| `czt(x, start, step, m)` | `x`: complex samples; `start`, `step`: cycles per sample | `m` complex values, by the method of Bluestein |
| `cztScratchLen(n, m)` | `n`, `m`: counts | size of the scratch space of `czt` in complex items, or `null` when it does not fit |
| `cztSpiral(x, aRe, aIm, wRe, wIm, m)` | `x`: complex samples; `a`, `w`: unitless complex numbers | `m` complex values on a spiral |
| `bandFrequencies(low, high, includeHigh, m)` | `low`, `high`: cycles per sample | `m` equally spaced frequencies, in cycles per sample |
| `zoomFft(x, low, high, rate, includeHigh, m)` | `x`: real samples; `low`, `high`, `rate`: same unit for the three | `m` complex values in the band |
| `frft(x, alpha)` | `x`: complex samples; `alpha`: unitless | complex values of the fractional Fourier sum |
| `frftInverse(x)` | `x`: complex values of the fractional sum | the samples, at `alpha = 1/n` |
| `dtftBand(x, start, step, m)` | `x`: complex samples; `start`, `step`: cycles per sample | `m` complex values of the band |
| `dtftBandReal(x, start, step, m)` | `x`: real samples; `start`, `step`: cycles per sample | `m` complex values of the band |
| `cztBatch(x, n, start, step, m)` | `x`: rows of complex samples; `n`: row length; `start`, `step`: cycles per sample | `m` complex values for each row |
| `cztU(x, sd, start, step, m)` | `x`: complex samples; `sd`: in the unit of `x`; `start`, `step`: cycles per sample | `Uncertain`: values and variances |
| `frftU(x, sd, alpha)` | `x`: complex samples; `sd`: in the unit of `x`; `alpha`: unitless | `Uncertain`: values and variances |
| `dtftBandU(x, sd, start, step, m)` | `x`: complex samples; `sd`: in the unit of `x`; `start`, `step`: cycles per sample | `Uncertain`: values and variances |
| `dtftBandRealU(x, sd, start, step, m)` | `x`: real samples; `sd`: in the unit of `x`; `start`, `step`: cycles per sample | `Uncertain`: values and variances |
| `zoomFftU(x, sd, low, high, rate, includeHigh, m)` | `x`: real samples; `sd`: in the unit of `x`; `low`, `high`, `rate`: same unit for the three | `Uncertain`: values and variances |
| `amplitudePhaseU(re, im, varRe, varIm, cov)` | `re`, `im`: in the unit of the value; variances: its square | `AmplitudePhase`: amplitude in the unit of the value, phase in radians |

### Functions that this package does not have

- `rm_czt_status_message`: it writes the text of a status code. No Kotlin function exists,
  because a status code never reaches the caller. `CztException` gives the kind, the argument and the reason.

The library has no function that takes a callback.

## Release notes

- 0.1.0: package for every C function in both precisions, built from the source folder.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-APACHE), at your option.


## C number form coverage

- `rm_czt_frft_ratio`: the forms of this language come with its own task.
- `rm_czt_frft_i64`: the forms of this language come with its own task.
- `rm_czt_czt_direct_ratio`: the forms of this language come with its own task.
- `rm_czt_czt_direct_i64`: the forms of this language come with its own task.
- `rm_czt_czt_ratio`: the forms of this language come with its own task.
- `rm_czt_czt_i64`: the forms of this language come with its own task.
- `rm_czt_czt_batch_ratio`: the forms of this language come with its own task.
- `rm_czt_czt_batch_i64`: the forms of this language come with its own task.
- `rm_czt_zoom_fft_ratio`: the forms of this language come with its own task.
- `rm_czt_zoom_fft_i64`: the forms of this language come with its own task.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
