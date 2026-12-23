package czt

import (
	"math"
	"strconv"
	"testing"
)

func zoomRun[T Float](t *testing.T, x []T, low, high, rate T, last bool, m int) []Complex[T] {
	t.Helper()
	out := make([]Complex[T], m)
	sl, _ := ScratchLen(len(x), m)
	if err := ZoomFft(x, low, high, rate, last, out, make([]Complex[T], len(x)+sl)); err != nil {
		t.Fatal(err)
	}
	return out
}

func zoomReplay[T Float](t *testing.T) {
	rows, err := fixtureRows("zoom_fft")
	if err != nil || len(rows) != 24 {
		t.Fatalf("zoom rows %d %v", len(rows), err)
	}
	worst := 0.0
	for i, r := range rows {
		num := func(j int) T { v, _ := strconv.ParseFloat(r.args[j], 64); return fromF64[T](v) }
		m, _ := strconv.Atoi(r.args[3])
		pr, _ := pairs[T](r.args[5])
		x := make([]T, len(pr))
		for j, v := range pr {
			x[j] = v.Re
		}
		out := zoomRun(t, x, num(0), num(1), num(2), r.args[4] == "1", m)
		want, _ := fixtureList(r.value)
		scale, _ := strconv.ParseFloat(r.scale, 64)
		limit := 32 * float64(len(x)+1) * float64(epsilon[T]()) * scale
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
	t.Logf("replay of zoom_fft: %d rows, worst error %g", len(rows), worst)
	bandReplay[T](t)
}

func bandReplay[T Float](t *testing.T) {
	rows, err := fixtureRows("band_frequencies")
	if err != nil || len(rows) != 24 {
		t.Fatalf("band rows %d %v", len(rows), err)
	}
	for i, r := range rows {
		low, _ := strconv.ParseFloat(r.args[0], 64)
		high, _ := strconv.ParseFloat(r.args[1], 64)
		m, _ := strconv.Atoi(r.args[2])
		out := make([]T, m)
		if err := BandFrequencies(T(low), T(high), r.args[3] == "1", out); err != nil {
			t.Fatal(err)
		}
		want, _ := fixtureList(r.value)
		if len(want) != len(out) {
			t.Fatalf("row %d length", i)
		}
		for k, g := range out {
			if math.Abs(float64(g)-want[k]) > 4*float64(epsilon[T]())*high {
				t.Errorf("row %d k=%d: %v %v", i, k, g, want[k])
			}
		}
	}
	t.Logf("replay of band_frequencies: %d rows", len(rows))
}

func TestZoomFftAndBandFrequenciesReplayEveryFixture(t *testing.T) {
	zoomReplay[float64](t)
	zoomReplay[float32](t)
}

func zoomPeaks[T Float](t *testing.T) {
	for _, n := range []int{63, 127, 257} {
		x := make([]T, n)
		for i := range x {
			x[i] = T(math.Sin(2 * math.Pi * 12.5 * float64(i) / float64(n)))
		}
		for _, last := range []bool{false, true} {
			m := 40
			if last {
				m = 41
			}
			out := zoomRun(t, x, 12, 13, T(n), last, m)
			peak, best := 0, -1.0
			for k, v := range out {
				p := float64(v.Re)*float64(v.Re) + float64(v.Im)*float64(v.Im)
				if p > best {
					peak, best = k, p
				}
			}
			if peak != 20 {
				t.Errorf("n=%d last=%v peak %d", n, last, peak)
			}
		}
	}
}

func TestZoomFftSineBetweenFftBinsPeaksAtTheBandFrequency(t *testing.T) {
	zoomPeaks[float64](t)
	zoomPeaks[float32](t)
}

func TestZoomFftOtherSizesAgreeWithDirectSumsAndFrequencyGrid(t *testing.T) {
	for _, n := range []int{1, 7, 23, 67} {
		x := make([]float64, n)
		cx := make([]Complex[float64], n)
		for i := range x {
			x[i] = math.Cos(float64(i))
			cx[i] = NewComplex(x[i], 0)
		}
		for _, m := range []int{1, 2, 3, 19, 37} {
			for _, last := range []bool{false, true} {
				got := zoomRun(t, x, 0.7, 6.0, 8.0, last, m)
				freq := make([]float64, m)
				if err := BandFrequencies(0.7, 6.0, last, freq); err != nil {
					t.Fatal(err)
				}
				for k, f := range freq {
					d := make([]Complex[float64], 1)
					if err := Direct(cx, f/8, 0, d); err != nil {
						t.Fatal(err)
					}
					if math.Abs(got[k].Re-d[0].Re) >= 1e-11 || math.Abs(got[k].Im-d[0].Im) >= 1e-11 {
						t.Errorf("n=%d m=%d k=%d", n, m, k)
					}
				}
				if freq[0] != 0.7 || (last && m > 1 && freq[m-1] != 6.0) || (!last && !(freq[m-1] < 6.0)) {
					t.Errorf("grid %v", freq)
				}
			}
		}
	}
}

func TestZoomFftInvalidArgumentsNameTheRuleAndKeepOutput(t *testing.T) {
	sentinel := NewComplex(7.0, -2.0)
	out := []Complex[float64]{sentinel, sentinel, sentinel}
	scratch := make([]Complex[float64], 17)
	nan, inf := math.NaN(), math.Inf(1)
	for _, c := range []struct {
		low, high, rate float64
		name            string
	}{
		{-1, 2, 4, "low"},
		{nan, 2, 4, "low"},
		{1, 1, 4, "high"},
		{2, 1, 4, "high"},
		{1, inf, 4, "high"},
		{1, nan, 4, "high"},
		{1, 2, 0, "rate"},
		{1, 2, -1, "rate"},
		{1, 2, nan, "rate"},
		{1, 2, inf, "rate"},
		{1, 2, 1, "high"},
	} {
		err := ZoomFft([]float64{1}, c.low, c.high, c.rate, true, out, scratch)
		asErrKind(t, err, "invalid_input:"+c.name)
	}
	for _, x := range [][]float64{nil, {nan}, {inf}} {
		err := ZoomFft(x, 0, 1, 1, false, out, scratch)
		if len(x) == 0 {
			asErrKind(t, err, "length:x")
		} else {
			asErrKind(t, err, "invalid_input:x")
		}
	}
	for n := 0; n < 9; n++ {
		asErrKind(t, ZoomFft([]float64{1}, 0, 1, 1, true, out, scratch[:n]), "length:scratch")
	}
	for _, v := range out {
		if v != sentinel {
			t.Fatal("out changed")
		}
	}
	if err := ZoomFft([]float64{1}, 0, 1, 1, true, out, scratch[:9]); err != nil {
		t.Error(err)
	}
	if err := ZoomFft([]float64{1}, 0, 1, 1, true, nil, nil); err != nil {
		t.Error(err)
	}
	for _, c := range []struct {
		low, high float64
		name      string
	}{{-1, 2, "low"}, {inf, 2, "low"}, {0, nan, "high"}, {0, 0, "high"}} {
		f := []float64{7, 7, 7}
		asErrKind(t, BandFrequencies(c.low, c.high, true, f), "invalid_input:"+c.name)
		if f[0] != 7 || f[2] != 7 {
			t.Error("frequencies changed")
		}
	}
	if err := BandFrequencies(0.0, 1.0, true, nil); err != nil {
		t.Error(err)
	}
}
