package czt

import (
	"math"
	"testing"
)

func TestComplexArithmetic(t *testing.T) {
	a, b := NewComplex(1.0, 2.0), NewComplex(3.0, -4.0)
	if got := a.Add(b); got != NewComplex(4.0, -2.0) {
		t.Errorf("add %v", got)
	}
	if got := a.Sub(b); got != NewComplex(-2.0, 6.0) {
		t.Errorf("sub %v", got)
	}
	if got := a.Mul(b); got != NewComplex(11.0, 2.0) {
		t.Errorf("mul %v", got)
	}
	f := NewComplex[float32](0.5, 0.25).Mul(NewComplex[float32](2, 4))
	if f != NewComplex[float32](0, 2.5) {
		t.Errorf("float32 mul %v", f)
	}
	if z := (Complex[float64]{}); z.Re != 0 || z.Im != 0 {
		t.Errorf("zero %v", z)
	}
}

func TestFloatHelpers(t *testing.T) {
	if is32[float64]() || !is32[float32]() {
		t.Error("is32")
	}
	if epsilon[float64]() != math.Pow(2, -52) || epsilon[float32]() != float32(math.Pow(2, -23)) {
		t.Error("epsilon")
	}
	if round(2.5) != 3.0 || round(-2.5) != -3.0 || round(float32(0.49)) != 0 {
		t.Error("round")
	}
	if isFinite(math.Inf(1)) || isFinite(math.NaN()) || !isFinite(1.0) || isFinite(float32(math.Inf(-1))) {
		t.Error("isFinite")
	}
	s, c := sinCos(math.Pi / 2)
	if math.Abs(s-1) > 1e-15 || math.Abs(c) > 1e-15 {
		t.Errorf("sinCos %v %v", s, c)
	}
	if fromF64[float32](0.1) != float32(0.1) {
		t.Error("fromF64")
	}
}
