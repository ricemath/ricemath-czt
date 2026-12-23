package czt

import "math"

// Variance is the covariance matrix of the real and imaginary part of a
// value: Re and Im are the variances, Cov is the covariance (same unit as
// the product of the parts).
type Variance[T Float] struct {
	Re, Im, Cov T
}

// stdDevs gives the standard deviations by index; a slice of length 1 holds
// the one value for every sample.
type stdDevs[T Float] struct {
	n  int
	at func(i int) Complex[T]
}

func complexStd[T Float, S Sample[T]](s []S) stdDevs[T] {
	return stdDevs[T]{len(s), func(i int) Complex[T] { return s[i].AsComplex() }}
}

func realStd[T Float](s []T) stdDevs[T] {
	return stdDevs[T]{len(s), func(i int) Complex[T] { return NewComplex(s[i], 0) }}
}

// checkU applies the rules that the four uncertainty functions share: the
// length of std_dev, its values, the length of variance, then the scratch.
func checkU[T Float](n int, std stdDevs[T], m int, variance []Variance[T], scratch []Complex[T]) error {
	if std.n != 1 && std.n != n {
		return &LengthError{Name: "std_dev", Expected: n, Found: std.n}
	}
	for i := 0; i < std.n; i++ {
		s := std.at(i)
		if !isFinite(s.Re) || !isFinite(s.Im) || s.Re < 0 || s.Im < 0 {
			return &InvalidInputError{Name: "std_dev", Reason: "must be finite and nonnegative"}
		}
	}
	if len(variance) != m {
		return &LengthError{Name: "variance", Expected: m, Found: len(variance)}
	}
	if m == 0 || n == 0 {
		return nil
	}
	work, ok := ScratchLen(n, m)
	total := work + n + m
	if !ok || total < work || total < n {
		return &OverflowError{Function: "uncertainty"}
	}
	if len(scratch) < total {
		return &LengthError{Name: "scratch", Expected: total, Found: len(scratch)}
	}
	return nil
}

func twice[T Float](v T) T { return fromF64[T](math.Mod(2*float64(v), 1.0)) }

func nonNegative[T Float](v T) T {
	if v < 0 {
		return 0
	}
	return v
}

// propagate writes the variance of each output from the variance of the
// input parts, which the CZT with doubled start and step maps exactly.
func propagate[T Float](n int, std stdDevs[T], start, step T, variance []Variance[T], scratch []Complex[T]) error {
	if len(variance) == 0 {
		return nil
	}
	input, rest := scratch[:n], scratch[n:]
	output, work := rest[:len(variance)], rest[len(variance):]
	var sum T
	for j := range input {
		s := std.at(min(j, std.n-1))
		if std.n != 1 {
			s = std.at(j)
		}
		re, im := T(s.Re*s.Re), T(s.Im*s.Im)
		sum = sum + re + im
		input[j] = NewComplex(re-im, 0)
	}
	if err := Czt(input, twice(start), twice(step), output, work); err != nil {
		return err
	}
	half := fromF64[T](0.5)
	for i, c := range output {
		variance[i] = Variance[T]{
			Re:  nonNegative(T((sum + c.Re) * half)),
			Im:  nonNegative(T((sum - c.Re) * half)),
			Cov: T(c.Im * half),
		}
	}
	return nil
}

// CztU is the Go port of czt_u. It gives Czt of x and the variance of each
// output for independent sample parts with the standard deviations stdDev
// (one value, or one for each sample; the unit of x). Scratch needs
// ScratchLen(len(x), len(out)) + len(x) + len(out) items.
//
// Errors: *LengthError "std_dev", "variance" or "scratch";
// *InvalidInputError "std_dev" (not finite or negative); *OverflowError;
// and the errors of Czt. Out and variance are unchanged on a check error.
func CztU[T Float](x []Complex[T], stdDev []Complex[T], start T, step T, out []Complex[T], variance []Variance[T], scratch []Complex[T]) error {
	std := complexStd[T](stdDev)
	if err := checkU(len(x), std, len(out), variance, scratch); err != nil {
		return err
	}
	if err := Czt(x, start, step, out, scratch); err != nil {
		return err
	}
	return propagate(len(x), std, start, step, variance, scratch)
}

