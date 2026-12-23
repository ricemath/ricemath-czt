package czt

// spiralFinite gives v, or an *OverflowError when a part is not finite.
func spiralFinite[T Float](v Complex[T]) (Complex[T], error) {
	if isFinite(v.Re) && isFinite(v.Im) {
		return v, nil
	}
	return v, &OverflowError{Function: "czt_spiral"}
}

func absOf[T Float](v T) T {
	if v < 0 {
		return -v
	}
	return v
}

// spiralInverse inverts a nonzero finite number without squaring its
// unscaled parts.
func spiralInverse[T Float](v Complex[T]) (Complex[T], error) {
	re, im := absOf(v.Re), absOf(v.Im)
	scale := im
	if re > im {
		scale = re
	}
	r, i := v.Re/scale, v.Im/scale
	norm := T(r*r) + T(i*i)
	return spiralFinite(NewComplex(T(r/norm)/scale, T(-i/norm)/scale))
}

// checkSpiralInput applies the input rules of Spiral, in order: x empty,
// x finite, then a and w finite and nonzero.
func checkSpiralInput[T Float](x []Complex[T], a, w Complex[T]) error {
	if len(x) == 0 {
		return &LengthError{Name: "x", Expected: 1, Found: 0}
	}
	for _, v := range x {
		if !isFinite(v.Re) || !isFinite(v.Im) {
			return &InvalidInputError{Name: "x", Reason: "must be finite"}
		}
	}
	names := [2]string{"a", "w"}
	for i, v := range [2]Complex[T]{a, w} {
		if !isFinite(v.Re) || !isFinite(v.Im) || (v.Re == 0 && v.Im == 0) {
			return &InvalidInputError{Name: names[i], Reason: "must be finite and nonzero"}
		}
	}
	return nil
}

// spiralSum gives the sum over n of x[n] power^n, with power = point^n built
// by repeated multiplication.
func spiralSum[T Float](x []Complex[T], point Complex[T]) (Complex[T], error) {
	power := NewComplex[T](1, 0)
	var sum Complex[T]
	for n, value := range x {
		var err error
		if n > 0 {
			if power, err = spiralFinite(power.Mul(point)); err != nil {
				return sum, err
			}
		}
		term, err := spiralFinite(value.Mul(power))
		if err != nil {
			return sum, err
		}
		if sum, err = spiralFinite(sum.Add(term)); err != nil {
			return sum, err
		}
	}
	return sum, nil
}

// Spiral is the Go port of czt_spiral. It computes the spectrum of x at the
// points z_k = a w^(-k) of the complex plane:
// out[k] = sum over n of x[n] a^(-n) w^(k n).
//
// It uses the defining sum in len(x)*len(out) time. scratch needs len(out)
// items; its content is not kept. An empty out is valid. The roundoff grows
// with n (k + 1) epsilon times the sum of the absolute term sizes.
//
// Errors: *LengthError "x" (empty) or "scratch" (too short);
// *InvalidInputError "x", "a" or "w" (not finite, or zero for a and w);
// *OverflowError for a nonfinite inverse, power, term or sum. Out is
// unchanged on error.
func Spiral[T Float](x []Complex[T], a Complex[T], w Complex[T], out []Complex[T], scratch []Complex[T]) error {
	if err := checkSpiralInput(x, a, w); err != nil {
		return err
	}
	if len(out) == 0 {
		return nil
	}
	if len(scratch) < len(out) {
		return &LengthError{Name: "scratch", Expected: len(out), Found: len(scratch)}
	}
	work := scratch[:len(out)]
	point := NewComplex[T](1, 0)
	if len(x) > 1 {
		var err error
		if point, err = spiralInverse(a); err != nil {
			return err
		}
	}
	for k := range work {
		if k > 0 && len(x) > 1 {
			var err error
			if point, err = spiralFinite(point.Mul(w)); err != nil {
				return err
			}
		}
		sum, err := spiralSum(x, point)
		if err != nil {
			return err
		}
		work[k] = sum
	}
	copy(out, work)
	return nil
}
