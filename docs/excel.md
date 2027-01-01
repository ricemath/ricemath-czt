# Excel add-in

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-czt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-czt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-czt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-czt/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-czt/blob/main/blood/README.md)

The add-in `excel/` gives the chirp z-transform and its related functions as Excel custom functions.
They use the namespace `CZT`. They work in double precision only.
For plain-words explanations of each function, see [docs/pages/functions.md](pages/functions.md).

## Install

Install the package with this command:

```sh
npm install ricemath-czt-excel
```

If the registry does not have this version, build it from the source:
The add-in is not in AppSource and is never code-signed.
The XLL chain (`excel-xll/`) is another way to load the functions.

Do these steps by hand on your computer. The URLs in the manifest are placeholders.

1. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000`.
3. In Excel, choose Insert > Add-ins > Upload My Add-in and select `excel/manifest.xml`.
4. The online check `office-addin-manifest validate` is a check that you can run.

## Functions

Each function has the name `=CZT.<ID>(...)`.
A range of complex samples has two columns: real part and imaginary part.
A function that gives many values fills a range.
A count argument is a whole number from 0 to 2^31.
A function with the end `_U` takes `stdDev`, the standard deviation of each sample component (0 or more).
Frequencies are in cycles per sample, except `BAND_FREQUENCIES` and `ZOOM_FFT`, which use the unit of `rate`.

| Excel name | Arguments | Rust function |
|---|---|---|
| `CZT.DIRECT` | `x`, `start` (-1 to 1), `step` (-1 to 1), `m` | `czt_direct` |
| `CZT.CZT` | `x`, `start`, `step`, `m` | `czt` |
| `CZT.CZT_BATCH` | `x`, `n` (row length), `start`, `step`, `m` | `czt_batch` |
| `CZT.SCRATCH_LEN` | `n`, `m` (number, or digit text above 2^53) | `czt_scratch_len` |
| `CZT.FRFT` | `x`, `alpha`, `m` | `frft` |
| `CZT.FRFT_INVERSE` | `x` | `frft_inverse` |
| `CZT.DTFT_BAND` | `x`, `start`, `step`, `m` | `dtft_band` |
| `CZT.DTFT_BAND_REAL` | `x` (real), `start`, `step`, `m` | `dtft_band_real` |
| `CZT.CZT_SPIRAL` | `x`, `a` (re, im), `w` (re, im), `m` | `czt_spiral` |
| `CZT.BAND_FREQUENCIES` | `low`, `high`, `includeHigh`, `m` | `band_frequencies` |
| `CZT.ZOOM_FFT` | `x` (real), `low`, `high`, `rate` (above 0), `includeHigh`, `m` | `zoom_fft` |
| `CZT.CZT_U` | `x`, `stdDev`, `start`, `step`, `m` | `czt_u` |
| `CZT.FRFT_U` | `x`, `stdDev`, `alpha`, `m` | `frft_u` |
| `CZT.DTFT_BAND_U` | `x`, `stdDev`, `start`, `step`, `m` | `dtft_band_u` |
| `CZT.DTFT_BAND_REAL_U` | `x` (real), `stdDev`, `start`, `step`, `m` | `dtft_band_real_u` |
| `CZT.ZOOM_FFT_U` | `x` (real), `stdDev`, `low`, `high`, `rate`, `includeHigh`, `m` | `zoom_fft_u` |
| `CZT.AMPLITUDE_PHASE_U` | `value` (re, im), `variance` (var re, var im, covariance) | `amplitude_phase_u` |

## Errors

The add-in turns an error of the JavaScript wrapper into an Excel error.

| Wrapper error kind | Excel error |
|---|---|
| `InvalidInput`, `NoValue` | `#NUM!` |
| Any other kind (for example `Length`, `Overflow`) | `#VALUE!` |

The hover message of the cell is the message of the wrapper error. It names the input and the reason.
Any other exception is not changed.

## How it works

