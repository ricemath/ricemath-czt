package czt_test

import (
	"errors"
	"fmt"
	"math"

	czt "github.com/ricemath/ricemath-czt/go"
)

// Rust function: czt_direct. The arguments are the first czt row of values.tsv.
func ExampleDirect() {
	// docs:start
	x := []czt.Complex[float64]{czt.NewComplex(1.0, 0.0), czt.NewComplex(-1.0, 0.0)}
	out := make([]czt.Complex[float64], 4)
	if err := czt.Direct(x, 0.0, 0.0625, out); err != nil {
		fmt.Println("error:", err)
		return
	}
	for k, v := range out {
		fmt.Printf("out[%d] = %.10g %+.10gi\n", k, v.Re, v.Im)
	}
	// docs:end

	// Output:
	// out[0] = 0 +0i
	// out[1] = 0.07612046749 +0.3826834324i
	// out[2] = 0.2928932188 +0.7071067812i
	// out[3] = 0.6173165676 +0.9238795325i
}

// Rust function: frft.
func ExampleFrft() {
	x := []czt.Complex[float64]{
		czt.NewComplex(1.0, 0.0), czt.NewComplex(0.0, 0.0),
		czt.NewComplex(-1.0, 0.0), czt.NewComplex(0.0, 0.0),
	}
	out := make([]czt.Complex[float64], 4)
	n, ok := czt.ScratchLen(4, 4)
	if !ok {
		fmt.Println("too large")
		return
	}
	scratch := make([]czt.Complex[float64], n)
	if err := czt.Frft(x, 0.25, out, scratch); err != nil {
		fmt.Println("error:", err)
		return
	}
	// Round to 9 decimals so that bits of rounding noise do not show.
	clean := func(v float64) float64 { return math.Round(v*1e9)/1e9 + 0 }
	for k, v := range out {
		fmt.Printf("out[%d] = %.10g %+.10gi\n", k, clean(v.Re), clean(v.Im))
	}
	// Output:
	// out[0] = 0 +0i
	// out[1] = 2 +0i
	// out[2] = 0 +0i
	// out[3] = 2 +0i
}

func Example_errors() {
	// docs:start
	x := []czt.Complex[float64]{czt.NewComplex(1.0, 0.0)}
	out := make([]czt.Complex[float64], 2)
	err := czt.Direct(x, 2.0, 0.5, out)
	if errors.Is(err, czt.ErrInvalidInput) {
		var bad *czt.InvalidInputError
		if errors.As(err, &bad) {
			fmt.Printf("invalid input: %s (%s)\n", bad.Name, bad.Reason)
		}
	}
	err = czt.Direct(nil, 0.0, 0.5, out)
	var short *czt.LengthError
	if errors.As(err, &short) {
		fmt.Printf("length: %s has %d, expected %d\n", short.Name, short.Found, short.Expected)
	}
	// docs:end

	// Output:
	// invalid input: start (must be from -1 to 1 cycles for each sample)
	// length: x has 0, expected 1
}
