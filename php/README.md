# ricemath-czt for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-czt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-czt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-czt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-czt/blob/main/vb/README.md)

## What it does

This library finds which frequencies a sampled signal contains.
You pick the frequencies. You can zoom into a narrow band or follow a spiral.
You can also get the uncertainty of each result.
The package `ricemath/czt` calls the C library with the FFI extension of PHP.
It needs PHP 8.2 or later and `ext-ffi`. It needs no other package.

## Install

The package is not on Packagist. Build it from the source. Do these steps:

1. Copy the `php/` folder of this repository to your project, for example to `libs/czt/`.
2. Build the C library from the repository root: `cargo build --release -p ricemath-czt-capi`.
3. Copy the file from `target/release/` to `libs/czt/lib/`.
   The file is `libricemath_czt_capi.so` on Linux, `libricemath_czt_capi.dylib` on macOS
   and `ricemath_czt_capi.dll` on Windows.
4. Add a Composer path repository to the `composer.json` of your project, and require the package:

```json
{
    "repositories": [{"type": "path", "url": "libs/czt"}],
    "require": {"ricemath/czt": "*@dev"}
}
```

Run `composer update ricemath/czt`.

The library finds the C library file in this order:

1. The environment variable `RICEMATH_CZT_LIB`, a path to the file.
2. The file in the folder `lib/` of the package.
3. The system library search of your platform.

When no file loads, the error names each place that it tried.

### The FFI extension

The extension `ffi` must be loaded. For a command line program, set `ffi.enable=1`
(`php -d ffi.enable=1 program.php`, or a line in `php.ini`).
For a web server (PHP-FPM or mod_php) the default value of `ffi.enable` is `preload`.
Then FFI works only in a script that the server preloads.
Set `ffi.enable=1` in `php.ini` for the server, or preload the package:
set `opcache.preload` to a script that includes `src/Native.php` and calls `RiceMath\Czt\Native::ffi()`.

## Example

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Czt\Czt;

$x = [1, 0, 1, 0, 1, 0];
echo implode(' ', Czt::cztSpiral($x, 1, 0, 0.5, 0, 3)), "\n";
```

Output:

```text
3 0 1.75 0 1.3125 0
```

A complex list holds pairs: the real part, then the imaginary part.
The result has three complex numbers: 3, 1.75 and 1.3125.

## Read an error

A rejected call throws `RiceMath\Czt\CztException`. It has three public fields:

- `kind`: a case of the enum `ErrorKind`: `InvalidInput`, `Length`, `Overflow`, `NullPointer`, `Internal`
  or `Library` (the C library did not load).
- `argument`: the argument that broke the rule.
- `reason`: the rule.

```php
try {
    Czt::czt([1, 0], 0.0, 2.0, 1);
} catch (CztException $error) {
    echo $error->kind->name, ' ', $error->argument, ' ', $error->reason, "\n";
}
```

Output:

```text
InvalidInput step must be from -1 to 1 cycles for each sample
```

The process does not stop. A status code of the C library never reaches your code as a number.

## Read a result with a standard deviation

A function with the letter `U` at the end of its name takes the standard uncertainty of each sample
(`$sd`, the same layout as `$x`). It returns an `Uncertain` object with two read-only lists:

- `values`: the outputs, as pairs of real part and imaginary part.
- `variance`: the variance of each output, as triples: real part, imaginary part and covariance.

The note of a result: the variance is the square of the standard uncertainty.
`amplitudePhaseU` turns one value and its variance into an `AmplitudePhase` object:
`amplitude` and `phase` are the standard uncertainties of the amplitude and of the phase of that value.

## Functions

Each function is a static method of `RiceMath\Czt\Czt`. Each has a form for double
and a form with the suffix `F32` for float (they share a line below).
The list `$x` holds complex numbers as pairs, unless the table says that it is real.
You give the output length `$m`. Frequencies are in cycles per sample, unless the text says another unit.
A name that ends in `U` (or `UF32`) takes `$sd` and returns `Uncertain`.

| Function | Inputs | Result |
| --- | --- | --- |
| `cztDirect`, `cztDirectF32` | `$x`, `$start`, `$step` (cycles per sample), `$m` | the transform of `$x` by the defining sum: pairs |
| `czt`, `cztF32` | `$x`, `$start`, `$step` (cycles per sample), `$m` | the fast transform of `$x`: pairs |
| `cztScratchLen` | `$n` samples, `$m` outputs (items) | the size of the scratch space of `czt`, in complex items; `null` when it does not fit |
| `cztSpiral`, `cztSpiralF32` | `$x`, `$aRe`, `$aIm`, `$wRe`, `$wIm` (unitless), `$m` | the transform of `$x` on a spiral: pairs |
| `bandFrequencies`, `bandFrequenciesF32` | `$low`, `$high` (same unit as `$rate`, not negative), `$includeHigh`, `$m` | equally spaced frequencies of a band, in the unit of `$low` |
| `zoomFft`, `zoomFftF32` | real `$x`, `$low`, `$high`, `$rate` (hertz or any one unit), `$includeHigh`, `$m` | the transform of a real signal in a band: pairs |
| `frft`, `frftF32` | `$x`, `$alpha` (cycles per sample and output index) | the fractional Fourier sum of `$x`: pairs |
| `frftInverse`, `frftInverseF32` | `$x` | the inverse of the fractional sum at `alpha = 1/n`: pairs |
| `dtftBand`, `dtftBandF32` | `$x`, `$start`, `$step` (cycles per sample), `$m` | the transform of complex samples in a band: pairs |
| `dtftBandReal`, `dtftBandRealF32` | real `$x`, `$start`, `$step` (cycles per sample), `$m` | the transform of real samples in a band: pairs |
| `cztBatch`, `cztBatchF32` | `$x` (rows that follow one another), `$n` samples in a row, `$start`, `$step` (cycles per sample), `$m` | the fast transform of rows that share one chirp: `$m` outputs for each row, as pairs |
| `cztU`, `cztUF32` | `$x`, `$sd`, `$start`, `$step` (cycles per sample), `$m` | `Uncertain`: the fast transform with the variance of each output |
| `frftU`, `frftUF32` | `$x`, `$sd`, `$alpha` | `Uncertain`: the fractional Fourier sum with the variance of each output |
| `dtftBandU`, `dtftBandUF32` | `$x`, `$sd`, `$start`, `$step` (cycles per sample), `$m` | `Uncertain`: the band transform of complex samples with variance |
| `dtftBandRealU`, `dtftBandRealUF32` | real `$x`, `$sd`, `$start`, `$step` (cycles per sample), `$m` | `Uncertain`: the band transform of real samples with variance |
| `zoomFftU`, `zoomFftUF32` | real `$x`, `$sd`, `$low`, `$high`, `$rate`, `$includeHigh`, `$m` | `Uncertain`: the transform of a real signal in a band with variance |
| `amplitudePhaseU`, `amplitudePhaseUF32` | `$re`, `$im`, `$varRe`, `$varIm`, `$cov` (squares of the unit of the value) | `AmplitudePhase`: the uncertainty of the amplitude and of the phase (radians) |

### Functions that PHP cannot call this way

- `rm_czt_status_message`: it writes the text of a status code. No PHP method exists,
  because a status code never reaches the caller. `CztException` gives the kind, the argument and the reason.

The file `not-in-this-package.tsv` lists each such function with its reason.

## Release notes

- 0.1.0: local package for every C function in both precisions,
  with error details and the loader order above. Nothing is published.

## Source

The source folder: https://github.com/ricemath/ricemath-czt/tree/main/php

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
