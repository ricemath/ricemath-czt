package czt

// checkBand checks the endpoints before any output is written.
func checkBand[T Float](low, high T) error {
	if !isFinite(low) || low < 0 {
		return &InvalidInputError{Name: "low", Reason: "must be finite and nonnegative"}
	}
	if !isFinite(high) || high <= low {
		return &InvalidInputError{Name: "high", Reason: "must be finite and greater than low"}
	}
	return nil
}

// intervals is the number of equal intervals; one output always samples low.
func intervals(m int, includeHigh bool) float64 {
	d := m
	if includeHigh {
		d = max(m-1, 0)
	}
	return float64(max(d, 1))
}

// BandFrequencies is the Go port of band_frequencies. It writes equally
// spaced frequencies from low towards high: out[k] = low + (high - low) k / d,
// with d = m - 1 if includeHigh and d = m otherwise (m = len(out), d at
// least 1). The unit is the unit of low and high. The last output is exactly
// high if includeHigh and m > 1. An empty out does nothing.
//
// Errors: *InvalidInputError "low" (not finite, or negative) then "high"
// (not finite, or not above low). Out is unchanged on error.
func BandFrequencies[T Float](low T, high T, includeHigh bool, out []T) error {
	if err := checkBand(low, high); err != nil {
		return err
	}
	m := len(out)
	divisor := intervals(m, includeHigh)
	l, span := float64(low), float64(float64(high)-float64(low))
	for k := range out {
		if includeHigh && m > 1 && k == m-1 {
			out[k] = high
			continue
		}
		part := float64(span * (float64(k) / divisor))
		out[k] = fromF64[T](l + part)
	}
	return nil
}

// checkZoom applies the input rules of ZoomFft, in order: low, high, rate,
// high above rate, x empty, x finite.
func checkZoom[T Float](x []T, low, high, rate T) error {
	if err := checkBand(low, high); err != nil {
		return err
	}
	if !isFinite(rate) || rate <= 0 {
		return &InvalidInputError{Name: "rate", Reason: "must be finite and positive"}
	}
	if high > rate {
		return &InvalidInputError{Name: "high", Reason: "must not exceed rate"}
	}
	if len(x) == 0 {
		return &LengthError{Name: "x", Expected: 1, Found: 0}
	}
	for _, v := range x {
		if !isFinite(v) {
			return &InvalidInputError{Name: "x", Reason: "must be finite"}
		}
	}
	return nil
}

// zoomStartStep gives the start and the step, in cycles per sample, of a
// band: start = low / rate, step = ((high - low) / rate) / intervals.
func zoomStartStep[T Float](low, high, rate T, m int, includeHigh bool) (T, T) {
	start := fromF64[T](float64(low) / float64(rate))
	step := fromF64[T](float64((float64(high)-float64(low))/float64(rate)) / intervals(m, includeHigh))
	return start, step
}

// ZoomFft is the Go port of zoom_fft. It gives the spectrum of a real
// signal at equally spaced frequencies from low to high:
// out[k] = sum over n of x[n] e^(-2 pi i n f[k] / rate), where f[k] is the
// grid of BandFrequencies. low, high and rate use the same unit (for
// example hertz), and 0 <= low < high <= rate.
//
// For a nonempty out, scratch needs len(x) + ScratchLen(len(x), len(out))
// items; its content is not kept.
//
// Errors: *InvalidInputError "low", "high", "rate" or "x"; *LengthError "x"
// (empty) or "scratch" (too short); *OverflowError when the scratch length
// does not fit in int. Out is unchanged on error.
func ZoomFft[T Float](x []T, low T, high T, rate T, includeHigh bool, out []Complex[T], scratch []Complex[T]) error {
	if err := checkZoom(x, low, high, rate); err != nil {
		return err
	}
	if len(out) == 0 {
		return nil
	}
	work, ok := ScratchLen(len(x), len(out))
	if !ok || len(x)+work < len(x) {
		return &OverflowError{Function: "zoom_fft"}
	}
	total := len(x) + work
	if len(scratch) < total {
		return &LengthError{Name: "scratch", Expected: total, Found: len(scratch)}
	}
	input, rest := scratch[:len(x)], scratch[len(x):]
	for i, v := range x {
		input[i] = NewComplex(v, 0)
	}
	start, step := zoomStartStep(low, high, rate, len(out), includeHigh)
	return Czt(input, start, step, out, rest)
}
