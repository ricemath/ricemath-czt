# @ricemath/czt

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-czt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-czt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-czt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-czt/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-czt/blob/main/blood/README.md)

Compute a chirp z-transform or zoom into a frequency band.
The package calls the Rust library through WebAssembly.
It works in browsers and Node. It has no runtime dependency and uses no wasm-bindgen.
Install the package with this command:

```sh
npm install @ricemath/czt
```

If the registry does not have this version, build it from the source. From the repository root, run these steps:

```sh
bash wasm/build.sh
npm install ./wasm/js
```

The build needs Rust with the `wasm32-unknown-unknown` target.
The package has the version of the root Cargo.toml.
It includes the binary, the ES module, TypeScript types, and both licence texts.
The package is private to prevent a publish by mistake.

## Node example

Node loads the binary from disk.

<!-- example-source -->
```js
import { readFile } from 'node:fs/promises';
import { createCzt } from '@ricemath/czt';

const binary = new URL('./ricemath_czt.wasm', import.meta.resolve('@ricemath/czt'));
const czt = await createCzt(await readFile(binary));
const out = czt.cztSpiral([1, 0, 1, 0], [1, 0], [0.5, 0], 3);
console.log(Array.from(out).join(', '));
```

<!-- example-output -->
```text
2, 0, 1.5, 0, 1.25, 0
```

## Browser

Serve the package files together. Serve the binary as `application/wasm`.
The default URL loads the binary next to the module:

```js
import { createCzt } from './index.js';
const czt = await createCzt();
const out = czt.czt([1, 0, 1, 0], 0, 0.5, 2);
```

You can give `createCzt` a URL, bytes, or a compiled `WebAssembly.Module`.
Each call to `createCzt` makes a separate instance.
Network and module load errors use the platform error types.

## Values and memory

Pass a `number[]`, `Float32Array`, or `Float64Array`.
Complex arrays have real and imaginary pairs: `[re0, im0, re1, im1, ...]`.
The default precision is f64. Use `createCzt(bytes, 32)` for f32.
The result is a new `Float64Array` or `Float32Array`, to match that precision.
The f32 mode rounds inputs and parameters before it calls Rust.
The results have the same bits as the Rust functions.

Counts are nonnegative safe integer numbers or `bigint` values.
Use `bigint` for an integer above `2^53 - 1`.
Wasm32 limits a buffer count to `2^32 - 1`. Memory can impose a lower limit.
`cztScratchLen` returns a `bigint` count, or `null` for zero counts or overflow.

Calls are synchronous after loading. The package owns all scratch buffers.
It returns Rust buffers to the allocator after each call, including a failed call.
The WebAssembly memory can keep its high-water size, as WebAssembly memory cannot shrink.
The returned JavaScript array remains valid after later calls.

## Number types

The plain methods use the precision selected at load time. The `F32` ending
always selects single precision. It rounds each sample, real parameter and
uncertainty with `Math.fround`. Results use `Float32Array`. A value outside
the finite f32 range is an error.

<!-- number-example -->
```js
console.log(Array.from(czt.cztDirectF32([1, 0], 0, 0.5, 1)).join(', '));
```

```text
1, 0
```

The `Ratio` ending accepts a `bigint` or `{ num, den }` for each scalar real
parameter. One call can mix them. Each part must fit a signed 64-bit integer.
A zero denominator is an error. A bigint that f64 cannot hold exactly is an
error. Thus `9007199254740993n` is refused. A ratio is rounded once to nearest
f64, with ties to even. Ratio methods always use f64, even on an f32 instance.

<!-- number-example -->
```js
console.log(Array.from(czt.cztDirectRatio([1, 0], 0n, { num: 1n, den: 2n }, 1)).join(', '));
```

```text
1, 0
```

The `I64` ending accepts bigint scalar real parameters only. It has the same
range and exact conversion checks. Counts keep their existing types.

<!-- number-example -->
```js
console.log(Array.from(czt.cztDirectI64([1, 0], 0n, 0n, 1)).join(', '));
```

```text
1, 0
```

Samples and buffers keep the numeric array types of the plain methods.
These transforms return numeric arrays. No current catalogue entry has an
exact ratio result. The types export `Ratio` and `ExactInput` for inputs.

