//go:build cgo

package cztcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_czt_capi.a -ldl -lpthread -lm
#include "ricemath_czt.h"
*/
import "C"

import (
	"fmt"
	"unsafe"

	czt "github.com/ricemath/ricemath-czt/go"
)

// StatusError is the error of a status that has no type in package czt:
// a null pointer or an internal failure of the C library.
type StatusError struct {
	Status       int
	Name, Reason string
}

func (e *StatusError) Error() string {
	label := fmt.Sprintf("status %d", e.Status)
	switch e.Status {
	case C.RM_CZT_STATUS_NULL_POINTER:
		label = "RM_CZT_STATUS_NULL_POINTER"
	case C.RM_CZT_STATUS_INTERNAL:
		label = "RM_CZT_STATUS_INTERNAL"
	}
	return fmt.Sprintf("%s: %s: %s", label, e.Name, e.Reason)
}

// ptr gives the C pointer of the first item of a slice, or nil for an empty slice.
// The item type and the C type have the same layout.
func ptr[P, T any](s []T) *P {
	if len(s) == 0 {
		return nil
	}
	return (*P)(unsafe.Pointer(&s[0])) //nolint:gosec // G103: the Go and C types have the same layout
}

// ln gives the length of a slice as a C size.
func ln[T any](s []T) C.size_t { return C.size_t(len(s)) }

// flag gives a Go bool as a C int32.
func flag(b bool) C.int32_t {
	if b {
		return 1
	}
	return 0
}

// call runs a C function with a detail record and maps its status to an error.
func call(f func(d *C.rm_czt_detail) C.int32_t) error {
	var d C.rm_czt_detail
	return statusError(int(f(&d)), &d)
}

// statusError maps a status and a detail record to an error of package czt.
// The record has no expected or found length, so those two fields stay 0.
func statusError(status int, d *C.rm_czt_detail) error {
	name := C.GoString(&d.name[0])
	reason := C.GoString(&d.reason[0])
	switch status {
	case C.RM_CZT_STATUS_OK:
		return nil
	case C.RM_CZT_STATUS_INVALID_INPUT:
		return &czt.InvalidInputError{Name: name, Reason: reason}
	case C.RM_CZT_STATUS_LENGTH:
		return &czt.LengthError{Name: name}
	case C.RM_CZT_STATUS_OVERFLOW:
		return &czt.OverflowError{Function: name}
	}
	return &StatusError{Status: status, Name: name, Reason: reason}
}

// ScratchLen gives the length of the scratch slice of Czt (rm_czt_czt_scratch_len).
func ScratchLen(n, m int) (length int, ok bool) {
	if n < 0 || m < 0 {
		return 0, false
	}
	var size C.size_t
	err := call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_czt_scratch_len(C.size_t(n), C.size_t(m), &size, d)
	})
	return int(size), err == nil
}

// Direct is rm_czt_czt_direct: the transform of x by the defining sum.
func Direct(x []czt.Complex[float64], start, step float64, out []czt.Complex[float64]) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_czt_direct(ptr[C.rm_czt_complex64](x), ln(x), C.double(start), C.double(step),
			ptr[C.rm_czt_complex64](out), ln(out), d)
	})
}

// Czt is rm_czt_czt: the fast transform of x.
func Czt(x []czt.Complex[float64], start, step float64, out, scratch []czt.Complex[float64]) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_czt(ptr[C.rm_czt_complex64](x), ln(x), C.double(start), C.double(step),
			ptr[C.rm_czt_complex64](out), ln(out), ptr[C.rm_czt_complex64](scratch), ln(scratch), d)
	})
}

// Batch is rm_czt_czt_batch: Czt of each row of n samples.
func Batch(x []czt.Complex[float64], n int, start, step float64, out, scratch []czt.Complex[float64]) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_czt_batch(ptr[C.rm_czt_complex64](x), ln(x), C.size_t(n), C.double(start), C.double(step),
			ptr[C.rm_czt_complex64](out), ln(out), ptr[C.rm_czt_complex64](scratch), ln(scratch), d)
	})
}

