package czt


// Sample is a real or complex sample of a supported float type (the trait
// Sample of src/band.rs). Complex[T] and Real[T] implement it.
type Sample[T Float] interface {
	// AsComplex gives the sample as a complex number, with a zero
	// imaginary part for a real sample.
	AsComplex() Complex[T]
}

// AsComplex gives the number itself.
func (a Complex[T]) AsComplex() Complex[T] { return a }

// Real is a real sample. Go has no method on a float type parameter, so a
// real input of DtftBand is a slice of Real.
type Real[T Float] struct{ Value T }

// AsComplex gives Value + 0i.
func (r Real[T]) AsComplex() Complex[T] { return NewComplex(r.Value, 0) }

// Frft is the Go port of frft. It computes out[k] = sum over j of
// x[j] e^(-2 pi i j k alpha), for any step alpha in cycles for each sample.
// alpha = 1/n gives the DFT. It is Czt with start 0 and step alpha.
//
// Errors: *InvalidInputError named "alpha" when alpha is not finite or is
// outside -1..1 (checked first); then the errors of Czt. Out is unchanged on
// error.
func Frft[T Float](x []Complex[T], alpha T, out []Complex[T], scratch []Complex[T]) error {
	if !(alpha >= -1 && alpha <= 1) {
		return &InvalidInputError{Name: "alpha", Reason: "must be finite and from -1 to 1"}
	}
	return Czt(x, 0, alpha, out, scratch)
}

// FrftInverse is the Go port of frft_inverse. It inverts Frft at alpha = 1/n
// with a factor 1/n: out[k] = (1/n) sum over j of x[j] e^(2 pi i j k / n).
// Both slices have length n.
//
// Errors: *LengthError named "out" when the lengths differ (checked first);
// then the errors of Czt. Out is unchanged on error.
func FrftInverse[T Float](x []Complex[T], out []Complex[T], scratch []Complex[T]) error {
	if len(x) != len(out) {
		return &LengthError{Name: "out", Expected: len(x), Found: len(out)}
	}
	inverse := fromF64[T](1.0 / float64(len(x)))
	if err := Czt(x, 0, -inverse, out, scratch); err != nil {
		return err
	}
	for i, v := range out {
		out[i] = NewComplex(T(v.Re*inverse), T(v.Im*inverse))
	}
	return nil
}

// DtftBand is the Go port of dtft_band. It computes the spectrum of real or
// complex samples at the frequencies start + k step, in cycles per sample:
// out[k] = sum over j of x[j] e^(-2 pi i j (start + k step)).
// Scratch needs len(x) + ScratchLen(len(x), len(out)) items.
//
// Errors: for an empty out, *LengthError "x" when x is empty and
// *InvalidInputError "x" when a sample is not finite; otherwise
// *LengthError "x" or "scratch" and *OverflowError, and the errors of Czt.
// Out is unchanged on error.
func DtftBand[T Float, S Sample[T]](x []S, start T, step T, out []Complex[T], scratch []Complex[T]) error {
	if len(out) == 0 {
		if err := checkSamples[T](x); err != nil {
			return err
		}
		return Czt([]Complex[T]{{}}, start, step, out, scratch)
	}
	work, ok := ScratchLen(len(x), len(out))
	if !ok {
		return &LengthError{Name: "x", Expected: 1, Found: len(x)}
	}
	total := len(x) + work
	if total < len(x) {
		return &OverflowError{Function: "dtft_band"}
	}
	if len(scratch) < total {
		return &LengthError{Name: "scratch", Expected: total, Found: len(scratch)}
	}
	input, rest := scratch[:len(x)], scratch[len(x):]
	for i, s := range x {
		input[i] = s.AsComplex()
	}
	return Czt(input, start, step, out, rest)
}

// checkSamples checks real and complex input before an empty output returns.
func checkSamples[T Float, S Sample[T]](x []S) error {
	if len(x) == 0 {
		return &LengthError{Name: "x", Expected: 1, Found: 0}
	}
	for _, s := range x {
		v := s.AsComplex()
		if !isFinite(v.Re) || !isFinite(v.Im) {
			return &InvalidInputError{Name: "x", Reason: "must be finite"}
		}
	}
	return nil
}

