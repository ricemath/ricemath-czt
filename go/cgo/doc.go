// Package cztcgo gives the functions of package czt through the C library of
// the Rust crate ricemath-czt (directory capi/). A result has the bits of the
// Rust functions.
//
// The package needs cgo, a C compiler, and the static library
// target/release/libricemath_czt_capi.a. Build the library first:
//
//	cargo build --release -p ricemath-czt-capi
//
// With CGO_ENABLED=0 only this comment is built; the package has no function.
//
// The functions have the names and the arguments of package czt, for float64
// values. The same function with the suffix F32 takes float32 values.
// ScratchLen has no F32 form. The types are those of package czt: Complex,
// Variance, Real and the error types. A status of the C library gives the
// error type of package czt with the argument name of the detail record:
// *czt.InvalidInputError, *czt.LengthError (its Expected and Found stay 0,
// because the record does not hold them) and *czt.OverflowError. A null pointer
// or an internal failure gives *StatusError, which names the status.
//
// Every Rust function has a C function, so each function of package czt is
// here: Direct, Czt, ScratchLen, Batch, Spiral, BandFrequencies, ZoomFft,
// Frft, FrftInverse, DtftBand, DtftBandReal, U, FrftU, DtftBandU,
// DtftBandRealU, ZoomFftU and AmplitudePhaseU. In package czt, DtftBand takes
// a slice of Real for real samples; here DtftBandReal does it.
//
// The pure Go package czt is the default. Use this package only when you need
// the exact results of the Rust code.
package cztcgo
