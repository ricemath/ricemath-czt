package czt

import (
	"math"
	"math/bits"
)

// fft is a radix-2 Fourier transform of data in place: e^(-2 pi i n k / len)
// for forward, else its conjugate, with no scaling. A length that is not a
// power of two, or is below 2, changes nothing.
func fft[T Float](data []Complex[T], forward bool) {
	length := len(data)
	if length < 2 || length&(length-1) != 0 {
		return
	}
	shift := uint(bits.UintSize - bits.TrailingZeros(uint(length)))
	for i := 0; i < length; i++ {
		j := int(bits.Reverse(uint(i)) >> shift)
		if i < j {
			data[i], data[j] = data[j], data[i]
		}
	}
	for size := 2; size <= length; size *= 2 {
		fftStage(data, size, forward)
	}
}

// fftStage runs the butterflies of one block size, with the twiddles in
// groups of at most 64.
func fftStage[T Float](data []Complex[T], size int, forward bool) {
	half := size / 2
	step := 1.0 / float64(size)
	tau := float64(math.Tau)
	var twiddles [64]Complex[T]
	turns := 0.0
	for offset := 0; offset < half; {
		count := min(half-offset, len(twiddles))
		for i := 0; i < count; i++ {
			sin, cos := sinCos(fromF64[T](tau * turns))
			if forward {
				sin = -sin
			}
			twiddles[i] = NewComplex(cos, sin)
			turns += step
		}
		for start := 0; start+size <= len(data); start += size {
			for i := 0; i < count; i++ {
				p := start + offset + i
				q := p + half
				t := data[q].Mul(twiddles[i])
				data[q] = data[p].Sub(t)
				data[p] = data[p].Add(t)
			}
		}
		offset += count
	}
}
