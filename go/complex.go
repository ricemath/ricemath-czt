package czt

// Complex is a complex number: two floats, the real part first.
type Complex[T Float] struct {
	// Re is the real part.
	Re T
	// Im is the imaginary part.
	Im T
}

// NewComplex gives the number re + i im.
func NewComplex[T Float](re, im T) Complex[T] { return Complex[T]{Re: re, Im: im} }

// Add gives a + b, part by part. It has no unit and no errors.
func (a Complex[T]) Add(b Complex[T]) Complex[T] {
	return NewComplex(a.Re+b.Re, a.Im+b.Im)
}

// Sub gives a - b, part by part. It has no unit and no errors.
func (a Complex[T]) Sub(b Complex[T]) Complex[T] {
	return NewComplex(a.Re-b.Re, a.Im-b.Im)
}

// Mul gives a * b = (re re - im im) + i (re im + im re). It has no unit and
// no errors. Each product is rounded before the sum, so that no fused
// multiply-add changes the bits.
func (a Complex[T]) Mul(b Complex[T]) Complex[T] {
	return NewComplex(
		T(a.Re*b.Re)-T(a.Im*b.Im),
		T(a.Re*b.Im)+T(a.Im*b.Re),
	)
}
