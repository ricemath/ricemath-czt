package czt

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func directSpectrum[T Float](x []Complex[T], start, step T, m int) ([]Complex[T], error) {
	out := make([]Complex[T], m)
	return out, CztDirect(x, start, step, out)
}

func TestCztDirectReplaysTheFixtures(t *testing.T) {
	runReplay(t, "czt", 8, directSpectrum[float64])
	runReplay(t, "czt", 8, directSpectrum[float32])
}

func TestCztDirectReplayCatchesAChangedValue(t *testing.T) {
	changed := func(x []Complex[float64], start, step float64, m int) ([]Complex[float64], error) {
		out, err := directSpectrum(x, start, step, m)
		for i := range out {
			out[i] = NewComplex(out[i].Re*(1+1e-6), out[i].Im*(1+1e-6))
		}
		return out, err
	}
	report, err := replaySpectrum("czt", 8, changed)
	if err != nil {
		t.Fatal(err)
	}
	if len(report.Failed) == 0 || !strings.HasPrefix(report.message(), "failed rows") {
		t.Errorf("a changed value passed: %v", report)
	}
}

func TestCztDirectInputRules(t *testing.T) {
	one := []Complex[float64]{NewComplex(1.0, 0)}
	out := make([]Complex[float64], 2)
	var in *InvalidInputError
	var ln *LengthError
	err := CztDirect(nil, 0, 0.5, out)
	if !errors.As(err, &ln) || *ln != (LengthError{Name: "x", Expected: 1, Found: 0}) {
		t.Errorf("empty x: %v", err)
	}
	nan := []Complex[float64]{NewComplex(math.NaN(), 0)}
	inf := []Complex[float64]{NewComplex(0, math.Inf(1))}
	for _, x := range [][]Complex[float64]{nan, inf} {
		if err := CztDirect(x, 0, 0.5, out); !errors.As(err, &in) || in.Name != "x" {
			t.Errorf("non finite x: %v", err)
		}
	}
	cases := []struct {
		start, step float64
		name        string
	}{{1.5, 0.5, "start"}, {0, math.NaN(), "step"}, {-1.5, 2, "start"}, {0, -2, "step"}}
	for _, c := range cases {
		if err := CztDirect(one, c.start, c.step, out); !errors.As(err, &in) || in.Name != c.name {
			t.Errorf("start %v step %v: %v", c.start, c.step, err)
		}
	}
	if err := CztDirect(one, -1, 1, out); err != nil {
		t.Errorf("limits are valid: %v", err)
	}
	for _, v := range out[:0] {
		_ = v
	}
	bad := make([]Complex[float64], 2)
	_ = CztDirect(one, 1.5, 0.5, bad)
	if bad[0] != (Complex[float64]{}) || bad[1] != (Complex[float64]{}) {
		t.Errorf("out changed on error: %v", bad)
	}
}

func TestCztDirectSmallSpectrum(t *testing.T) {
	x := []Complex[float64]{NewComplex(1.0, 0), NewComplex(1.0, 0)}
	out := make([]Complex[float64], 2)
	if err := CztDirect(x, 0, 0.5, out); err != nil {
		t.Fatal(err)
	}
	if out[0].Re != 2 || math.Abs(out[1].Re) > 1e-15 {
		t.Errorf("out %v", out)
	}
}
