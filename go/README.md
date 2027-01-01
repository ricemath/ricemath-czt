# Go library of ricemath-czt

**Languages:** [Rust](https://github.com/ricemath/ricemath-czt/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-czt/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-czt/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-czt/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-czt/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-czt/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-czt/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-czt/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-czt/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-czt/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-czt/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-czt/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-czt/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-czt/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-czt/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-czt/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-czt/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-czt/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-czt/blob/main/blood/README.md)

The package `czt` (directory `go/`) is a pure Go port of every function of the Rust crate `ricemath-czt`.
It finds which frequencies a sampled signal contains, on a band or a spiral that you choose.
For plain-words explanations of each function, see [docs/pages/functions.md](../docs/pages/functions.md).

## Use

- Module path: `ricemath.com/czt`. Package name: `czt`.
- You need Go 1.24 or newer. The package uses the standard library only.
- The package is not published. Use it from a clone. Add a `replace` line to your `go.mod`:

```text
require ricemath.com/czt v0.0.0
replace ricemath.com/czt => ../ricemath-czt/go
```

## API

The functions accept `float32` and `float64` through the type set `Float`.
A Go name does not start with the package name, so `czt_direct` is `Direct`.
Frequencies are in cycles for each sample. Angles are in radians. Variances are in squared sample units.

| Rust | Go | Meaning |
|---|---|---|
| `czt_direct` | `Direct` | Spectrum by the defining sum (work is n times m) |
| `czt_scratch_len` | `ScratchLen` | Length of the scratch buffer for `Czt` |
| `czt` | `Czt` | Fast spectrum on equally spaced frequencies |
| `czt_batch` | `Batch` | Many signals of the same length in one call |
| `czt_spiral` | `Spiral` | Points on a spiral in the complex plane |
| `band_frequencies` | `BandFrequencies` | Frequency axis of a band |
| `zoom_fft` | `ZoomFft` | Zoom into one band of a real signal |
| `frft` | `Frft` | Discrete Fourier transform for any step |
| `frft_inverse` | `FrftInverse` | Inverse discrete Fourier transform |
| `dtft_band` | `DtftBand` | Spectrum of real (`Real`) or complex samples on a band |
| `czt_u` | `U` | `Czt` with the uncertainty of each output |
| `frft_u` | `FrftU` | `Frft` with uncertainty |
| `dtft_band_u` | `DtftBandU` | `DtftBand` with uncertainty |
| `zoom_fft_u` | `ZoomFftU` | `ZoomFft` with uncertainty |
| `amplitude_phase_u` | `AmplitudePhaseU` | Amplitude and phase uncertainty of one value |
| `Complex` | `Complex[T]`, `NewComplex` | Complex number |
| `Variance` | `Variance[T]` | Variance of the real part, of the imaginary part, and their covariance |
| `Error::InvalidInput` | `InvalidInputError`, `ErrInvalidInput` | An argument breaks an input rule |
| `Error::Length` | `LengthError`, `ErrLength` | A slice has the wrong length |
| `Error::Overflow` | `OverflowError`, `ErrOverflow` | A value does not fit in its type |
| `Error::Write` | `WriteError`, `ErrWrite` | The writer reported an error |

Each function writes into slices that you give. A function that needs a scratch buffer takes the slice
`scratch`. `ScratchLen(n, m)` gives the length for `Czt`, `Frft` and `FrftInverse`.
`Batch` and the uncertainty functions need `n + m + ScratchLen(n, m)` complex items.
`DtftBand` and `ZoomFft` need `n + ScratchLen(n, m)` items.
`Spiral` needs `m` items. Here `n` is the sample count per row and `m` is the output count per row.
Input errors leave output unchanged. An uncertainty propagation error can follow a value write.

The [guide to numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md) shows `U` next to `Czt` with its output.

## Errors

Transform functions return an `error`. `NewComplex` cannot fail.
`ScratchLen` returns a count and an `ok` flag. Test it with `errors.Is` against a sentinel, and read the details
with `errors.As` into the pointer to the type.

| Sentinel | Type | Text (as the Rust `Display`) |
|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` (`Name`, `Reason`) | `<name>: <reason>` |
| `ErrLength` | `*LengthError` (`Name`, `Expected`, `Found`) | `<name>: length <found>, expected <expected>` |
| `ErrOverflow` | `*OverflowError` (`Function`) | `<function>: the value does not fit` |
| `ErrWrite` | `*WriteError` | `the writer reported an error` |

## Results and bits

The Go functions take the steps of the Rust code. But the transcendental functions of Go's `math` are not
the libm algorithms of the Rust crate, and Go computes the `float32` ones in `float64`.
So a Go result can differ from the Rust result in the last bits. It is not bit-identical to the Rust result.
The Go tests hold every result within the tolerance of each fixture row, the same bounds as the Rust tests.

A Go compiler can fuse `x*y + z` into one FMA instruction on some architectures. This changes the bits.
So the code writes each product that feeds a sum as `T(x*y) + z`: the conversion stops the fusion.

## Example

`Direct` on the signal 1, -1, at four frequencies with a step of 1/16 cycle for each sample:

```go
x := []czt.Complex[float64]{czt.NewComplex(1.0, 0.0), czt.NewComplex(-1.0, 0.0)}
out := make([]czt.Complex[float64], 4)
if err := czt.Direct(x, 0.0, 0.0625, out); err != nil {
	fmt.Println("error:", err)
	return
}
for k, v := range out {
	fmt.Printf("out[%d] = %.10g %+.10gi\n", k, v.Re, v.Im)
}
```

Errors: test with `errors.Is`, read with `errors.As`.

```go
x := []czt.Complex[float64]{czt.NewComplex(1.0, 0.0)}
out := make([]czt.Complex[float64], 2)
err := czt.Direct(x, 2.0, 0.5, out)
if errors.Is(err, czt.ErrInvalidInput) {
	var bad *czt.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("invalid input: %s (%s)\n", bad.Name, bad.Reason)
	}
}
err = czt.Direct(nil, 0.0, 0.5, out)
var short *czt.LengthError
if errors.As(err, &short) {
	fmt.Printf("length: %s has %d, expected %d\n", short.Name, short.Found, short.Expected)
}
```

The output of both parts, in order:

<!-- expected output of go/example_test.go -->
```text
out[0] = 0 +0i
out[1] = 0.07612046749 +0.3826834324i
out[2] = 0.2928932188 +0.7071067812i
out[3] = 0.6173165676 +0.9238795325i
invalid input: start (must be from -1 to 1 cycles for each sample)
length: x has 0, expected 1
```

## cgo package

The optional package `cztcgo` (directory `go/cgo/`) gives the Rust results themselves through the C library of `capi/`.

- Import path: `ricemath.com/czt/cgo`.
- It needs cgo and a C compiler. Build the static library first: `cargo build --release -p ricemath-czt-capi`.
- It has the names and signatures of package `czt`; the `float32` forms have the suffix `F32`.
- C statuses for invalid input, length and overflow map to the types in the Errors table.
  A C null-pointer or internal status gives `*cztcgo.StatusError` with `Status`, `Name` and `Reason`.
  C length details do not carry counts, so `Expected` and `Found` are zero.
- With `CGO_ENABLED=0` only the package comment is built.
- A test checks that cgo and pure Go agree on every row of `tests/fixtures/values.tsv`.

Benchmarks of one run (`go test -bench . ./cgo/`):

| Benchmark | ns/op |
|---|---|
| BenchmarkFrftGo | 4893 |
| BenchmarkFrftCgo | 5812 |
| BenchmarkCztDirectGo | 423 |
| BenchmarkCztDirectCgo | 981 |

Which package to choose: use the pure Go package `czt` by default. It is faster on these sizes and needs no C build. Use `cztcgo` only when you need the exact Rust results.

## Release notes

- 0.1.0: first release. See the [changelog](https://github.com/ricemath/ricemath-czt/blob/main/CHANGELOG.md) for the list of changes.

## Technical notes

### Tests

The Go tests replay the fixture files of `tests/fixtures/` and check every result within the tolerance of its row.
The Go steps of `tools/gate.sh` are:

```sh
gofumpt -l .
goimports -l .
go vet ./...
staticcheck ./...
golangci-lint run ./...        # with go/.golangci.yml
go test -race ./...
CGO_ENABLED=0 GOOS=linux GOARCH=arm64 go build ./...
CGO_ENABLED=0 GOOS=darwin GOARCH=arm64 go build ./...
CGO_ENABLED=0 GOOS=windows GOARCH=amd64 go build ./...
CGO_ENABLED=0 GOOS=js GOARCH=wasm go build ./...
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...     # big-endian
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-czt/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
