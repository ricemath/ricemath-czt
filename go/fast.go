package czt

import (
	"math"
	"math/bits"
)

// u128 is an unsigned 128-bit number; all operations wrap modulo 2^128.
type u128 struct{ hi, lo uint64 }

// maskHi is the high word of MASK: phases are counted modulo 2^97.
const maskHi = 1<<33 - 1

// masked keeps the low 97 bits of v.
func (v u128) masked() u128 { return u128{v.hi & maskHi, v.lo} }

// add gives v + w.
func (v u128) add(w u128) u128 {
	lo, carry := bits.Add64(v.lo, w.lo, 0)
	hi, _ := bits.Add64(v.hi, w.hi, carry)
	return u128{hi, lo}
}

// neg gives -v (two's complement).
func (v u128) neg() u128 {
	lo, borrow := bits.Sub64(0, v.lo, 0)
	hi, _ := bits.Sub64(0, v.hi, borrow)
	return u128{hi, lo}
}

// mul gives v * w.
func (v u128) mul(w u128) u128 {
	hi, lo := bits.Mul64(v.lo, w.lo)
	hi += v.hi*w.lo + v.lo*w.hi
	return u128{hi, lo}
}

// shl gives v << n for n below 128.
func (v u128) shl(n uint) u128 {
	switch {
	case n == 0:
		return v
	case n >= 64:
		return u128{v.lo << (n - 64), 0}
	default:
		return u128{v.hi<<n | v.lo>>(64-n), v.lo << n}
	}
}

// shr gives v >> n, and 0 for n of 128 or more.
func (v u128) shr(n uint) u128 {
	switch {
	case n == 0:
		return v
	case n >= 128:
		return u128{}
	case n >= 64:
		return u128{0, v.hi >> (n - 64)}
	default:
		return u128{v.hi >> n, v.lo>>n | v.hi<<(64-n)}
	}
}

// fixed gives t as a fixed-point number in units of 2^-96, in two's
// complement modulo 2^97. |t| is at most 2.
func fixed(t float64) u128 {
	raw := math.Float64bits(t)
	field := int((raw >> 52) & 0x7ff)
	fraction := raw & (1<<52 - 1)
	mantissa, exponent := fraction, -1074
	if field != 0 {
		mantissa, exponent = fraction|1<<52, field-1075
	}
	shift := exponent + 96
	var magnitude u128
	if shift >= 0 {
		magnitude = u128{0, mantissa}.shl(uint(min(shift, 127)))
	} else {
		magnitude = u128{0, mantissa}.shr(uint(-shift))
	}
	if math.Signbit(t) {
		return magnitude.neg().masked()
	}
	return magnitude.masked()
}

// cis is e^(i pi p / 2^96), for a phase p modulo 2^97.
func cis[T Float](p u128) Complex[T] {
	p = p.masked()
	limb := func(shift uint) float64 { return float64(p.shr(shift).lo & 0xffffffff) }
	scale := 1.0 / 4294967296.0
	top := float64(p.hi >> 32)
	// The phase in units of pi, in 0..2: limb(64) is the top limb of the 97-bit value.
	turns := (limb(64) + float64(top*4294967296.0) +
		float64((limb(32)+float64(limb(0)*scale))*scale)) * scale
	if turns >= 1.0 {
		turns -= 2.0
	}
	sin, cos := sinCos(fromF64[T](math.Pi * turns))
	return NewComplex(cos, sin)
}

// product is the phase count * t in the units of cis, with no loss of digits.
func product(count int, t u128) u128 {
	return fromIndex(count).mul(t).masked()
}

// square is the phase k^2 t for the chirp: the square is exact, and the
// product is exact modulo 2.
func square(k int, t u128) u128 {
	kk := fromIndex(k)
	return kk.mul(kk).mul(t).masked()
}

// ScratchLen gives the length of the scratch slice that Czt needs for n
// inputs and m outputs: twice the smallest power of two that is at least
// n + m - 1. ok is false when n or m is not positive, or when the length
// does not fit in int.
//
// Rust function: czt_scratch_len.
func ScratchLen(n, m int) (length int, ok bool) {
	if n <= 0 || m <= 0 {
		return 0, false
	}
	sum := uint(n) + uint(m)
	if sum < uint(n) {
		return 0, false
	}
	need := sum - 1
	pow := uint(1)
	if need > 1 {
		shift := bits.Len(need - 1)
		if shift >= bits.UintSize {
			return 0, false
		}
		pow = 1 << shift
	}
	if pow > uint(math.MaxInt)/2 {
		return 0, false
	}
	return int(pow * 2), true
}

// invertedLength gives 0.5 multiplied len.trailing_zeros times: 1/len for
// a power of two.
func invertedLength[T Float](length int) T {
	inverse := T(1)
	half := fromF64[T](0.5)
	for i := 0; i < bits.TrailingZeros(uint(length)); i++ {
		inverse = T(inverse * half)
	}
	return inverse
}

