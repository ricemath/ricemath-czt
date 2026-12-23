// Package czt is a pure Go port of the Rust crate ricemath-czt of this
// repository. It follows the units of src/lib.rs and uses only the Go
// standard library.
package czt

// Version is the version of the port. It equals the crate version.
const Version = "0.0.0"

// Float is the set of float types that the functions accept.
type Float interface{ ~float32 | ~float64 }