// Spiral is rm_czt_czt_spiral: the transform of x on a spiral.
func Spiral(x []czt.Complex[float64], a, w czt.Complex[float64], out, scratch []czt.Complex[float64]) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_czt_spiral(ptr[C.rm_czt_complex64](x), ln(x),
			C.rm_czt_complex64{re: C.double(a.Re), im: C.double(a.Im)},
			C.rm_czt_complex64{re: C.double(w.Re), im: C.double(w.Im)},
			ptr[C.rm_czt_complex64](out), ln(out), ptr[C.rm_czt_complex64](scratch), ln(scratch), d)
	})
}

// BandFrequencies is rm_czt_band_frequencies: equally spaced frequencies of a band.
func BandFrequencies(low, high float64, includeHigh bool, out []float64) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_band_frequencies(C.double(low), C.double(high), flag(includeHigh),
			ptr[C.double](out), ln(out), d)
	})
}

// ZoomFft is rm_czt_zoom_fft: the transform of a real signal in a band.
func ZoomFft(x []float64, low, high, rate float64, includeHigh bool, out, scratch []czt.Complex[float64]) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_zoom_fft(ptr[C.double](x), ln(x), C.double(low), C.double(high), C.double(rate),
			flag(includeHigh), ptr[C.rm_czt_complex64](out), ln(out), ptr[C.rm_czt_complex64](scratch), ln(scratch), d)
	})
}

// Frft is rm_czt_frft: the fractional Fourier sum of x at alpha.
func Frft(x []czt.Complex[float64], alpha float64, out, scratch []czt.Complex[float64]) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_frft(ptr[C.rm_czt_complex64](x), ln(x), C.double(alpha),
			ptr[C.rm_czt_complex64](out), ln(out), ptr[C.rm_czt_complex64](scratch), ln(scratch), d)
	})
}

// FrftInverse is rm_czt_frft_inverse: the inverse of Frft at alpha = 1/n.
func FrftInverse(x, out, scratch []czt.Complex[float64]) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_frft_inverse(ptr[C.rm_czt_complex64](x), ln(x),
			ptr[C.rm_czt_complex64](out), ln(out), ptr[C.rm_czt_complex64](scratch), ln(scratch), d)
	})
}

// DtftBand is rm_czt_dtft_band: the transform of complex samples in a band.
func DtftBand(x []czt.Complex[float64], start, step float64, out, scratch []czt.Complex[float64]) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_dtft_band(ptr[C.rm_czt_complex64](x), ln(x), C.double(start), C.double(step),
			ptr[C.rm_czt_complex64](out), ln(out), ptr[C.rm_czt_complex64](scratch), ln(scratch), d)
	})
}

// DtftBandReal is rm_czt_dtft_band_real: the transform of real samples in a band.
func DtftBandReal(x []czt.Real[float64], start, step float64, out, scratch []czt.Complex[float64]) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_dtft_band_real(ptr[C.double](x), ln(x), C.double(start), C.double(step),
			ptr[C.rm_czt_complex64](out), ln(out), ptr[C.rm_czt_complex64](scratch), ln(scratch), d)
	})
}

// U is rm_czt_czt_u: Czt with the variance of each output.
func U(x, stdDev []czt.Complex[float64], start, step float64, out []czt.Complex[float64],
	variance []czt.Variance[float64], scratch []czt.Complex[float64],
) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_czt_u(ptr[C.rm_czt_complex64](x), ln(x), ptr[C.rm_czt_complex64](stdDev), ln(stdDev),
			C.double(start), C.double(step), ptr[C.rm_czt_complex64](out), ln(out),
			ptr[C.rm_czt_variance64](variance), ln(variance), ptr[C.rm_czt_complex64](scratch), ln(scratch), d)
	})
}