// FrftU is the Go port of frft_u. It is Frft with the variance of each
// output; the rules and the errors are those of CztU, and also those of
// Frft (*InvalidInputError "alpha").
func FrftU[T Float](x []Complex[T], stdDev []Complex[T], alpha T, out []Complex[T], variance []Variance[T], scratch []Complex[T]) error {
	std := complexStd[T](stdDev)
	if err := checkU(len(x), std, len(out), variance, scratch); err != nil {
		return err
	}
	if err := Frft(x, alpha, out, scratch); err != nil {
		return err
	}
	return propagate(len(x), std, 0, alpha, variance, scratch)
}

// DtftBandU is the Go port of dtft_band_u. It is DtftBand with the variance
// of each output; the rules and the errors are those of CztU and DtftBand.
func DtftBandU[T Float, S Sample[T]](x []S, stdDev []S, start T, step T, out []Complex[T], variance []Variance[T], scratch []Complex[T]) error {
	std := complexStd[T](stdDev)
	if err := checkU(len(x), std, len(out), variance, scratch); err != nil {
		return err
	}
	if err := DtftBand(x, start, step, out, scratch); err != nil {
		return err
	}
	return propagate(len(x), std, start, step, variance, scratch)
}

// ZoomFftU is the Go port of zoom_fft_u. It is ZoomFft with the variance of
// each output; stdDev is real (one value, or one for each sample). The rules
// and the errors are those of CztU and ZoomFft.
func ZoomFftU[T Float](x []T, stdDev []T, low T, high T, rate T, includeHigh bool, out []Complex[T], variance []Variance[T], scratch []Complex[T]) error {
	std := realStd(stdDev)
	if err := checkU(len(x), std, len(out), variance, scratch); err != nil {
		return err
	}
	if err := ZoomFft(x, low, high, rate, includeHigh, out, scratch); err != nil {
		return err
	}
	start, step := zoomStartStep(low, high, rate, len(out), includeHigh)
	return propagate(len(x), std, start, step, variance, scratch)
}

// checkAmplitudeInput checks the value and its variance, in this order.
func checkAmplitudeInput(re, im, vr, vi, cov float64) error {
	if math.IsInf(re, 0) || math.IsNaN(re) || math.IsInf(im, 0) || math.IsNaN(im) {
		return &InvalidInputError{Name: "value", Reason: "must be finite"}
	}
	finite := func(v float64) bool { return !math.IsInf(v, 0) && !math.IsNaN(v) }
	if !finite(vr) || !finite(vi) || !finite(cov) || vr < 0 || vi < 0 ||
		math.Abs(cov) > math.Sqrt(vr)*math.Sqrt(vi) {
		return &InvalidInputError{Name: "variance", Reason: "must be finite and positive semidefinite"}
	}
	return nil
}

// AmplitudePhaseU gives the standard deviation of the amplitude (the unit of
// value) and of the phase (radians) of value, from its variance, to first
// order: with a = re/r and b = im/r, r = |value|,
// amplitude^2 = a^2 vr + b^2 vi + 2 a b cov and
// phase^2 = (b^2 vr + a^2 vi - 2 a b cov) / r^2.
//
// Errors: *InvalidInputError "value" (not finite, or zero within its
// uncertainty, r <= sqrt(vr + vi)) or "variance" (not finite or not
// positive semidefinite).
func AmplitudePhaseU[T Float](value Complex[T], variance Variance[T]) (T, T, error) {
	re, im := float64(value.Re), float64(value.Im)
	vr, vi, cov := float64(variance.Re), float64(variance.Im), float64(variance.Cov)
	if err := checkAmplitudeInput(re, im, vr, vi, cov); err != nil {
		return 0, 0, err
	}
	radius := math.Hypot(re, im)
	if radius <= math.Sqrt(vr+vi) {
		return 0, 0, &InvalidInputError{Name: "value", Reason: "is zero within its uncertainty"}
	}
	a, b := re/radius, im/radius
	cross := float64(2.0 * a * b * cov)
	amplitude := math.Max(float64(a*a*vr)+float64(b*b*vi)+cross, 0)
	phase := math.Max(float64(b*b*vr)+float64(a*a*vi)-cross, 0)
	return fromF64[T](math.Sqrt(amplitude)), fromF64[T](math.Sqrt(phase) / radius), nil
}
