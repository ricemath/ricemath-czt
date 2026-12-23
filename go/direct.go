package czt

import "math"

// unit is e^(-2 pi i turns), with the whole turns removed first.
func unit[T Float](turns T) Complex[T] {
	tau := fromF64[T](2 * math.Pi)
	angle := T(tau * (turns - round(turns)))
	sin, cos := sinCos(angle)
	return NewComplex(cos, -sin)
}

// checkSpectrumInput applies the input rules that CztDirect and Czt share:
// x is not empty, x is finite, start and step are in -1..=1 (in this order).
func checkSpectrumInput[T Float](x []Complex[T], start, step T) error {
	if len(x) == 0 {
		return &LengthError{Name: "x", Expected: 1, Found: 0}
	}
	for _, v := range x {
		if !isFinite(v.Re) || !isFinite(v.Im) {
			return &InvalidInputError{Name: "x", Reason: "must be finite"}
		}
	}
	names := [2]string{"start", "step"}
	for i, value := range [2]T{start, step} {
		if !(value >= -1 && value <= 1) { //nolint:staticcheck // a NaN must fail this check
			return &InvalidInputError{
				Name:   names[i],
				Reason: "must be from -1 to 1 cycles for each sample",
			}
		}
	}
	return nil
}

// CztDirect computes the spectrum of x at len(out) frequencies by the
// defining sum: out[k] = sum over n of x[n] e^(-2 pi i n (start + k step)).
//
// start and step are in cycles for each sample: start = 0 and
// step = 1/len(x) give the usual discrete Fourier transform. The work is
// len(x)*len(out). It returns a LengthError when x is empty, and an
// InvalidInputError when x, start or step is not finite or when start or
// step is outside -1..=1. out is then unchanged.
//nolint:revive // the name is part of the API that the Rust crate names czt_direct
func CztDirect[T Float](x []Complex[T], start T, step T, out []Complex[T]) error {
	if err := checkSpectrumInput(x, start, step); err != nil {
		return err
	}
	var k T
	for i := range out {
		frequency := start + T(k*step)
		var sum Complex[T]
		var n T
		for _, value := range x {
			sum = sum.Add(value.Mul(unit(T(n * frequency))))
			n++
		}
		out[i] = sum
		k++
	}
	return nil
}
