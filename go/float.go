package czt

// This file holds the float helpers of the port (src/float.rs).
//
// Exact or correctly rounded as libm: round (a tie away from 0, exact for
// every input), isFinite, fromF64 (IEEE round to nearest, ties to even, for
// float32), and the conversions between float32 and float64.
//
// Other algorithms than libm: sinCos uses math.Sincos. For float32 the sine
// and the cosine are computed in float64 and then rounded to float32, which
// is not the algorithm of libm sincosf. The results agree with the Rust
// crate within the tolerances of the fixtures, but not always in every bit.

import "math"

// is32 reports whether T has the precision of float32.
func is32[T Float]() bool {
	v := float64(1<<24 + 1)
	return float64(T(v)) != v
}

// epsilon is the machine epsilon of T.
func epsilon[T Float]() T {
	e := math.Pow(2, -52)
	if is32[T]() {
		e = math.Pow(2, -23)
	}
	return T(e)
}

// fromF64 is the value of T nearest to v.
func fromF64[T Float](v float64) T { return T(v) }

// isFinite is true when x is neither infinite nor NaN.
func isFinite[T Float](x T) bool {
	f := float64(x)
	return !math.IsInf(f, 0) && !math.IsNaN(f)
}

// round is the nearest integer, a tie away from 0.
func round[T Float](x T) T { return T(math.Round(float64(x))) }

// sinCos is the sine and the cosine of x.
func sinCos[T Float](x T) (sin, cos T) {
	s, c := math.Sincos(float64(x))
	return T(s), T(c)
}
