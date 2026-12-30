package czt_test

import (
	"fmt"
	"math"

	czt "ricemath.com/czt"
)

// Rust function: czt_u. The guide numbers-with-an-uncertainty shows this program.
func ExampleU() {
	// guide:start
	x := []czt.Complex[float64]{czt.NewComplex(2.0, 0.0), czt.NewComplex(1.0, 0.0)}
	size, _ := czt.ScratchLen(2, 2)
	plain := make([]czt.Complex[float64], 2)
	if err := czt.Czt(x, 0.0, 0.25, plain, make([]czt.Complex[float64], size)); err != nil {
		fmt.Println("error:", err)
		return
	}

	stdDev := []czt.Complex[float64]{czt.NewComplex(0.1, 0.0)}
	out := make([]czt.Complex[float64], 2)
	variance := make([]czt.Variance[float64], 2)
	scratch := make([]czt.Complex[float64], size+4)
	if err := czt.U(x, stdDev, 0.0, 0.25, out, variance, scratch); err != nil {
		fmt.Println("error:", err)
		return
	}
	for k := range out {
		fmt.Printf("plain %.3f  uncertain %.3f +- %.3f\n", plain[k].Re, out[k].Re, math.Sqrt(variance[k].Re))
	}

	exact := []czt.Complex[float64]{czt.NewComplex(0.0, 0.0)}
	if err := czt.U(x, exact, 0.0, 0.25, out, variance, scratch); err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("std_dev 0: variance %.3f\n", variance[0].Re)

	noisy := czt.Variance[float64]{Re: 0.01, Im: 0.01, Cov: 0.0}
	if a, p, err := czt.AmplitudePhaseU(czt.NewComplex(0.05, 0.0), noisy); err != nil {
		fmt.Println("unavailable:", err)
	} else {
		fmt.Printf("amplitude +- %.3f, phase +- %.3f\n", a, p)
	}
	// guide:end

	// Output:
	// plain 3.000  uncertain 3.000 +- 0.141
	// plain 2.000  uncertain 2.000 +- 0.100
	// std_dev 0: variance 0.000
	// unavailable: value: is zero within its uncertainty
}
