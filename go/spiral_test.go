package czt

import (
	"math"
	"strconv"
	"testing"
)

func spiralRun[T Float](t *testing.T, x []Complex[T], a, w Complex[T], m int) []Complex[T] {
	t.Helper()
	out := make([]Complex[T], m)
	if err := Spiral(x, a, w, out, make([]Complex[T], m)); err != nil {
		t.Fatal(err)
	}
	return out
}

func spiralReplay[T Float](t *testing.T) {
	rows, err := fixtureRows("czt_spiral")
	if err != nil || len(rows) != 18 {
		t.Fatalf("rows %d %v", len(rows), err)
	}
	worst := 0.0
	for i, r := range rows {
		num := func(j int) T { v, _ := strconv.ParseFloat(r.args[j], 64); return fromF64[T](v) }
		m, _ := strconv.Atoi(r.args[4])
		x, err := pairs[T](r.args[5])
		if err != nil || r.err != "" {
			t.Fatalf("row %d: %v %q", i, err, r.err)
		}
		out := spiralRun(t, x, NewComplex(num(0), num(1)), NewComplex(num(2), num(3)), m)
		want, _ := fixtureList(r.value)
		scale, _ := strconv.ParseFloat(r.scale, 64)
		limit := 16 * float64(len(x)*(m+1)) * float64(epsilon[T]()) * scale
		if len(want) != 2*len(out) {
			t.Fatalf("row %d length", i)
		}
		for k, v := range out {
			for j, g := range [2]float64{float64(v.Re), float64(v.Im)} {
				d := math.Abs(g - want[2*k+j])
				worst = math.Max(worst, d)
				if !(d <= limit) {
					t.Errorf("row %d: %v %v %v", i, g, want[2*k+j], limit)
				}
			}
		}
	}
	t.Logf("replay of czt_spiral: %d rows, worst error %g", len(rows), worst)
}

func TestCztSpiralReplaysEveryFixtureInBothTypes(t *testing.T) {
	spiralReplay[float64](t)
	spiralReplay[float32](t)
}

func unitAt[T Float](cycles float64) Complex[T] {
	s, c := math.Sincos(2 * math.Pi * cycles)
	return NewComplex(T(c), T(s))
}

func spiralCircle[T Float](t *testing.T) {
	for _, n := range []int{1, 7, 23, 67} {
		x := make([]Complex[T], n)
		for i := range x {
			x[i] = unitAt[T](float64(i) * 0.17)
		}
		for _, m := range []int{1, 2, 19, 37} {
			for _, p := range [][2]float64{{0, 0}, {-0.3, 0.0123}, {0.4, -0.37}} {
				got := spiralRun(t, x, unitAt[T](p[0]), unitAt[T](-p[1]), m)
				want := make([]Complex[T], m)
				sl, _ := ScratchLen(n, m)
				if err := Czt(x, T(p[0]), T(p[1]), want, make([]Complex[T], sl)); err != nil {
					t.Fatal(err)
				}
				limit := 32 * float64(n*n) * float64(m+1) * float64(epsilon[T]())
				for k := range got {
					if math.Abs(float64(got[k].Re-want[k].Re)) > limit || math.Abs(float64(got[k].Im-want[k].Im)) > limit {
						t.Errorf("n=%d m=%d k=%d: %v %v", n, m, k, got[k], want[k])
					}
				}
			}
		}
	}
}

func TestCztSpiralUnitCircleAgreesWithCztAtOtherSizes(t *testing.T) {
	spiralCircle[float64](t)
	spiralCircle[float32](t)
}