// FrftU is rm_czt_frft_u: Frft with the variance of each output.
func FrftU(x, stdDev []czt.Complex[float64], alpha float64, out []czt.Complex[float64],
	variance []czt.Variance[float64], scratch []czt.Complex[float64],
) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_frft_u(ptr[C.rm_czt_complex64](x), ln(x), ptr[C.rm_czt_complex64](stdDev), ln(stdDev),
			C.double(alpha), ptr[C.rm_czt_complex64](out), ln(out),
			ptr[C.rm_czt_variance64](variance), ln(variance), ptr[C.rm_czt_complex64](scratch), ln(scratch), d)
	})
}

// DtftBandU is rm_czt_dtft_band_u: DtftBand with the variance of each output.
func DtftBandU(x, stdDev []czt.Complex[float64], start, step float64, out []czt.Complex[float64],
	variance []czt.Variance[float64], scratch []czt.Complex[float64],
) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_dtft_band_u(ptr[C.rm_czt_complex64](x), ln(x), ptr[C.rm_czt_complex64](stdDev), ln(stdDev),
			C.double(start), C.double(step), ptr[C.rm_czt_complex64](out), ln(out),
			ptr[C.rm_czt_variance64](variance), ln(variance), ptr[C.rm_czt_complex64](scratch), ln(scratch), d)
	})
}

// DtftBandRealU is rm_czt_dtft_band_real_u: DtftBandReal with the variance of each output.
func DtftBandRealU(x, stdDev []czt.Real[float64], start, step float64, out []czt.Complex[float64],
	variance []czt.Variance[float64], scratch []czt.Complex[float64],
) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_dtft_band_real_u(ptr[C.double](x), ln(x), ptr[C.double](stdDev), ln(stdDev),
			C.double(start), C.double(step), ptr[C.rm_czt_complex64](out), ln(out),
			ptr[C.rm_czt_variance64](variance), ln(variance), ptr[C.rm_czt_complex64](scratch), ln(scratch), d)
	})
}

// ZoomFftU is rm_czt_zoom_fft_u: ZoomFft with the variance of each output.
func ZoomFftU(x, stdDev []float64, low, high, rate float64, includeHigh bool, out []czt.Complex[float64],
	variance []czt.Variance[float64], scratch []czt.Complex[float64],
) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_zoom_fft_u(ptr[C.double](x), ln(x), ptr[C.double](stdDev), ln(stdDev),
			C.double(low), C.double(high), C.double(rate), flag(includeHigh),
			ptr[C.rm_czt_complex64](out), ln(out), ptr[C.rm_czt_variance64](variance), ln(variance),
			ptr[C.rm_czt_complex64](scratch), ln(scratch), d)
	})
}

// AmplitudePhaseU is rm_czt_amplitude_phase_u: the uncertainty of the amplitude and of the phase.
func AmplitudePhaseU(value czt.Complex[float64], variance czt.Variance[float64]) (amplitude, phase float64, err error) {
	var a, p C.double
	err = call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_amplitude_phase_u(C.rm_czt_complex64{re: C.double(value.Re), im: C.double(value.Im)},
			C.rm_czt_variance64{re: C.double(variance.Re), im: C.double(variance.Im), cov: C.double(variance.Cov)},
			&a, &p, d)
	})
	return float64(a), float64(p), err
}

// DirectF32 is rm_czt_czt_direct_f32: Direct for float32 values.
func DirectF32(x []czt.Complex[float32], start, step float32, out []czt.Complex[float32]) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_czt_direct_f32(ptr[C.rm_czt_complex32](x), ln(x), C.float(start), C.float(step),
			ptr[C.rm_czt_complex32](out), ln(out), d)
	})
}

// CztF32 is rm_czt_czt_f32: Czt for float32 values.
func CztF32(x []czt.Complex[float32], start, step float32, out, scratch []czt.Complex[float32]) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_czt_f32(ptr[C.rm_czt_complex32](x), ln(x), C.float(start), C.float(step),
			ptr[C.rm_czt_complex32](out), ln(out), ptr[C.rm_czt_complex32](scratch), ln(scratch), d)
	})
}

