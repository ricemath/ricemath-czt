# ricemath-czt for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-czt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-czt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-czt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-czt/blob/main/vb/README.md)

## What it does

This library finds which frequencies a sampled signal contains.
You pick the frequencies. You can zoom into a narrow band or follow a spiral.
You can also get the uncertainty of each result.
The assembly `RiceMath.Czt` calls the C library with source-generated P/Invoke (`LibraryImport`).
It targets `net10.0`. It needs no other package.

## Install

Add the package to a .NET project with this command:

```sh
dotnet add package RiceMath.Czt
```

If the registry does not have this version, build it from the source. From the repository root, run these steps:

```sh
cargo build --release -p ricemath-czt-capi
dotnet build csharp/src/RiceMath.Czt.csproj -c Release
dotnet add <your project>.csproj reference csharp/src/RiceMath.Czt.csproj
```

The first step builds the C library `ricemath_czt_capi` in `target/release/`.
Set the environment variable `RICEMATH_CZT_LIB` to the path of this file when you use the project reference.

The package carries one native file for each of these platforms, in `runtimes/<rid>/native/`:

- `linux-x64`
- `linux-arm64`
- `osx-x64`
- `osx-arm64`
- `win-x64`

The assembly calls the C library `ricemath_czt_capi`. The loader looks for it in this order:

1. The file named by the environment variable `RICEMATH_CZT_LIB`, a path to the file.
2. The file of your platform that comes with the package, in `runtimes/<rid>/native/` or next to the assembly.
3. The system library path.

No setting is required when the package supplies the file of your platform.

The file is `libricemath_czt_capi.so` on Linux, `libricemath_czt_capi.dylib` on macOS
and `ricemath_czt_capi.dll` on Windows.
When no file loads, the error message names the variable and this file name.

## Example

```csharp
using System;
using System.Linq;
using RiceMath.Czt;

var x = Enumerable.Repeat(new Complex64(1, 0), 3).ToArray();
Complex64[] result = Spectrum.CztSpiral(x, new Complex64(1, 0), new Complex64(0.5, 0), 3);
foreach (Complex64 c in result)
{
    Console.WriteLine($"{c.Re} {c.Im}");
}
```

Output:

```text
3 0
1.75 0
1.3125 0
```

The result has three complex numbers: 3, 1.75 and 1.3125.

## Read an error

A rejected call throws `CztException`. It has three properties:

- `Kind`: `InvalidInput`, `Length`, `Overflow`, `NullPointer` or `Internal`.
- `Argument`: the argument that broke the rule.
- `Reason`: the rule.

```csharp
try
{
    Spectrum.Czt(new[] { new Complex64(1, 0), new Complex64(0, 0) }, 0.0, 2.0, 1);
}
catch (CztException error)
{
    Console.WriteLine($"{error.Kind} {error.Argument} {error.Reason}");
}
```

Output:

```text
InvalidInput step must be from -1 to 1 cycles for each sample
```

The process does not stop. A status code of the C library never reaches your code as a number.
A callback that throws never crosses the C call. The library has no function that takes a callback.

## Functions

Each function is a static method of `Spectrum`. Each has a form for `double` and a form for `float`.
You give the output length `m`. Frequencies are in cycles per sample, unless the text says another unit.
A complex number is `Complex64` (or `Complex32`): `Re` and `Im`. A variance is `Variance64` (or `Variance32`):
`Re`, `Im` and `Cov`. Inputs are `ReadOnlySpan<T>`, so an array works too.
A name that ends in `U` takes the standard uncertainty of each sample (`stdDev`, the same layout as `x`)
and returns `Uncertain64` (or `Uncertain32`): `Values` and `Variances`.
The plain name has no optional `stdDev` argument, because the result type differs.

- `CztDirect(x, start, step, m)`: the transform of `x` by the defining sum.
- `Czt(x, start, step, m)`: the fast transform of `x`, by the method of Bluestein.
- `CztScratchLen(n, m)`: the size of the scratch space of `Czt`, in complex items. It returns `nuint?`; it is `null` when the size does not fit.
- `CztSpiral(x, a, w, m)`: the transform of `x` on a spiral. The points are `a` times `w` to the power of minus the index.
- `BandFrequencies(low, high, includeHigh, m)`: equally spaced frequencies of a band. A true `includeHigh` includes `high`.
- `ZoomFft(x, low, high, rate, includeHigh, m)`: the transform of a real signal in a band. `x` is real. `rate` is the sample rate, in the unit of the band.
- `Frft(x, alpha)`: the fractional Fourier sum of `x` at `alpha`.
- `FrftInverse(x)`: the inverse of the fractional sum at `alpha = 1/n`.
- `DtftBand(x, start, step, m)`: the transform of complex samples in a band, in cycles per sample.
- `DtftBandReal(x, start, step, m)`: the same for real samples.
- `CztBatch(x, n, start, step, m)`: the fast transform of rows of length `n` that share one chirp. The result holds `m` outputs for each row.
- `CztU(x, stdDev, start, step, m)`: the fast transform of `x` with the variance of each output.
- `FrftU(x, stdDev, alpha)`: the fractional Fourier sum with the variance of each output.
- `DtftBandU(x, stdDev, start, step, m)`: the band transform of complex samples with the variance of each output.
- `DtftBandRealU(x, stdDev, start, step, m)`: the band transform of real samples with the variance of each output.
- `ZoomFftU(x, stdDev, low, high, rate, includeHigh, m)`: the transform of a real signal in a band with the variance of each output.
- `AmplitudePhaseU(value, variance)`: the uncertainty of the amplitude and of the phase of a value from its variance. It returns `AmplitudePhase64` (or `AmplitudePhase32`).

### Functions that C# cannot call this way

- `rm_czt_status_message`: it writes the text of a status code. No C# method exists,
  because a status code never reaches the caller. `CztException` gives the kind, the argument and the reason.

## F# example

```fsharp
open RiceMath.Czt

let x = Array.create 3 (Complex64(1.0, 0.0))
let result = Spectrum.CztSpiral(x, Complex64(1.0, 0.0), Complex64(0.5, 0.0), 3)
for c in result do
    printfn "%g %g" c.Re c.Im
```

## Visual Basic example

```vb
Imports RiceMath.Czt

Module Example
    Sub Main()
        Dim x(2) As Complex64
        For i As Integer = 0 To 2
            x(i) = New Complex64(1.0, 0.0)
        Next
        Dim result = Spectrum.CztSpiral(x, New Complex64(1.0, 0.0), New Complex64(0.5, 0.0), 3)
        For Each c In result
            Console.WriteLine("{0} {1}", c.Re, c.Im)
        Next
    End Sub
End Module
```

## Threads

The methods keep no state. Each call uses its own memory.
You can call them from more than one thread.

## Release notes

- 0.1.0: local assembly for every C function in both precisions,
  with error details and the loader order above. The package `RiceMath.Czt` is built and tested here.
  The package includes the C library for each listed platform.

## Source

The source folder: https://github.com/ricemath/ricemath-czt/tree/main/csharp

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