func TestCztSpiralInvalidArgumentsNameTheArgumentAndKeepOutput(t *testing.T) {
	one := NewComplex(1.0, 0)
	sentinel := NewComplex(7.0, -2.0)
	nan, inf := math.NaN(), math.Inf(1)
	out := []Complex[float64]{sentinel, sentinel, sentinel}
	scratch := make([]Complex[float64], 4)
	for _, bad := range []Complex[float64]{{}, {Re: nan}, {Im: inf}, {Re: math.Inf(-1), Im: 1}, {Re: 1, Im: nan}} {
		asErrKind(t, Spiral([]Complex[float64]{one}, bad, one, out, scratch), "invalid_input:a")
		asErrKind(t, Spiral([]Complex[float64]{one}, one, bad, out, scratch), "invalid_input:w")
	}
	asErrKind(t, Spiral(nil, one, one, out, scratch), "length:x")
	asErrKind(t, Spiral([]Complex[float64]{{Re: nan}}, one, one, out, scratch), "invalid_input:x")
	asErrKind(t, Spiral([]Complex[float64]{{Im: inf}}, one, one, out, scratch), "invalid_input:x")
	for n := 0; n < 3; n++ {
		asErrKind(t, Spiral([]Complex[float64]{one}, one, one, out, scratch[:n]), "length:scratch")
	}
	for _, v := range out {
		if v != sentinel {
			t.Fatal("out changed")
		}
	}
	if err := Spiral([]Complex[float64]{one}, one, one, nil, nil); err != nil {
		t.Error(err)
	}
}

func spiralExtremes[T Float](t *testing.T, large, small float64) {
	one := NewComplex[T](1, 0)
	huge, tiny := NewComplex(T(large), 0), NewComplex(T(small), 0)
	out := []Complex[T]{one, one, one, one}
	scratch := make([]Complex[T], 5)
	cases := []struct {
		x    []Complex[T]
		a, w Complex[T]
	}{
		{[]Complex[T]{one, one}, tiny, one},
		{[]Complex[T]{one, one}, one, huge},
		{[]Complex[T]{huge, huge}, one, one},
		{[]Complex[T]{one, one, one}, NewComplex(T(1/large), 0), one},
	}
	for i, c := range cases {
		err := Spiral(c.x, c.a, c.w, out, scratch)
		if errorKind(err) != "overflow" {
			t.Errorf("case %d: %v", i, err)
		}
		for _, v := range out {
			if v != one {
				t.Errorf("case %d changed out", i)
			}
		}
	}
	if err := Spiral([]Complex[T]{one}, tiny, huge, out, scratch); err != nil {
		t.Error(err)
	}
	got := spiralRun(t, []Complex[T]{{}, one}, huge, one, 1)
	if !(got[0].Re > 0) || !isFinite(got[0].Re) {
		t.Errorf("scaled inverse %v", got[0])
	}
	for _, v := range spiralRun(t, []Complex[T]{one, one}, one, tiny, 4) {
		if !isFinite(v.Re) || !isFinite(v.Im) {
			t.Error("not finite")
		}
	}
}

func TestCztSpiralPowersAndSumsReportOverflowInBothTypes(t *testing.T) {
	spiralExtremes[float64](t, math.MaxFloat64, math.SmallestNonzeroFloat64)
	spiralExtremes[float32](t, math.MaxFloat32, math.SmallestNonzeroFloat32)
}

func spiralImpulse[T Float](t *testing.T) {
	for _, n := range []int{5, 11, 29} {
		for _, index := range []int{0, 1, n - 1} {
			x := make([]Complex[T], n)
			x[index] = NewComplex[T](1, 0)
			for _, m := range []int{3, 7, 11} {
				for _, w := range []float64{0.5, 1, 1.25} {
					got := spiralRun(t, x, NewComplex[T](0, 2), NewComplex(T(w), 0), m)
					for k, v := range got {
						radius := math.Pow(math.Pow(w, float64(k))/2, float64(index))
						re, im := [4][2]float64{{radius, 0}, {0, -radius}, {-radius, 0}, {0, radius}}[index%4][0],
							[4][2]float64{{radius, 0}, {0, -radius}, {-radius, 0}, {0, radius}}[index%4][1]
						limit := 8 * float64(n*(m+1)) * float64(epsilon[T]()) * math.Max(radius, 1)
						if math.Abs(float64(v.Re)-re) > limit || math.Abs(float64(v.Im)-im) > limit {
							t.Errorf("n=%d idx=%d m=%d w=%v k=%d: %v", n, index, m, w, k, v)
						}
					}
				}
			}
		}
	}
}

func TestCztSpiralImpulsesFollowGrowingAndShrinkingSpiralsAtOtherSizes(t *testing.T) {
	spiralImpulse[float64](t)
	spiralImpulse[float32](t)
}