- One shared runtime page (`excel/src/functions.html`) loads the wasm module and sets the engine.
- `excel/generated/functions.json` has the function metadata. `node excel/tools/addin.mjs functions-json` writes it from the JSDoc of `excel/src/functions.ts`.
- Each function calls the matching function of the wrapper in `wasm/js/`. The wrapper calls the Rust functions. The add-in has no mathematics.

## Example

The example loads the wasm module from its first argument. It prints what an Excel user sees in the cells.
The last two lines are error cells: `#NUM!` and `#VALUE!` with their messages.
The test `excel/tests/docs.test.ts` keeps the output and the source equal to this document.

<!-- expected output of excel/examples/example.ts -->

```text
=CZT.SCRATCH_LEN(4, 5)                      16
=CZT.DIRECT(A1:B4, 0.1, 0.05, 3)            2.53022591858
=CZT.BAND_FREQUENCIES(0, 100, FALSE, 4)     25
=CZT.CZT_U(A1:B4, 0.1, 0, 0.1, 2)           2.5
=CZT.FRFT_INVERSE(A1:B4)                    0.625
=CZT.DIRECT(A1:B4, 0.1, 0.05, 1.5)          #NUM! m must be a whole number from 0 to 2147483648
=CZT.CZT_BATCH(A1:B4, 3, 0.1, 0.05, 2)      #VALUE! Length: n: must divide a nonempty input into rows
```

```ts
import { readFileSync } from "node:fs";
import { createCzt } from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import {
  bandFrequencies,
  cztBatch,
  cztU,
  direct,
  frftInverse,
  scratchLen,
} from "../src/functions.ts";

const wasmPath = process.argv[2];
if (wasmPath === undefined || wasmPath === "") {
  throw new Error("usage: node --experimental-strip-types example.ts <wasm file>");
}
setEngine({ f64: await createCzt(readFileSync(wasmPath), 64) });

const samples = [
  [1, 0],
  [0.5, -0.25],
  [2, 1],
  [-1, 0.5],
];

/** Show a number with 12 significant digits, as a cell shows it. */
function cell(value: number | string): string {
  return typeof value === "number" ? String(Number(value.toPrecision(12))) : value;
}

/** Run one formula. A thrown Excel error becomes the text of the error cell. */
function show(formula: string, run: () => number | string): void {
  try {
    console.log(`${formula.padEnd(44)}${cell(run())}`);
  } catch (error) {
    console.log(`${formula.padEnd(44)}${error instanceof Error ? error.message : String(error)}`);
  }
}

show("=CZT.SCRATCH_LEN(4, 5)", () => scratchLen(4, 5));
show("=CZT.DIRECT(A1:B4, 0.1, 0.05, 3)", () => direct(samples, 0.1, 0.05, 3)[1]?.[0] ?? 0);
show(
  "=CZT.BAND_FREQUENCIES(0, 100, FALSE, 4)",
  () => bandFrequencies(0, 100, false, 4)[1]?.[0] ?? 0,
);
show("=CZT.CZT_U(A1:B4, 0.1, 0, 0.1, 2)", () => cztU(samples, 0.1, 0, 0.1, 2)[0]?.[0] ?? 0);
show("=CZT.FRFT_INVERSE(A1:B4)", () => frftInverse(samples)[0]?.[0] ?? 0);
show("=CZT.DIRECT(A1:B4, 0.1, 0.05, 1.5)", () => direct(samples, 0.1, 0.05, 1.5)[0]?.[0] ?? 0);
show(
  "=CZT.CZT_BATCH(A1:B4, 3, 0.1, 0.05, 2)",
  () => cztBatch(samples, 3, 0.1, 0.05, 2)[0]?.[0] ?? 0,
);
```

## Release notes

- 0.1.0: first release. See the [changelog](https://github.com/ricemath/ricemath-czt/blob/main/CHANGELOG.md) for the list of changes.

## Technical notes

### Lint and tests

The gate runs these steps: the check of `functions.json`, `tsc --strict --noEmit`, `eslint` with typescript-eslint strict, `prettier --check`, the manifest check, the Node tests over the wasm module, and the add-in build.

The host tools are in a prefix. Install them one time:

```text
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

A lint exception has this form only:

```text
// eslint-disable-next-line <rule> -- <reason>
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