`frftInverse`, `cztSpiral` and `amplitudePhaseU` have no Ratio or I64 form.
Their real values are in complex buffers or structures; the Rust and C exact
forms do not accept those buffers. `dtftBand` has no Ratio or I64 form because
the Rust generic sample type has no exact binding. `bandFrequencies` has
neither form because the catalogue has no exact form for its output slice.
`cztScratchLen` has no extra form: it already accepts integer counts and
returns an integer. Uncertainty methods have F32 forms; they have no exact
input form in the catalogue. Exact sample arrays would need new buffer and
work memory contracts. The present binding cannot carry them.

## Errors

A rejected function call throws `CztError`.
It has `kind`, `argument`, and `reason` string fields.
The message includes all three. Rust validation rules pass through this boundary.
A length error includes the found and expected lengths in its reason.
A Rust overflow names the function in the argument field.
`InvalidInput` means a rejected value, `Length` means a bad buffer shape,
and `Overflow` means that a count or numerical result does not fit.
The loader errors described above are platform errors.

```js
try {
  czt.bandFrequencies(-1, 1, true, 3);
} catch (error) {
  console.log(error.kind);     // InvalidInput
  console.log(error.argument); // low
  console.log(error.reason);   // low: must be finite and nonnegative
}
```

## Functions

All functions below are methods of the object from `await createCzt(...)`.
Frequency inputs for `czt` and `cztDirect` are cycles per sample in `[-1, 1]`.
Inputs must be finite, except that `complex` only constructs a pair.
Invalid inputs throw `CztError`. A complex input signal must have at least one pair.
An empty output is valid. No function changes the input arrays.

| Function | Rule and result |
|---|---|
| `complex(re, im)` | Construct one complex pair. |
| `cztDirect(x, start, step, m)` | Defining sum at `start + k * step`, for `m` complex outputs. |
| `czt(x, start, step, m)` | The same transform by Bluestein's method. |
| `cztScratchLen(n, m)` | Needed complex scratch items for `czt`. Return `null` for zero counts or Wasm32 overflow. Invalid integer counts throw. |
| `cztSpiral(x, a, w, m)` | Transform at `z_k = a * w**(-k)`. The pairs `a` and `w` must be finite and nonzero. A nonfinite power gives an overflow. |
| `zoomFft(x, low, high, rate, includeHigh, m)` | Transform real samples in a band. Use `0 <= low < high <= rate`, with a finite positive rate. |
| `bandFrequencies(low, high, includeHigh, m)` | Equally spaced real frequencies, with `0 <= low < high`. |

`includeHigh` is a boolean. When true, the grid includes `high` if `m > 1`.
When false, it excludes `high`. A one-point grid contains `low`.
See the Rust function documents for each mathematical rule and validation order.
The file `index.d.ts` gives every type and signature.

## Licence

MIT OR Apache-2.0. See `LICENSE-MIT` and `LICENSE-APACHE`.

## Fractional sums, bands, batches and uncertainty

`frft`, `frftInverse`, `dtftBand` and `cztBatch` use the private FFT.
The fractional sum is not the optics transform.
`dtftBand` uses cycles per sample. Its last flag selects real input.
`czt`, `frft`, `dtftBand` and `zoomFft` accept optional `stdDev` after the output count.
They then return `{ values, variance }`, where `variance` has triples
of real variance, imaginary variance and covariance for each output.
Samples and their components are independent. Uncertainties must be finite and nonnegative.
The explicit `cztU`, `frftU`, `dtftBandU` and `zoomFftU` forms take `stdDev` after `x`.
`amplitudePhaseU` gives first derivative estimates, or an error for an unresolved output.
Example with uncertainty:

```js
const { values, variance } = czt.czt([1, 0, 1, 0], 0, 0.5, 2, 0.5);
const [ampU] = czt.amplitudePhaseU([values[0], values[1]], [variance[0], variance[1], variance[2]]);
console.log(`${Math.hypot(values[0], values[1]).toFixed(3)} +- ${ampU.toFixed(3)}`);
```

See [the Fourier extension guide](../../docs/fourier-extensions.md) for formulas and buffer rules.

## Release notes

- 0.1.0: first release. See the [changelog](https://github.com/ricemath/ricemath-czt/blob/main/CHANGELOG.md) for the list of changes.

## Technical notes

### Checks

`tools/gate.sh` builds the binary, checks strict JavaScript and TypeScript types,
and replays all fixtures under Node for f32 and f64.
The replay also compares native Rust and WebAssembly bits.
It checks errors, buffer release, the public function list, and this example.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
