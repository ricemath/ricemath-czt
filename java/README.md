# ricemath-czt for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-czt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-czt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-czt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-czt/blob/main/vb/README.md)

## What it does

This library finds which frequencies a sampled signal contains.
You pick the frequencies. You can zoom into a narrow band or follow a spiral.
You can also get the uncertainty of each result.
The package `com.ricemath.czt` calls the C library with the Foreign Function and Memory API.
It needs Java 22 or later. It uses no JNI and no other package.

## Install

Maven install:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-czt</artifactId>
  <version>0.1.0</version>
</dependency>
```

Gradle install:

```groovy
implementation 'com.ricemath:ricemath-czt:0.1.0'
```

If the registry does not have this version, build it from the source. From the repository root, run these steps:

```sh
cargo build --release -p ricemath-czt-capi
javac --release 22 -d target/java/classes java/src/main/java/com/ricemath/czt/*.java
jar --create --file target/ricemath-czt.jar -C target/java/classes .
```

Put `target/ricemath-czt.jar` on the class path of your program.
Set the system property `ricemath.czt.lib` to the path of the C library file in `target/release/`.

The published jar holds the C library for these platforms, in `native/<os>-<arch>/`:

- `linux-x86_64`, `linux-aarch64`
- `macos-x86_64`, `macos-aarch64`
- `windows-x86_64`, `windows-aarch64`

The loader writes the file to a private temporary folder, loads it and removes it at the end.
On another platform the error names the platform and the property `ricemath.czt.lib`.

Run your program with `--enable-native-access=ALL-UNNAMED`.
The library finds the C library file in this order:

1. The system property `ricemath.czt.lib`, a path to the file.
2. The environment variable `RICEMATH_CZT_LIB`, a path to the file.
3. The file of your platform in the jar, under `/native/<os>-<arch>/`.
4. The system library path.

The file is `libricemath_czt_capi.so` on Linux, `libricemath_czt_capi.dylib` on macOS
and `ricemath_czt_capi.dll` on Windows.
When no file loads, the error message names the property and this file name.

## Example

```java
import com.ricemath.czt.Czt;
import java.util.Arrays;

public class Example {
    public static void main(String[] args) {
        double[] x = {1, 0, 1, 0, 1, 0};
        System.out.println(Arrays.toString(Czt.cztSpiral(x, 1, 0, 0.5, 0, 3)));
    }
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

```java
try {
    Czt.czt(new double[] {1, 0}, 0.0, 2.0, 1);
} catch (CztException error) {
    System.out.println(error.kind() + " " + error.argument() + " " + error.reason());
}
```

Output:

```text
INVALID_INPUT step must be from -1 to 1 cycles for each sample
```

The process does not stop. A status code of the C library never reaches your code as a number.

## Functions

Each function is a static method of `Czt`. Each has a form for `double[]` and a form for `float[]`.
You give the output length `m`. Frequencies are in cycles per sample, unless the text says another unit.
An array of complex numbers holds pairs. A variance array holds triples:
real part, imaginary part and covariance.
A name that ends in `U` takes the standard uncertainty of each sample (`sd`, the same layout as `x`)
and returns `Uncertain` (or `Uncertain32` for floats): `values()` and `variance()`.

- `cztDirect(x, start, step, m)`: the transform of `x` by the defining sum.
- `czt(x, start, step, m)`: the fast transform of `x`, by the method of Bluestein.
- `cztScratchLen(n, m)`: the size of the scratch space of `czt`, in complex items. It returns an `OptionalLong`; it is empty when the size does not fit.
- `cztSpiral(x, aRe, aIm, wRe, wIm, m)`: the transform of `x` on a spiral.
- `bandFrequencies(low, high, includeHigh, m)`: equally spaced frequencies of a band. A true `includeHigh` includes `high`.
- `zoomFft(x, low, high, rate, includeHigh, m)`: the transform of a real signal in a band. `x` is real.
- `frft(x, alpha)`: the fractional Fourier sum of `x` at `alpha`.
- `frftInverse(x)`: the inverse of the fractional sum at `alpha = 1/n`.
- `dtftBand(x, start, step, m)`: the transform of complex samples in a band, in cycles per sample.
- `dtftBandReal(x, start, step, m)`: the same for real samples.
- `cztBatch(x, n, start, step, m)`: the fast transform of rows of length `n` that share one chirp. The result holds `m` outputs for each row.
- `cztU(x, sd, start, step, m)`: the fast transform of `x` with the variance of each output.
- `frftU(x, sd, alpha)`: the fractional Fourier sum with the variance of each output.
- `dtftBandU(x, sd, start, step, m)`: the band transform of complex samples with the variance of each output.
- `dtftBandRealU(x, sd, start, step, m)`: the band transform of real samples with the variance of each output.
- `zoomFftU(x, sd, low, high, rate, includeHigh, m)`: the transform of a real signal in a band with the variance of each output.
- `amplitudePhaseU(re, im, varRe, varIm, cov)`: the uncertainty of the amplitude and of the phase of a value from its variance. It returns `AmplitudePhase` (or `AmplitudePhase32`).

### Functions that Java cannot call this way

- `rm_czt_status_message`: it writes the text of a status code. No Java method exists,
  because a status code never reaches the caller. `CztException` gives the kind, the argument and the reason.

The library has no function that takes a callback.

## Threads

The methods keep no state. Each call uses its own memory, which is freed at the end of the call.
You can call them from more than one thread.

## Release notes

- 0.1.0: local package for every C function in both precisions,
  with error details and the loader order above.

## Source

The source folder: https://github.com/ricemath/ricemath-czt/tree/main/java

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
