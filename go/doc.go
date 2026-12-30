// Package czt calculates the chirp z-transform (CZT), the fractional Fourier
// transform, a zoom FFT and their uncertainties. Use it to find which
// frequencies a sampled signal contains, on a band or a spiral that you choose.
//
// It is a pure Go port of the Rust crate ricemath-czt and uses only the Go
// standard library. Each function writes into slices that you pass in.
//
// Example: the spectrum of the samples x on frequencies that start at start
// and step by step, by the defining sum.
//
//	out := make([]czt.Complex[float64], m)
//	err := czt.Direct(x, start, step, out)
//
// The functions are listed in the README of this folder, in the API table
// (go/README.md). Plain-words explanations are in docs/pages/functions.md.
package czt
