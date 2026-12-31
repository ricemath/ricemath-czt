# ricemath-czt for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-czt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-czt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-czt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-czt/blob/main/vb/README.md)

## What it does

This library finds which frequencies a sampled signal contains.
You pick the frequencies. You can zoom into a narrow band or follow a spiral.
You can also get the uncertainty of each result.
The package `RiceMathCzt` is a thin layer over the C library of this project.
It does no calculation. Its functions throw an error when the C library rejects an input.
Each function has a form for `Double` and a form for `Float`.

This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.
The package is not on a package index. You build it from the source folder.

## Install

You need Swift 6 and Rust. Do these steps from the repository root.
First build the C library with cargo:

```sh
cargo build --release -p ricemath-czt-capi
```

Then use a path dependency on the `swift/` folder. In the `Package.swift` of your program:

```swift
dependencies: [
    .package(path: "path/to/ricemath-czt/swift"),
],
targets: [
    .executableTarget(name: "MyProgram", dependencies: [
        .product(name: "RiceMathCzt", package: "swift"),
    ]),
]
```

Tell the linker where the C library is. Use the full path of `target/release`:

```sh
swift build -Xlinker -L -Xlinker /path/to/ricemath-czt/target/release \
    -Xlinker -rpath -Xlinker /path/to/ricemath-czt/target/release
```

## Example

```swift
import RiceMathCzt

let x: [Double] = [1, 0, 1, 0, 1, 0]
print(try cztSpiral(x, aRe: 1, wRe: 0.5, m: 3))
```

Output:

```text
[3.0, 0.0, 1.75, 0.0, 1.3125, 0.0]
```

A complex array holds pairs: the real part, then the imaginary part.
The result has three complex numbers: 3, 1.75 and 1.3125.
Write the type of an array literal, as in `[Double]` above. A bare literal fits `Double` and `Float`, and the compiler cannot choose.

## Read an error

A rejected call throws `CztError`. It has three fields:

- `kind`: a `CztErrorKind`: `.invalidInput`, `.length`, `.overflow`, `.nullPointer` or `.internalFailure`.
- `argument`: the name of the argument that broke the rule.
- `reason`: the rule.

```swift
do {
    _ = try czt([1, 0] as [Double], step: 2, m: 1)
} catch let error as CztError {
    print(error.kind, error.argument, error.reason)
}
```

Output:

```text
invalidInput step must be from -1 to 1 cycles for each sample
```

The process does not stop. A status code of the C library never reaches your code as a number.

## Read a result with a standard deviation

A function with a name that ends in `U` takes `sd`, the standard uncertainty of each sample.
`sd` has the same layout as `x`.
It returns `Uncertain` (or `Uncertain32` for `Float`) with two fields:

- `values`: the outputs as pairs: real part, imaginary part.
- `variance`: the variances as triples: real part, imaginary part and covariance.
  The unit of a variance is the square of the unit of `x`.

The standard deviation of an output is the square root of its variance.
`amplitudePhaseU` returns `AmplitudePhase` (or `AmplitudePhase32`) with the fields `amplitude` and `phase`.
`phase` is in radians.
All result types are `Sendable`. You can call the functions from many threads.

## Functions

Each function is a top-level function of the module `RiceMathCzt`.
Each function has a form for `Double` and a form for `Float`. They share one line below.
You give the output length `m`. Frequencies are in cycles per sample, unless the text says another unit.
A function that has `start` takes 0 when you give no `start`.
A function that has `includeHigh` takes `false` when you give none.

| Function | Inputs, with units | Result, with unit |
| --- | --- | --- |
| `cztDirect(x, start:, step:, m:)` | `x`: complex samples; `start`, `step`: cycles per sample | `m` complex values of the defining sum |
| `czt(x, start:, step:, m:)` | `x`: complex samples; `start`, `step`: cycles per sample | `m` complex values, by the method of Bluestein |
| `cztScratchLen(n:, m:)` | `n`, `m`: counts | size of the scratch space of `czt` in complex items, or `nil` when it does not fit |
| `cztSpiral(x, aRe:, aIm:, wRe:, wIm:, m:)` | `x`: complex samples; `a`, `w`: unitless complex numbers | `m` complex values on a spiral |
| `bandFrequencies(low:, high:, includeHigh:, m:)` | `low`, `high`: cycles per sample | `m` equally spaced frequencies, in cycles per sample |
| `zoomFft(x, low:, high:, rate:, includeHigh:, m:)` | `x`: real samples; `low`, `high`, `rate`: same unit for the three | `m` complex values in the band |
| `frft(x, alpha:)` | `x`: complex samples; `alpha`: unitless | complex values of the fractional Fourier sum |
| `frftInverse(x)` | `x`: complex values of the fractional sum | the samples, at `alpha = 1/n` |
| `dtftBand(x, start:, step:, m:)` | `x`: complex samples; `start`, `step`: cycles per sample | `m` complex values of the band |
| `dtftBandReal(x, start:, step:, m:)` | `x`: real samples; `start`, `step`: cycles per sample | `m` complex values of the band |
| `cztBatch(x, n:, start:, step:, m:)` | `x`: rows of complex samples; `n`: row length; `start`, `step`: cycles per sample | `m` complex values for each row, rows one after another |
| `cztU(x, sd:, start:, step:, m:)` | `x`: complex samples; `sd`: in the unit of `x`; `start`, `step`: cycles per sample | `Uncertain`: values and variances |
| `frftU(x, sd:, alpha:)` | `x`: complex samples; `sd`: in the unit of `x`; `alpha`: unitless | `Uncertain`: values and variances |
| `dtftBandU(x, sd:, start:, step:, m:)` | `x`: complex samples; `sd`: in the unit of `x`; `start`, `step`: cycles per sample | `Uncertain`: values and variances |
| `dtftBandRealU(x, sd:, start:, step:, m:)` | `x`: real samples; `sd`: in the unit of `x`; `start`, `step`: cycles per sample | `Uncertain`: values and variances |
| `zoomFftU(x, sd:, low:, high:, rate:, includeHigh:, m:)` | `x`: real samples; `sd`: in the unit of `x`; `low`, `high`, `rate`: same unit for the three | `Uncertain`: values and variances |
| `amplitudePhaseU(re:, im:, varRe:, varIm:, cov:)` | `re`, `im`: in the unit of the value; variances: its square | `AmplitudePhase`: amplitude in the unit of the value, phase in radians |

### Functions that this package does not have

- `rm_czt_status_message`: it writes the text of a status code. No Swift function exists,
  because a status code never reaches the caller. `CztError` gives the kind, the argument and the reason.

The library has no function that takes a callback.

## Release notes

- 0.1.0: local package for Swift 6 on Linux, for every C function in both precisions, built from the source folder. The parts for iPhone and Mac are not in this release. Nothing is published.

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