// BatchF32 is rm_czt_czt_batch_f32: Batch for float32 values.
func BatchF32(x []czt.Complex[float32], n int, start, step float32, out, scratch []czt.Complex[float32]) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_czt_batch_f32(ptr[C.rm_czt_complex32](x), ln(x), C.size_t(n), C.float(start), C.float(step),
			ptr[C.rm_czt_complex32](out), ln(out), ptr[C.rm_czt_complex32](scratch), ln(scratch), d)
	})
}

// SpiralF32 is rm_czt_czt_spiral_f32: Spiral for float32 values.
func SpiralF32(x []czt.Complex[float32], a, w czt.Complex[float32], out, scratch []czt.Complex[float32]) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_czt_spiral_f32(ptr[C.rm_czt_complex32](x), ln(x),
			C.rm_czt_complex32{re: C.float(a.Re), im: C.float(a.Im)},
			C.rm_czt_complex32{re: C.float(w.Re), im: C.float(w.Im)},
			ptr[C.rm_czt_complex32](out), ln(out), ptr[C.rm_czt_complex32](scratch), ln(scratch), d)
	})
}

// BandFrequenciesF32 is rm_czt_band_frequencies_f32: BandFrequencies for float32 values.
func BandFrequenciesF32(low, high float32, includeHigh bool, out []float32) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_band_frequencies_f32(C.float(low), C.float(high), flag(includeHigh),
			ptr[C.float](out), ln(out), d)
	})
}

// ZoomFftF32 is rm_czt_zoom_fft_f32: ZoomFft for float32 values.
func ZoomFftF32(x []float32, low, high, rate float32, includeHigh bool, out, scratch []czt.Complex[float32]) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_zoom_fft_f32(ptr[C.float](x), ln(x), C.float(low), C.float(high), C.float(rate),
			flag(includeHigh), ptr[C.rm_czt_complex32](out), ln(out), ptr[C.rm_czt_complex32](scratch), ln(scratch), d)
	})
}

// FrftF32 is rm_czt_frft_f32: Frft for float32 values.
func FrftF32(x []czt.Complex[float32], alpha float32, out, scratch []czt.Complex[float32]) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_frft_f32(ptr[C.rm_czt_complex32](x), ln(x), C.float(alpha),
			ptr[C.rm_czt_complex32](out), ln(out), ptr[C.rm_czt_complex32](scratch), ln(scratch), d)
	})
}

// FrftInverseF32 is rm_czt_frft_inverse_f32: FrftInverse for float32 values.
func FrftInverseF32(x, out, scratch []czt.Complex[float32]) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_frft_inverse_f32(ptr[C.rm_czt_complex32](x), ln(x),
			ptr[C.rm_czt_complex32](out), ln(out), ptr[C.rm_czt_complex32](scratch), ln(scratch), d)
	})
}

// DtftBandF32 is rm_czt_dtft_band_f32: DtftBand for float32 values.
func DtftBandF32(x []czt.Complex[float32], start, step float32, out, scratch []czt.Complex[float32]) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_dtft_band_f32(ptr[C.rm_czt_complex32](x), ln(x), C.float(start), C.float(step),
			ptr[C.rm_czt_complex32](out), ln(out), ptr[C.rm_czt_complex32](scratch), ln(scratch), d)
	})
}

// DtftBandRealF32 is rm_czt_dtft_band_real_f32: DtftBandReal for float32 values.
func DtftBandRealF32(x []czt.Real[float32], start, step float32, out, scratch []czt.Complex[float32]) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_dtft_band_real_f32(ptr[C.float](x), ln(x), C.float(start), C.float(step),
			ptr[C.rm_czt_complex32](out), ln(out), ptr[C.rm_czt_complex32](scratch), ln(scratch), d)
	})
}

