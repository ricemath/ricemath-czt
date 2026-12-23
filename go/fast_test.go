package czt

import (
	"errors"
	"math"
	"testing"
)

func fastSpectrum[T Float](x []Complex[T], start, step T, m int) ([]Complex[T], error) {
	out := make([]Complex[T], m)
	n, ok := CztScratchLen(len(x), m)
	if !ok {
		n = 0
	}
	return out, Czt(x, start, step, out, make([]Complex[T], n))
}

// batchSpectrum replays a row as a batch of one row.
func batchSpectrum[T Float](x []Complex[T], start, step T, m int) ([]Complex[T], error) {
	out := make([]Complex[T], m)
	n, ok := CztScratchLen(len(x), m)
	if !ok {
		n = 0
	}
	return out, CztBatch(x, len(x), start, step, out, make([]Complex[T], n+len(x)+m))
}

func TestCztReplaysTheFixtures(t *testing.T) {
	runReplay(t, "czt", 16, fastSpectrum[float64])
	runReplay(t, "czt", 16, fastSpectrum[float32])
}

func TestCztBatchReplaysTheFixtures(t *testing.T) {
	runReplay(t, "czt", 16, batchSpectrum[float64])
	runReplay(t, "czt", 16, batchSpectrum[float32])
}

func TestCztScratchLenReplaysTheFixtures(t *testing.T) {
	rows, err := fixtureRows("czt")
	if err != nil || len(rows) != 32 {
		t.Fatalf("rows %d, err %v", len(rows), err)
	}
	for _, r := range rows {
		x, _ := pairs[float64](r.args[3])
		m := len(r.value) // only used for the size below
		_ = m
		got, ok := CztScratchLen(len(x), 4)
		want := 1
		for want < len(x)+3 {
			want *= 2
		}
		if !ok || got != 2*want {
			t.Errorf("CztScratchLen(%d, 4) = %d, %v, want %d", len(x), got, ok, 2*want)
		}
	}
}

func TestCztScratchLenRules(t *testing.T) {
	if n, ok := CztScratchLen(5, 4); n != 16 || !ok {
		t.Errorf("5,4: %d %v", n, ok)
	}
	if n, ok := CztScratchLen(1, 1); n != 2 || !ok {
		t.Errorf("1,1: %d %v", n, ok)
	}
	for _, c := range [][2]int{{0, 4}, {4, 0}, {-1, 2}, {math.MaxInt, 2}, {0, 2}, {math.MaxInt / 2, math.MaxInt / 2}} {
		if _, ok := CztScratchLen(c[0], c[1]); ok {
			t.Errorf("%v must give none", c)
		}
	}
}

func signal(n int, seed uint32) []Complex[float64] {
	state := seed*2654435761 + 12345
	next := func() float64 {
		state = state*1664525 + 1013904223
		return float64(state>>8)/float64(uint32(1)<<24) - 0.5
	}
	x := make([]Complex[float64], n)
	for i := range x {
		re := next()
		im := next()
		x[i] = NewComplex(re, im)
	}
	return x
}

func TestCztAgreesWithCztDirectForLengths1To70(t *testing.T) {
	cases := []struct {
		start, step float64
		m           int
	}{{0, 0.015625, 70}, {-0.3, 0.0123, 9}, {0.4, -0.37, 33}}
	for n := 1; n <= 70; n++ {
		x := signal(n, uint32(n))
		for _, c := range cases {
			fast, err := fastSpectrum(x, c.start, c.step, c.m)
			if err != nil {
				t.Fatal(err)
			}
			slow, _ := directSpectrum(x, c.start, c.step, c.m)
			for k := range fast {
				if math.Abs(fast[k].Re-slow[k].Re) >= 1e-11 || math.Abs(fast[k].Im-slow[k].Im) >= 1e-11 {
					t.Fatalf("n %d case %v k %d: %v %v", n, c, k, fast[k], slow[k])
				}
			}
		}
	}
}

func TestCztKeepsThePhaseForN4096(t *testing.T) {
	x := signal(4096, 7)
	step := 0.0002
	fast, err := fastSpectrum(x, 0.1, step, 4096)
	if err != nil {
		t.Fatal(err)
	}
	slow := make([]Complex[float64], 3)
	// Only the last frequencies: the largest k, where the chirp phase is hardest.
	start := 0.1 + 4093.0*step
	if err := CztDirect(x, start, step, slow); err != nil {
		t.Fatal(err)
	}
	for i, s := range slow {
		f := fast[4093+i]
		if math.Abs(f.Re-s.Re) >= 1e-9 || math.Abs(f.Im-s.Im) >= 1e-9 {
			t.Errorf("k %d: %v %v", 4093+i, f, s)
		}
	}
}

