# ricemath-czt for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-czt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-czt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-czt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-czt/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-czt/blob/main/blood/README.md)

## What it does

This library finds which frequencies a sampled signal contains.
You pick the frequencies. You can zoom into a narrow band or follow a spiral.
You can also get the uncertainty of each result.
Visual Basic has no second package. A Visual Basic program calls the .NET assembly `RiceMath.Czt` of this library.
The page is for VB.NET with .NET 10 or newer.
VBA in Office is not covered. For Office, use the [Excel page](../docs/excel.md).

## Install

Install the package with this command:

```sh
dotnet add package RiceMath.Czt
```

If the registry does not have this version, build it from the source. From the repository root, run these steps:

```sh
cargo build --release -p ricemath-czt-capi
```

Then add a project reference to `csharp/src/RiceMath.Czt.csproj` in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="csharp/src/RiceMath.Czt.csproj" />
</ItemGroup>
```

Use the path from your project to that file.
Set the environment variable `RICEMATH_CZT_LIB` to the path of the C library file in `target/release/`.
This is `libricemath_czt_capi.so` on Linux, `libricemath_czt_capi.dylib` on macOS and `ricemath_czt_capi.dll` on Windows.

## Example

```vb
Imports System
Imports RiceMath.Czt

Module Example
    Sub Main()
        Dim x(2) As Complex64
        For i As Integer = 0 To 2
            x(i) = New Complex64(1.0, 0.0)
        Next
        Dim result As Complex64() = Spectrum.CztSpiral(x, New Complex64(1.0, 0.0), New Complex64(0.5, 0.0), 3)
        For Each c As Complex64 In result
            Console.WriteLine("{0} {1}", c.Re, c.Im)
        Next
    End Sub
End Module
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

```vb
Try
    Spectrum.Czt(New Complex64() {New Complex64(1.0, 0.0), New Complex64(0.0, 0.0)}, 0.0, 2.0, 1)
Catch ex As CztException
    Console.WriteLine("{0} {1} {2}", ex.Kind, ex.Argument, ex.Reason)
End Try
```

Output:

```text
InvalidInput step must be from -1 to 1 cycles for each sample
```

The process does not stop. A status code of the C library never reaches your code as a number.

## Read a result with a standard deviation

A function with a name that ends in `U` takes `stdDev`, the standard uncertainty of each sample.
`stdDev` has the same layout as `x`.
It returns `Uncertain64` (or `Uncertain32` for `Single`) with two fields:

- `Values`: the outputs, each a `Complex64` with `Re` and `Im`.
- `Variances`: the variances, each a `Variance64` with `Re`, `Im` and `Cov`.
  The unit of a variance is the square of the unit of `x`.

The standard deviation of an output is the square root of its variance.
`AmplitudePhaseU` returns `AmplitudePhase64` (or `AmplitudePhase32`) with the fields `Amplitude` and `Phase`.
`Phase` is in radians.

## Functions

Each function is a shared method of the class `Spectrum`.
Each function has a form for `Double` and a form for `Single`. They share one line below.
You give the output length `m`. Frequencies are in cycles per sample, unless the text says another unit.
A complex number is `Complex64` (or `Complex32`) with `Re` and `Im`.

| Function | Inputs, with units | Result, with unit |
| --- | --- | --- |
| `CztDirect(x, start, step, m)` | `x`: complex samples; `start`, `step`: cycles per sample | `m` complex values of the defining sum |
| `Czt(x, start, step, m)` | `x`: complex samples; `start`, `step`: cycles per sample | `m` complex values, by the method of Bluestein |
| `CztScratchLen(n, m)` | `n`, `m`: counts | size of the scratch space of `Czt` in complex items, or `Nothing` when it does not fit |
| `CztSpiral(x, a, w, m)` | `x`: complex samples; `a`, `w`: unitless complex numbers | `m` complex values on a spiral |
| `BandFrequencies(low, high, includeHigh, m)` | `low`, `high`: cycles per sample | `m` equally spaced frequencies, in cycles per sample |
| `ZoomFft(x, low, high, rate, includeHigh, m)` | `x`: real samples; `low`, `high`, `rate`: same unit for the three | `m` complex values in the band |
| `Frft(x, alpha)` | `x`: complex samples; `alpha`: unitless | complex values of the fractional Fourier sum |
| `FrftInverse(x)` | `x`: complex values of the fractional sum | the samples, at `alpha = 1/n` |
| `DtftBand(x, start, step, m)` | `x`: complex samples; `start`, `step`: cycles per sample | `m` complex values of the band |
| `DtftBandReal(x, start, step, m)` | `x`: real samples; `start`, `step`: cycles per sample | `m` complex values of the band |
| `CztBatch(x, n, start, step, m)` | `x`: rows of complex samples; `n`: row length; `start`, `step`: cycles per sample | `m` complex values for each row |
| `CztU(x, stdDev, start, step, m)` | `x`: complex samples; `stdDev`: in the unit of `x`; `start`, `step`: cycles per sample | `Uncertain64`: values and variances |
| `FrftU(x, stdDev, alpha)` | `x`: complex samples; `stdDev`: in the unit of `x`; `alpha`: unitless | `Uncertain64`: values and variances |
| `DtftBandU(x, stdDev, start, step, m)` | `x`: complex samples; `stdDev`: in the unit of `x`; `start`, `step`: cycles per sample | `Uncertain64`: values and variances |
| `DtftBandRealU(x, stdDev, start, step, m)` | `x`: real samples; `stdDev`: in the unit of `x`; `start`, `step`: cycles per sample | `Uncertain64`: values and variances |
| `ZoomFftU(x, stdDev, low, high, rate, includeHigh, m)` | `x`: real samples; `stdDev`: in the unit of `x`; `low`, `high`, `rate`: same unit for the three | `Uncertain64`: values and variances |
| `AmplitudePhaseU(value, variance)` | `value`: complex, in a unit; `variance`: `Variance64`, the square of that unit | `AmplitudePhase64`: amplitude in the unit of the value, phase in radians |

### Functions that Visual Basic cannot call this way

- `rm_czt_status_message`: it writes the text of a status code. No method exists,
  because a status code never reaches the caller. `CztException` gives the kind, the argument and the reason.

The library has no function that takes a callback.

## Release notes

- 0.1.0: Visual Basic example and tests over the C# assembly.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