// UF32 is rm_czt_czt_u_f32: U for float32 values.
func UF32(x, stdDev []czt.Complex[float32], start, step float32, out []czt.Complex[float32],
	variance []czt.Variance[float32], scratch []czt.Complex[float32],
) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_czt_u_f32(ptr[C.rm_czt_complex32](x), ln(x), ptr[C.rm_czt_complex32](stdDev), ln(stdDev),
			C.float(start), C.float(step), ptr[C.rm_czt_complex32](out), ln(out),
			ptr[C.rm_czt_variance32](variance), ln(variance), ptr[C.rm_czt_complex32](scratch), ln(scratch), d)
	})
}

// FrftUF32 is rm_czt_frft_u_f32: FrftU for float32 values.
func FrftUF32(x, stdDev []czt.Complex[float32], alpha float32, out []czt.Complex[float32],
	variance []czt.Variance[float32], scratch []czt.Complex[float32],
) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_frft_u_f32(ptr[C.rm_czt_complex32](x), ln(x), ptr[C.rm_czt_complex32](stdDev), ln(stdDev),
			C.float(alpha), ptr[C.rm_czt_complex32](out), ln(out),
			ptr[C.rm_czt_variance32](variance), ln(variance), ptr[C.rm_czt_complex32](scratch), ln(scratch), d)
	})
}

// DtftBandUF32 is rm_czt_dtft_band_u_f32: DtftBandU for float32 values.
func DtftBandUF32(x, stdDev []czt.Complex[float32], start, step float32, out []czt.Complex[float32],
	variance []czt.Variance[float32], scratch []czt.Complex[float32],
) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_dtft_band_u_f32(ptr[C.rm_czt_complex32](x), ln(x), ptr[C.rm_czt_complex32](stdDev), ln(stdDev),
			C.float(start), C.float(step), ptr[C.rm_czt_complex32](out), ln(out),
			ptr[C.rm_czt_variance32](variance), ln(variance), ptr[C.rm_czt_complex32](scratch), ln(scratch), d)
	})
}

// DtftBandRealUF32 is rm_czt_dtft_band_real_u_f32: DtftBandRealU for float32 values.
func DtftBandRealUF32(x, stdDev []czt.Real[float32], start, step float32, out []czt.Complex[float32],
	variance []czt.Variance[float32], scratch []czt.Complex[float32],
) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_dtft_band_real_u_f32(ptr[C.float](x), ln(x), ptr[C.float](stdDev), ln(stdDev),
			C.float(start), C.float(step), ptr[C.rm_czt_complex32](out), ln(out),
			ptr[C.rm_czt_variance32](variance), ln(variance), ptr[C.rm_czt_complex32](scratch), ln(scratch), d)
	})
}

// ZoomFftUF32 is rm_czt_zoom_fft_u_f32: ZoomFftU for float32 values.
func ZoomFftUF32(x, stdDev []float32, low, high, rate float32, includeHigh bool, out []czt.Complex[float32],
	variance []czt.Variance[float32], scratch []czt.Complex[float32],
) error {
	return call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_zoom_fft_u_f32(ptr[C.float](x), ln(x), ptr[C.float](stdDev), ln(stdDev),
			C.float(low), C.float(high), C.float(rate), flag(includeHigh),
			ptr[C.rm_czt_complex32](out), ln(out), ptr[C.rm_czt_variance32](variance), ln(variance),
			ptr[C.rm_czt_complex32](scratch), ln(scratch), d)
	})
}

// AmplitudePhaseUF32 is rm_czt_amplitude_phase_u_f32: AmplitudePhaseU for float32 values.
func AmplitudePhaseUF32(value czt.Complex[float32], variance czt.Variance[float32]) (amplitude, phase float32, err error) {
	var a, p C.float
	err = call(func(d *C.rm_czt_detail) C.int32_t {
		return C.rm_czt_amplitude_phase_u_f32(C.rm_czt_complex32{re: C.float(value.Re), im: C.float(value.Im)},
			C.rm_czt_variance32{re: C.float(variance.Re), im: C.float(variance.Im), cov: C.float(variance.Cov)},
			&a, &p, d)
	})
	return float32(a), float32(p), err
}