func TestCztBatchRowsHaveTheBitsOfCzt(t *testing.T) {
	const n, m, rows = 13, 9, 3
	var x []Complex[float64]
	for r := 0; r < rows; r++ {
		x = append(x, signal(n, uint32(r+1))...)
	}
	out := make([]Complex[float64], rows*m)
	work, _ := CztScratchLen(n, m)
	if err := CztBatch(x, n, -0.2, 0.07, out, make([]Complex[float64], work+n+m)); err != nil {
		t.Fatal(err)
	}
	for r := 0; r < rows; r++ {
		want, err := fastSpectrum(x[r*n:(r+1)*n], -0.2, 0.07, m)
		if err != nil {
			t.Fatal(err)
		}
		for k, w := range want {
			if out[r*m+k] != w {
				t.Fatalf("row %d k %d: %v want %v", r, k, out[r*m+k], w)
			}
		}
	}
}

func TestCztInputRules(t *testing.T) {
	one := []Complex[float64]{NewComplex(1.0, 0)}
	out := make([]Complex[float64], 2)
	scratch := make([]Complex[float64], 8)
	var in *InvalidInputError
	var ln *LengthError
	if err := Czt(nil, 0, 0.5, out, scratch); !errors.As(err, &ln) || ln.Name != "x" {
		t.Errorf("empty x: %v", err)
	}
	nan := []Complex[float64]{NewComplex(math.NaN(), 0)}
	if err := Czt(nan, 0, 0.5, out, scratch); !errors.As(err, &in) || in.Name != "x" {
		t.Errorf("nan x: %v", err)
	}
	if err := Czt(one, 1.5, 0.5, out, scratch); !errors.As(err, &in) || in.Name != "start" {
		t.Errorf("start: %v", err)
	}
	if err := Czt(one, 0, math.NaN(), out, scratch); !errors.As(err, &in) || in.Name != "step" {
		t.Errorf("step: %v", err)
	}
	err := Czt(one, 0, 0.5, out, make([]Complex[float64], 3))
	if !errors.As(err, &ln) || *ln != (LengthError{Name: "scratch", Expected: 4, Found: 3}) {
		t.Errorf("short scratch: %v", err)
	}
	if out[0] != (Complex[float64]{}) || out[1] != (Complex[float64]{}) {
		t.Errorf("out changed on error: %v", out)
	}
	if err := Czt(one, 0, 0.5, nil, nil); err != nil {
		t.Errorf("empty out is valid: %v", err)
	}
}

func TestCztBatchInputRules(t *testing.T) {
	x := make([]Complex[float64], 4)
	out := make([]Complex[float64], 4)
	var in *InvalidInputError
	var ln *LengthError
	if err := CztBatch(x, 0, 0, 0.5, out, nil); !errors.As(err, &in) || in.Name != "n" {
		t.Errorf("n 0: %v", err)
	}
	if err := CztBatch(x, 3, 0, 0.5, out, nil); !errors.As(err, &ln) || ln.Name != "x" {
		t.Errorf("x not a multiple: %v", err)
	}
	if err := CztBatch(nil, 2, 0, 0.5, out, nil); !errors.As(err, &ln) || ln.Name != "x" {
		t.Errorf("empty x: %v", err)
	}
	if err := CztBatch(x, 2, 0, 0.5, out[:3], nil); !errors.As(err, &ln) || ln.Name != "out" {
		t.Errorf("out not a multiple: %v", err)
	}
	if err := CztBatch(x, 2, 2, 0.5, out, nil); !errors.As(err, &in) || in.Name != "start" {
		t.Errorf("start: %v", err)
	}
	err := CztBatch(x, 2, 0, 0.5, out, make([]Complex[float64], 11))
	if !errors.As(err, &ln) || *ln != (LengthError{Name: "scratch", Expected: 12, Found: 11}) {
		t.Errorf("short scratch: %v", err)
	}
	if err := CztBatch(x, 2, 0, 0.5, nil, nil); err != nil {
		t.Errorf("empty out: %v", err)
	}
}
