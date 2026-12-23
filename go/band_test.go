package czt

import (
	"errors"
	"math"
	"testing"
)

func asErrKind(t *testing.T, err error, want string) {
	t.Helper()
	if err == nil || errorKind(err) != want {
		t.Errorf("error %v, want kind %s", err, want)
	}
}

func rampSignal[T Float](n int) []Complex[T] {
	x := make([]Complex[T], n)
	for i := range x {
		x[i] = NewComplex(T(math.Cos(float64(i))), T(math.Sin(2*float64(i))))
	}
	return x
}

func TestFrftErrorsNameTheRustInput(t *testing.T) {
	sentinel := NewComplex(7.0, -2.0)
	out := []Complex[float64]{sentinel, sentinel}
	x := rampSignal[float64](2)
	for _, alpha := range []float64{1.5, -1.0001, math.NaN(), math.Inf(1)} {
		err := Frft(x, alpha, out, make([]Complex[float64], 16))
		var in *InvalidInputError
		if !errors.As(err, &in) || in.Name != "alpha" {
			t.Errorf("alpha %v: %v", alpha, err)
		}
		if out[0] != sentinel || out[1] != sentinel {
			t.Error("out changed")
		}
	}
	asErrKind(t, Frft(nil, 0.5, out, nil), "length:x")
	asErrKind(t, Frft(x, 0.5, out, nil), "length:scratch")
}

func TestFrftMatchesDirectAndFrftInverseRoundTrips(t *testing.T) {
	for _, n := range []int{1, 4, 7, 16, 23} {
		x := rampSignal[float64](n)
		out := make([]Complex[float64], n)
		scratch := make([]Complex[float64], 8*n+16)
		alpha := 1 / float64(n)
		if err := Frft(x, alpha, out, scratch); err != nil {
			t.Fatal(err)
		}
		want := make([]Complex[float64], n)
		if err := Direct(x, 0, alpha, want); err != nil {
			t.Fatal(err)
		}
		back := make([]Complex[float64], n)
		if err := FrftInverse(out, back, scratch); err != nil {
			t.Fatal(err)
		}
		for k := range out {
			if math.Abs(out[k].Re-want[k].Re) > 1e-11 || math.Abs(out[k].Im-want[k].Im) > 1e-11 {
				t.Errorf("n=%d k=%d: %v vs %v", n, k, out[k], want[k])
			}
			if math.Abs(back[k].Re-x[k].Re) > 1e-11 || math.Abs(back[k].Im-x[k].Im) > 1e-11 {
				t.Errorf("n=%d k=%d inverse: %v vs %v", n, k, back[k], x[k])
			}
		}
	}
}

func TestFrftInverseLengthNamesOut(t *testing.T) {
	x := rampSignal[float32](4)
	err := FrftInverse(x, make([]Complex[float32], 3), nil)
	var ln *LengthError
	if !errors.As(err, &ln) || ln.Name != "out" || ln.Expected != 4 || ln.Found != 3 {
		t.Errorf("got %v", err)
	}
}

func TestDtftBandRealAndComplexAndErrors(t *testing.T) {
	re := []Real[float64]{{1}, {1}}
	out := make([]Complex[float64], 2)
	if err := DtftBand(re, 0.0, 0.5, out, make([]Complex[float64], 10)); err != nil {
		t.Fatal(err)
	}
	if math.Abs(out[0].Re-2) > 1e-12 {
		t.Errorf("out %v", out)
	}
	cx := []Complex[float64]{NewComplex(1.0, 0), NewComplex(1.0, 0)}
	out2 := make([]Complex[float64], 2)
	if err := DtftBand(cx, 0.0, 0.5, out2, make([]Complex[float64], 10)); err != nil {
		t.Fatal(err)
	}
	if out2[0] != out[0] || out2[1] != out[1] {
		t.Errorf("real %v complex %v", out, out2)
	}
	asErrKind(t, DtftBand(re, 0.0, 0.5, out, make([]Complex[float64], 3)), "length:scratch")
	asErrKind(t, DtftBand([]Real[float64]{}, 0.0, 0.5, nil, nil), "length:x")
	asErrKind(t, DtftBand([]Real[float64]{{Value: math.NaN()}}, 0.0, 0.5, nil, nil), "invalid_input:x")
	if err := DtftBand(re, 0.0, 0.5, nil, nil); err != nil {
		t.Error(err)
	}
}