// Czt computes the spectrum of x at len(out) frequencies, fast: the same
// transform as Direct, in the time of (n+m) log (n+m), by Bluestein's
// method: out[k] = sum over n of x[n] e^(-2 pi i n (start + k step)).
//
// start and step are in cycles for each sample. The chirp phase k^2 step is
// reduced modulo 2 in exact fixed-point numbers. scratch needs at least
// ScratchLen(len(x), len(out)) items; its content is not kept. An empty
// out is valid and does nothing.
//
// It returns a LengthError when x is empty or when scratch is too short
// (named scratch), an InvalidInputError when x, start or step is not finite
// or when start or step is outside -1..=1, and an OverflowError when the
// scratch length does not fit in int. out is then unchanged.
//
// Rust function: czt.
func Czt[T Float](x []Complex[T], start T, step T, out []Complex[T], scratch []Complex[T]) error {
	if err := checkSpectrumInput(x, start, step); err != nil {
		return err
	}
	m := len(out)
	if m == 0 {
		return nil
	}
	total, ok := ScratchLen(len(x), m)
	if !ok {
		return &OverflowError{Function: "czt"}
	}
	if len(scratch) < total {
		return &LengthError{Name: "scratch", Expected: total, Found: len(scratch)}
	}
	length := total / 2
	a, b := scratch[:length], scratch[length:total]
	s, t := fixed(float64(start)), fixed(float64(step))
	clear(a)
	clear(b)
	for n, value := range x {
		phase := product(n, s.shl(1)).add(square(n, t))
		a[n] = value.Mul(cis[T](phase.neg()))
	}
	for j := 0; j < m; j++ {
		b[j] = cis[T](square(j, t))
	}
	for i := 0; i < len(x)-1; i++ {
		b[length-1-i] = cis[T](square(i+1, t))
	}
	fft(a, true)
	fft(b, true)
	for i := range a {
		a[i] = a[i].Mul(b[i])
	}
	fft(a, false)
	inverse := invertedLength[T](length)
	for k := range out {
		c := a[k].Mul(cis[T](square(k, t).neg()))
		out[k] = NewComplex(T(c.Re*inverse), T(c.Im*inverse))
	}
	return nil
}

// batchShape checks the flat row layout and gives the number of rows and
// the number of outputs in each row.
func batchShape(length, n, output int) (rows, m int, err error) {
	if n <= 0 {
		return 0, 0, &InvalidInputError{Name: "n", Reason: "must be positive"}
	}
	if length == 0 || length%n != 0 {
		return 0, 0, &LengthError{Name: "x", Expected: n, Found: length}
	}
	rows = length / n
	if output%rows != 0 {
		return 0, 0, &LengthError{Name: "out", Expected: rows, Found: output}
	}
	return rows, output / rows, nil
}

// batchScratchLen gives the scratch length of Batch: ScratchLen + n + m.
func batchScratchLen(n, m int) (int, bool) {
	work, ok := ScratchLen(n, m)
	if !ok {
		return 0, false
	}
	total := uint(work) + uint(n)
	if total < uint(work) {
		return 0, false
	}
	total += uint(m)
	if total < uint(m) || total > uint(math.MaxInt) {
		return 0, false
	}
	return int(total), true
}

// Batch transforms many signals of the same length in one call. The
// signals lie one after the other in x, n complex samples in each row, and
// the rows share their chirp factors.
//
// len(x) is a positive multiple of n. With r input rows, len(out) is a
// multiple of r; each output row has m = len(out)/r items. scratch needs
// ScratchLen(n, m) + n + m items for a nonempty out. Each row has the
// same bits as Czt. The kernel FFT is computed once.
//
// The sample and frequency rules are those of Czt. An invalid row layout
// gives an InvalidInputError named n or a LengthError named x or out. A
// short scratch gives a LengthError named scratch, and a size that does not
// fit in int gives an OverflowError. out is then unchanged.
//
// Rust function: czt_batch.
func Batch[T Float](x []Complex[T], n int, start T, step T, out []Complex[T], scratch []Complex[T]) error {
	rows, m, err := batchShape(len(x), n, len(out))
	if err != nil {
		return err
	}
	if err = Czt(x, start, step, nil, nil); err != nil {
		return err
	}
	if len(out) == 0 {
		return nil
	}
	total, ok := batchScratchLen(n, m)
	if !ok {
		return &OverflowError{Function: "czt_batch"}
	}
	if len(scratch) < total {
		return &LengthError{Name: "scratch", Expected: total, Found: len(scratch)}
	}
	work, _ := ScratchLen(n, m)
	length := work / 2
	inputChirp, outputChirp := scratch[:n], scratch[n:n+m]
	a, b := scratch[n+m:n+m+length], scratch[n+m+length:n+m+work]
	s, t := fixed(float64(start)), fixed(float64(step))
	for j := range inputChirp {
		inputChirp[j] = cis[T](product(j, s.shl(1)).add(square(j, t)).neg())
	}
	for k := range outputChirp {
		outputChirp[k] = cis[T](square(k, t).neg())
	}
	clear(b)
	for j := 0; j < m; j++ {
		b[j] = cis[T](square(j, t))
	}
	for j := 0; j < n-1; j++ {
		b[length-1-j] = cis[T](square(j+1, t))
	}
	fft(b, true)
	inverse := invertedLength[T](length)
	for r := 0; r < rows; r++ {
		if !batchRow(x[r*n:(r+1)*n], out[r*m:(r+1)*m], a, b, inputChirp, outputChirp, inverse) {
			return &OverflowError{Function: "czt_batch"}
		}
	}
	return nil
}

// batchRow transforms one row of Batch with the shared chirps and kernel. It returns false when a result is not finite.
func batchRow[T Float](input, output, a, b, inputChirp, outputChirp []Complex[T], inverse T) bool {
	clear(a)
	for i, sample := range input {
		a[i] = sample.Mul(inputChirp[i])
	}
	fft(a, true)
	for i := range a {
		a[i] = a[i].Mul(b[i])
	}
	fft(a, false)
	for k := range output {
		value := a[k].Mul(outputChirp[k])
		re, im := float64(T(value.Re*inverse)), float64(T(value.Im*inverse))
		if math.IsNaN(re) || math.IsInf(re, 0) || math.IsNaN(im) || math.IsInf(im, 0) {
			return false
		}
		output[k] = NewComplex(T(re), T(im))
	}
	return true
}

// fromIndex gives a non-negative index as a u128.
func fromIndex(k int) u128 {
	return u128{0, uint64(k & math.MaxInt64)}
}
